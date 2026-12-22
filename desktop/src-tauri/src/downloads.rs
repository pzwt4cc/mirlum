use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DownloadItem {
    pub id: u64,
    pub filename: String,
    pub path: String,
    pub received: u64,
    pub total: u64,
    pub progress: f64,
    pub status: String,
}

#[derive(Default)]
pub struct DownloadStore {
    next_id: u64,
    items: Vec<DownloadItem>,
}

pub fn unique_destination(dir: &Path, suggested: &str) -> PathBuf {
    let raw_name = Path::new(suggested)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|n| !n.is_empty() && *n != "." && *n != "..")
        .unwrap_or("download");
    let candidate = dir.join(raw_name);
    if !candidate.exists() {
        return candidate;
    }
    let name_path = Path::new(raw_name);
    let stem = name_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(raw_name);
    let ext = name_path.extension().and_then(|e| e.to_str());
    for i in 1..10_000 {
        let next_name = match ext {
            Some(ext) if !ext.is_empty() => format!("{stem} ({i}).{ext}"),
            _ => format!("{stem} ({i})"),
        };
        let next_path = dir.join(next_name);
        if !next_path.exists() {
            return next_path;
        }
    }
    candidate
}

impl DownloadStore {
    pub fn start(&mut self, filename: String, path: String) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.items.insert(
            0,
            DownloadItem {
                id,
                filename,
                path,
                received: 0,
                total: 0,
                progress: 0.0,
                status: "downloading".to_string(),
            },
        );
        self.items.truncate(100);
        id
    }

    pub fn update_progress(&mut self, id: u64, received: u64, total: u64, progress: f64) {
        if let Some(item) = self.items.iter_mut().find(|d| d.id == id) {
            item.received = received;
            item.total = total;
            item.progress = progress.clamp(0.0, 1.0);
        }
    }

    pub fn set_status(&mut self, id: u64, status: &str) {
        if let Some(item) = self.items.iter_mut().find(|d| d.id == id) {
            item.status = status.to_string();
            if status == "done" {
                item.progress = 1.0;
            }
        }
    }

    pub fn get(&self, id: u64) -> Option<DownloadItem> {
        self.items.iter().find(|d| d.id == id).cloned()
    }

    pub fn clear_finished(&mut self) -> bool {
        let before = self.items.len();
        self.items.retain(|d| d.status == "downloading");
        self.items.len() != before
    }

    pub fn snapshot(&self) -> Vec<DownloadItem> {
        self.items.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{unique_destination, DownloadStore};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn sanitizes_and_deduplicates_download_paths() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-dl-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let first = unique_destination(&dir, "../evil/file.txt");
        assert_eq!(first, dir.join("file.txt"));
        fs::write(&first, "x").unwrap();

        let second = unique_destination(&dir, "file.txt");
        assert_eq!(second, dir.join("file (1).txt"));

        let fallback = unique_destination(&dir, "");
        assert_eq!(fallback, dir.join("download"));

        let mut store = DownloadStore::default();
        let id = store.start("file.txt".to_string(), first.to_string_lossy().to_string());
        store.update_progress(id, 50, 100, 0.5);
        store.set_status(id, "done");
        assert_eq!(store.snapshot()[0].progress, 1.0);
        assert_eq!(store.snapshot()[0].status, "done");
        let active_id = store.start("active.bin".to_string(), dir.join("active.bin").to_string_lossy().to_string());
        assert!(store.get(active_id).is_some());
        assert!(store.clear_finished());
        assert_eq!(store.snapshot().len(), 1);
        assert_eq!(store.snapshot()[0].id, active_id);
        assert!(!store.clear_finished());

        let _ = fs::remove_dir_all(&dir);
    }
}
