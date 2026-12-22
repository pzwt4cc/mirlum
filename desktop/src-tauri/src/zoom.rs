use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::persist::{read_json_or_default, write_json_atomic};
use crate::{clamp_zoom, is_blank_url, normalize_internal_url};

pub const ZOOM_FILE: &str = "zoom.json";
pub const ZOOM_SAVE_DEBOUNCE: Duration = Duration::from_millis(400);
const NEW_TAB_KEY: &str = "internal:newtab";
const ZOOM_EPSILON: f64 = 1e-4;

pub fn zoom_key(url: &str) -> Option<String> {
    if is_blank_url(url) {
        return Some(NEW_TAB_KEY.to_string());
    }
    if let Some(internal) = normalize_internal_url(url) {
        return Some(internal.to_string());
    }
    let parsed = tauri::Url::parse(url.trim()).ok()?;
    match parsed.scheme() {
        "http" | "https" => {
            let origin = parsed.origin().ascii_serialization();
            if origin == "null" {
                None
            } else {
                Some(origin)
            }
        }
        _ => None,
    }
}

fn is_default_zoom(factor: f64) -> bool {
    (factor - 1.0).abs() < ZOOM_EPSILON
}

#[derive(Default)]
pub struct ZoomStore {
    path: Option<PathBuf>,
    entries: BTreeMap<String, f64>,
    dirty: bool,
    save_gen: u64,
}

impl ZoomStore {
    pub fn load(path: PathBuf) -> Self {
        let raw: BTreeMap<String, f64> = read_json_or_default(&path);
        let mut entries = BTreeMap::new();
        for (key, value) in raw {
            if !value.is_finite() {
                continue;
            }
            let clamped = clamp_zoom(value);
            if !is_default_zoom(clamped) {
                entries.insert(key, clamped);
            }
        }
        Self {
            path: Some(path),
            entries,
            dirty: false,
            save_gen: 0,
        }
    }

    pub fn get(&self, url: &str) -> f64 {
        let Some(key) = zoom_key(url) else {
            return 1.0;
        };
        self.entries
            .get(&key)
            .copied()
            .map(clamp_zoom)
            .unwrap_or(1.0)
    }

    pub fn set(&mut self, url: &str, factor: f64) -> Option<u64> {
        let key = zoom_key(url)?;
        let clamped = clamp_zoom(factor);
        let changed = if is_default_zoom(clamped) {
            self.entries.remove(&key).is_some()
        } else {
            match self.entries.get(&key).copied() {
                Some(prev) if (prev - clamped).abs() < ZOOM_EPSILON => false,
                _ => {
                    self.entries.insert(key, clamped);
                    true
                }
            }
        };
        if !changed {
            return None;
        }
        self.dirty = true;
        self.save_gen = self.save_gen.wrapping_add(1);
        self.path.as_ref().map(|_| self.save_gen)
    }

    pub fn flush(&mut self) {
        if !self.dirty {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        if let Err(err) = write_json_atomic(&path, &self.entries) {
            eprintln!("zoom write error: {err}");
            return;
        }
        self.dirty = false;
    }

    pub fn flush_if_gen(&mut self, gen: u64) {
        if self.save_gen == gen {
            self.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{zoom_key, ZoomStore};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_zoom_path(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("mirlum-zoom-{tag}-{nanos}.json"))
    }

    #[test]
    fn normalizes_origin_and_internal_zoom_keys() {
        assert_eq!(zoom_key(""), Some("internal:newtab".to_string()));
        assert_eq!(
            zoom_key("  about:blank "),
            Some("internal:newtab".to_string())
        );
        assert_eq!(
            zoom_key("mirlum://settings/"),
            Some("mirlum://settings".to_string())
        );
        assert_eq!(
            zoom_key("MIRLUM://HISTORY"),
            Some("mirlum://history".to_string())
        );
        assert_eq!(
            zoom_key("mirlum://bookmarks"),
            Some("mirlum://bookmarks".to_string())
        );
        assert_eq!(
            zoom_key("mirlum://downloads"),
            Some("mirlum://downloads".to_string())
        );
        assert_eq!(
            zoom_key("https://Example.COM:443/a/b?q=1#top"),
            Some("https://example.com".to_string())
        );
        assert_eq!(
            zoom_key("http://example.com:80/test"),
            Some("http://example.com".to_string())
        );
        assert_eq!(
            zoom_key("http://localhost:8080/app"),
            Some("http://localhost:8080".to_string())
        );
        assert_eq!(
            zoom_key("https://sub.example.com:8443/"),
            Some("https://sub.example.com:8443".to_string())
        );
        assert_eq!(zoom_key("ftp://example.com/file"), None);
        assert_eq!(zoom_key("not a url"), None);
    }

    #[test]
    fn saves_deletes_at_default_and_reloads_zoom() {
        let path = temp_zoom_path("roundtrip");
        let mut store = ZoomStore::load(path.clone());
        assert_eq!(store.get("https://example.com/page"), 1.0);

        assert!(store.set("https://example.com/a", 1.25).is_some());
        assert_eq!(store.get("https://example.com/other"), 1.25);
        assert_eq!(store.get("https://other.example/"), 1.0);

        assert!(store.set("mirlum://settings", 1.1).is_some());
        assert!(store.set("", 0.9).is_some());
        store.flush();

        let reloaded = ZoomStore::load(path.clone());
        assert_eq!(reloaded.get("https://example.com/"), 1.25);
        assert_eq!(reloaded.get("mirlum://settings/"), 1.1);
        assert_eq!(reloaded.get("about:blank"), 0.9);

        let mut store = reloaded;
        assert!(store.set("https://example.com/b", 1.00005).is_some());
        assert_eq!(store.get("https://example.com/"), 1.0);
        store.flush();

        let raw = fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("example.com"));
        assert!(raw.contains("mirlum://settings"));
        assert!(raw.contains("internal:newtab"));

        let _ = fs::remove_file(path);
    }
}
