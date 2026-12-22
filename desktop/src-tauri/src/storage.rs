use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::persist;
use crate::settings::{clamp_new_tab_shortcuts_limit, NewTabShortcutsMode};

const MAX_HISTORY: usize = 2000;
const HISTORY_FILE: &str = "history.json";
const BOOKMARKS_FILE: &str = "bookmarks.json";
const SHORTCUTS_FILE: &str = "shortcuts.json";
const HISTORY_THROTTLE: Duration = Duration::from_secs(1);

fn default_one() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    #[serde(alias = "timestamp", default)]
    pub visited_at: u64,
    #[serde(default = "default_one")]
    pub visit_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    #[serde(default)]
    pub id: u64,
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutEntry {
    pub id: u64,
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    pub url: String,
    pub title: String,
    pub is_bookmark: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NewTabTile {
    pub id: Option<u64>,
    pub title: String,
    pub url: String,
    pub is_custom: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibrarySnapshot {
    pub history: Vec<HistoryEntry>,
    pub bookmarks: Vec<BookmarkEntry>,
    pub shortcuts: Vec<ShortcutEntry>,
}

pub struct LibraryStore {
    dir: Option<PathBuf>,
    history: Vec<HistoryEntry>,
    bookmarks: Vec<BookmarkEntry>,
    shortcuts: Vec<ShortcutEntry>,
    history_dirty: bool,
    history_last_saved: Option<Instant>,
    history_disabled: bool,
}

impl Default for LibraryStore {
    fn default() -> Self {
        Self::memory()
    }
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

pub(crate) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn normalize_shortcut_url(url: &str) -> Result<String, String> {
    let raw = url.trim();
    if raw.is_empty() {
        return Err("URL is required".to_string());
    }
    let normalized = if raw.contains("://") {
        raw.to_string()
    } else if let Some((prefix, rest)) = raw.split_once(':') {
        let has_scheme = !prefix.is_empty()
            && prefix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.')
            && !prefix.contains('/')
            && !rest.chars().next().is_some_and(|c| c.is_ascii_digit());
        if has_scheme {
            return Err("Only http:// and https:// URLs are supported".to_string());
        }
        format!("https://{raw}")
    } else {
        format!("https://{raw}")
    };
    if !is_http_url(&normalized) {
        return Err("Only http:// and https:// URLs are supported".to_string());
    }
    Ok(normalized)
}

fn shortcut_title(title: &str, normalized_url: &str) -> String {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        normalized_url
            .split("://")
            .nth(1)
            .unwrap_or(normalized_url)
            .split('/')
            .next()
            .unwrap_or(normalized_url)
            .to_string()
    } else {
        clean_title.chars().take(40).collect()
    }
}

pub fn normalize_tile_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let (scheme_host, rest) = if let Some((scheme, after_scheme)) = trimmed.split_once("://") {
        let lower_scheme = scheme.to_ascii_lowercase();
        let end = after_scheme
            .find(['/', '?', '#'])
            .unwrap_or(after_scheme.len());
        let host = after_scheme[..end].to_ascii_lowercase();
        (format!("{lower_scheme}://{host}"), &after_scheme[end..])
    } else {
        (String::new(), trimmed)
    };
    let (path, suffix) = match rest.find(['?', '#']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    let clean_path = path.trim_end_matches('/');
    format!("{scheme_host}{clean_path}{suffix}")
}

pub fn build_new_tab_tiles(
    shortcuts: &[ShortcutEntry],
    history: &[HistoryEntry],
    mode: NewTabShortcutsMode,
    limit: u32,
) -> Vec<NewTabTile> {
    let cap = clamp_new_tab_shortcuts_limit(limit) as usize;
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::with_capacity(cap);

    if matches!(mode, NewTabShortcutsMode::Custom | NewTabShortcutsMode::Mixed) {
        for s in shortcuts {
            if out.len() >= cap {
                break;
            }
            let key = normalize_tile_url(&s.url);
            if !key.is_empty() && seen.insert(key) {
                out.push(NewTabTile {
                    id: Some(s.id),
                    title: s.title.clone(),
                    url: s.url.clone(),
                    is_custom: true,
                });
            }
        }
    }

    if matches!(mode, NewTabShortcutsMode::Recent | NewTabShortcutsMode::Mixed) && out.len() < cap {
        let mut sorted: Vec<&HistoryEntry> = history.iter().collect();
        sorted.sort_by(|a, b| {
            b.visit_count
                .cmp(&a.visit_count)
                .then_with(|| b.visited_at.cmp(&a.visited_at))
        });
        for h in sorted {
            if out.len() >= cap {
                break;
            }
            let key = normalize_tile_url(&h.url);
            if !key.is_empty() && seen.insert(key) {
                out.push(NewTabTile {
                    id: None,
                    title: h.title.clone(),
                    url: h.url.clone(),
                    is_custom: false,
                });
            }
        }
    }

    out
}

impl LibraryStore {
    pub fn memory() -> Self {
        Self {
            dir: None,
            history: Vec::new(),
            bookmarks: Vec::new(),
            shortcuts: Vec::new(),
            history_dirty: false,
            history_last_saved: None,
            history_disabled: false,
        }
    }

    pub fn load(dir: PathBuf) -> Self {
        let history = persist::read_json_or_default(&dir.join(HISTORY_FILE));
        let bookmarks = persist::read_json_or_default(&dir.join(BOOKMARKS_FILE));
        let shortcuts = persist::read_json_or_default(&dir.join(SHORTCUTS_FILE));
        Self {
            dir: Some(dir),
            history,
            bookmarks,
            shortcuts,
            history_dirty: false,
            history_last_saved: None,
            history_disabled: false,
        }
    }

    pub fn load_incognito(dir: PathBuf) -> Self {
        let bookmarks = persist::read_json_or_default(&dir.join(BOOKMARKS_FILE));
        Self {
            dir: Some(dir),
            history: Vec::new(),
            bookmarks,
            shortcuts: Vec::new(),
            history_dirty: false,
            history_last_saved: None,
            history_disabled: true,
        }
    }

    fn save_history(&mut self) {
        if self.history_disabled {
            self.history_dirty = false;
            return;
        }
        if let Some(dir) = &self.dir {
            if let Err(err) = persist::write_json_atomic(&dir.join(HISTORY_FILE), &self.history) {
                eprintln!("library history write error: {err}");
                return;
            }
        }
        self.history_dirty = false;
        self.history_last_saved = Some(Instant::now());
    }

    fn mark_history_dirty(&mut self) {
        self.history_dirty = true;
        let should_flush = self
            .history_last_saved
            .is_none_or(|last| last.elapsed() >= HISTORY_THROTTLE);
        if should_flush {
            self.save_history();
        }
    }

    pub fn flush_history(&mut self) {
        if self.history_dirty {
            self.save_history();
        }
    }

    fn save_bookmarks(&self) {
        if let Some(dir) = &self.dir {
            if let Err(err) = persist::write_json_atomic(&dir.join(BOOKMARKS_FILE), &self.bookmarks) {
                eprintln!("library bookmarks write error: {err}");
            }
        }
    }

    fn save_shortcuts(&self) {
        if let Some(dir) = &self.dir {
            if let Err(err) = persist::write_json_atomic(&dir.join(SHORTCUTS_FILE), &self.shortcuts) {
                eprintln!("library shortcuts write error: {err}");
            }
        }
    }

    pub fn add_shortcut(&mut self, title: &str, url: &str) -> Result<bool, String> {
        let normalized = normalize_shortcut_url(url)?;
        let key = normalize_tile_url(&normalized);
        if self.shortcuts.iter().any(|s| normalize_tile_url(&s.url) == key) {
            return Ok(false);
        }
        let final_title = shortcut_title(title, &normalized);
        let next_id = self.shortcuts.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        self.shortcuts.push(ShortcutEntry {
            id: next_id,
            title: final_title,
            url: normalized,
        });
        self.save_shortcuts();
        Ok(true)
    }

    pub fn update_shortcut(&mut self, id: u64, title: &str, url: &str) -> Result<bool, String> {
        let Some(idx) = self.shortcuts.iter().position(|s| s.id == id) else {
            return Ok(false);
        };
        let normalized = normalize_shortcut_url(url)?;
        let key = normalize_tile_url(&normalized);
        if self
            .shortcuts
            .iter()
            .enumerate()
            .any(|(i, s)| i != idx && normalize_tile_url(&s.url) == key)
        {
            return Ok(false);
        }
        let final_title = shortcut_title(title, &normalized);
        self.shortcuts[idx].title = final_title;
        self.shortcuts[idx].url = normalized;
        self.save_shortcuts();
        Ok(true)
    }

    pub fn remove_shortcut(&mut self, id: u64) -> bool {
        let Some(idx) = self.shortcuts.iter().position(|s| s.id == id) else {
            return false;
        };
        self.shortcuts.remove(idx);
        self.save_shortcuts();
        true
    }

    pub fn record_visit(&mut self, url: &str, title: &str) -> bool {
        if self.history_disabled {
            return false;
        }
        let trimmed = url.trim();
        if !is_http_url(trimmed) {
            return false;
        }
        let next_title = title.trim();
        let (existing_title, visit_count) = self
            .history
            .iter()
            .position(|item| item.url == trimmed)
            .map(|idx| {
                let prev = self.history.remove(idx);
                (prev.title, prev.visit_count.saturating_add(1))
            })
            .unwrap_or_else(|| (String::new(), 1));
        let final_title = if next_title.is_empty() {
            existing_title
        } else {
            next_title.to_string()
        };
        self.history.insert(
            0,
            HistoryEntry {
                url: trimmed.to_string(),
                title: final_title,
                visited_at: now_secs(),
                visit_count,
            },
        );
        self.history.truncate(MAX_HISTORY);
        self.mark_history_dirty();
        true
    }

    pub fn list_history(&self, query: &str, limit: usize) -> Vec<HistoryEntry> {
        let needle = query.trim().to_ascii_lowercase();
        let cap = if limit == 0 { MAX_HISTORY } else { limit };
        self.history
            .iter()
            .filter(|item| needle.is_empty() || matches_query(&item.url, &item.title, &needle))
            .take(cap)
            .cloned()
            .collect()
    }

    pub fn delete_history(&mut self, url: &str) -> bool {
        if self.history_disabled {
            return false;
        }
        let trimmed = url.trim();
        if let Some(idx) = self.history.iter().position(|item| item.url == trimmed) {
            self.history.remove(idx);
            self.save_history();
            true
        } else {
            false
        }
    }

    pub fn list_bookmarks(&self) -> Vec<BookmarkEntry> {
        self.bookmarks.clone()
    }

    pub fn update_title(&mut self, url: &str, title: &str) -> bool {
        if self.history_disabled {
            return false;
        }
        let trimmed_url = url.trim();
        let trimmed_title = title.trim();
        if !is_http_url(trimmed_url) || trimmed_title.is_empty() {
            return false;
        }
        let mut changed = false;
        if let Some(entry) = self.history.iter_mut().find(|item| item.url == trimmed_url) {
            if entry.title != trimmed_title {
                entry.title = trimmed_title.to_string();
                changed = true;
            }
        }
        if changed {
            self.save_history();
        }
        changed
    }

    pub fn clear_history(&mut self) {
        if self.history_disabled {
            return;
        }
        self.history.clear();
        self.save_history();
    }

    pub fn clear_history_since(&mut self, since_secs: u64) -> usize {
        if self.history_disabled {
            return 0;
        }
        let before = self.history.len();
        self.history.retain(|item| item.visited_at < since_secs);
        let removed = before.saturating_sub(self.history.len());
        if removed > 0 {
            self.save_history();
        }
        removed
    }

    pub fn toggle_bookmark(&mut self, url: &str, title: &str) -> bool {
        let trimmed = url.trim();
        if !is_http_url(trimmed) {
            return false;
        }
        if let Some(idx) = self.bookmarks.iter().position(|item| item.url == trimmed) {
            self.bookmarks.remove(idx);
            self.save_bookmarks();
            false
        } else {
            let next_id = self.bookmarks.iter().map(|b| b.id).max().unwrap_or(0) + 1;
            self.bookmarks.insert(
                0,
                BookmarkEntry {
                    id: next_id,
                    url: trimmed.to_string(),
                    title: title.trim().to_string(),
                    created_at: now_secs(),
                },
            );
            self.save_bookmarks();
            true
        }
    }

    pub fn remove_bookmark(&mut self, url: &str) -> bool {
        let trimmed = url.trim();
        if let Some(idx) = self.bookmarks.iter().position(|item| item.url == trimmed) {
            self.bookmarks.remove(idx);
            self.save_bookmarks();
            true
        } else {
            false
        }
    }

    pub fn rename_bookmark(&mut self, url: &str, title: &str) -> bool {
        let trimmed_url = url.trim();
        let trimmed_title = title.trim();
        if trimmed_url.is_empty() || trimmed_title.is_empty() {
            return false;
        }
        if let Some(entry) = self.bookmarks.iter_mut().find(|item| item.url == trimmed_url) {
            if entry.title != trimmed_title {
                entry.title = trimmed_title.to_string();
                self.save_bookmarks();
                return true;
            }
        }
        false
    }

    pub fn reorder_bookmark(&mut self, url: &str, to_index: usize) -> bool {
        let trimmed = url.trim();
        if trimmed.is_empty() || self.bookmarks.len() < 2 {
            return false;
        }
        let Some(from_idx) = self.bookmarks.iter().position(|item| item.url == trimmed) else {
            return false;
        };
        let target = to_index.min(self.bookmarks.len() - 1);
        if from_idx == target {
            return false;
        }
        let item = self.bookmarks.remove(from_idx);
        self.bookmarks.insert(target, item);
        self.save_bookmarks();
        true
    }

    pub fn import_bookmarks<I>(&mut self, items: I) -> (usize, usize)
    where
        I: IntoIterator<Item = (String, String)>,
    {
        let mut seen: HashSet<String> = self.bookmarks.iter().map(|b| b.url.clone()).collect();
        let mut next_id = self.bookmarks.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        let now = now_secs();
        let mut added = 0usize;
        let mut skipped = 0usize;

        for (raw_url, raw_title) in items {
            let trimmed = raw_url.trim();
            if !is_http_url(trimmed) {
                skipped += 1;
                continue;
            }
            if !seen.insert(trimmed.to_string()) {
                skipped += 1;
                continue;
            }
            self.bookmarks.push(BookmarkEntry {
                id: next_id,
                url: trimmed.to_string(),
                title: raw_title.trim().to_string(),
                created_at: now,
            });
            next_id += 1;
            added += 1;
        }
        if added > 0 {
            self.save_bookmarks();
        }
        (added, skipped)
    }

    pub fn suggest(&self, query: &str, limit: usize) -> Vec<Suggestion> {
        let needle = query.trim().to_ascii_lowercase();
        if needle.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut seen = HashSet::new();
        let mut out = Vec::new();

        for item in &self.bookmarks {
            if out.len() >= limit {
                break;
            }
            if matches_query(&item.url, &item.title, &needle) && seen.insert(item.url.as_str()) {
                out.push(Suggestion {
                    url: item.url.clone(),
                    title: item.title.clone(),
                    is_bookmark: true,
                });
            }
        }
        let mut history_matches: Vec<&HistoryEntry> = self
            .history
            .iter()
            .filter(|item| matches_query(&item.url, &item.title, &needle) && !seen.contains(item.url.as_str()))
            .collect();
        history_matches.sort_by(|a, b| {
            b.visit_count
                .cmp(&a.visit_count)
                .then_with(|| b.visited_at.cmp(&a.visited_at))
        });
        for item in history_matches {
            if out.len() >= limit {
                break;
            }
            if seen.insert(item.url.as_str()) {
                out.push(Suggestion {
                    url: item.url.clone(),
                    title: item.title.clone(),
                    is_bookmark: false,
                });
            }
        }
        out
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        LibrarySnapshot {
            history: self.history.clone(),
            bookmarks: self.bookmarks.clone(),
            shortcuts: self.shortcuts.clone(),
        }
    }
}

fn matches_query(url: &str, title: &str, needle: &str) -> bool {
    url.to_ascii_lowercase().contains(needle) || title.to_ascii_lowercase().contains(needle)
}

#[cfg(test)]
mod tests {
    use super::LibraryStore;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn reorders_bookmarks_clamps_bounds_and_persists_to_disk() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-reorder-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let mut store = LibraryStore::load(dir.clone());
        let (added, _) = store.import_bookmarks(vec![
            ("https://a.test/".to_string(), "A".to_string()),
            ("https://b.test/".to_string(), "B".to_string()),
            ("https://c.test/".to_string(), "C".to_string()),
            ("https://d.test/".to_string(), "D".to_string()),
        ]);
        assert_eq!(added, 4);

        let urls = |st: &LibraryStore| -> Vec<String> {
            st.list_bookmarks().into_iter().map(|b| b.url).collect()
        };

        assert!(store.reorder_bookmark("https://a.test/", 2));
        assert_eq!(
            urls(&store),
            vec!["https://b.test/", "https://c.test/", "https://a.test/", "https://d.test/"]
        );

        assert!(store.reorder_bookmark("https://d.test/", 0));
        assert_eq!(
            urls(&store),
            vec!["https://d.test/", "https://b.test/", "https://c.test/", "https://a.test/"]
        );

        assert!(store.reorder_bookmark("https://d.test/", 999));
        assert_eq!(
            urls(&store),
            vec!["https://b.test/", "https://c.test/", "https://a.test/", "https://d.test/"]
        );

        assert!(!store.reorder_bookmark("https://d.test/", 3));
        assert!(!store.reorder_bookmark("https://missing.test/", 1));

        let reloaded = LibraryStore::load(dir.clone());
        assert_eq!(urls(&reloaded), urls(&store));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_bookmarks_deduplicating_existing_and_invalid_urls() {
        let mut store = LibraryStore::memory();
        assert!(store.toggle_bookmark("https://existing.test/", "Existing"));
        let (added, skipped) = store.import_bookmarks(vec![
            ("https://existing.test/".to_string(), "Dup".to_string()),
            ("https://new-one.test/".to_string(), "New One".to_string()),
            ("https://new-one.test/".to_string(), "Batch Dup".to_string()),
            ("javascript:alert(1)".to_string(), "Bad".to_string()),
        ]);
        assert_eq!(added, 1);
        assert_eq!(skipped, 3);
        assert_eq!(store.list_bookmarks().len(), 2);
    }

    #[test]
    fn persists_history_bookmarks_and_deduplicates_suggestions() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-library-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let mut store = LibraryStore::load(dir.clone());
        assert!(!store.record_visit("about:blank", "Blank"));
        assert!(store.record_visit("https://example.com/", ""));
        assert!(store.update_title("https://example.com/", "Example Site"));
        assert!(store.record_visit("https://example.com/", "Example Site"));
        assert_eq!(store.list_history("example", 10)[0].visit_count, 2);
        assert!(store.record_visit("https://docs.rs/", "Docs.rs"));
        assert_eq!(store.list_history("", 1).len(), 1);
        assert!(store.toggle_bookmark("https://example.com/", "Example Site"));

        let suggestions = store.suggest("example", 5);
        assert_eq!(suggestions.len(), 1);
        assert!(suggestions[0].is_bookmark);
        assert_eq!(suggestions[0].title, "Example Site");

        store.flush_history();
        let reloaded = LibraryStore::load(dir.clone());
        assert_eq!(reloaded.snapshot().history.len(), 2);
        assert_eq!(reloaded.snapshot().history[0].url, "https://docs.rs/");
        assert_eq!(reloaded.list_bookmarks().len(), 1);
        assert!(reloaded.list_bookmarks()[0].id > 0);

        let mut reloaded = reloaded;
        assert!(reloaded.delete_history("https://docs.rs/"));
        assert_eq!(reloaded.list_history("", 10).len(), 1);
        assert!(!reloaded.toggle_bookmark("https://example.com/", "Example Site"));
        assert!(reloaded.snapshot().bookmarks.is_empty());

        assert!(reloaded.add_shortcut("Docs", "docs.rs").unwrap());
        assert!(!reloaded.add_shortcut("Docs dup", "https://docs.rs").unwrap());
        assert!(reloaded.add_shortcut("Bad", "javascript:alert(1)").is_err());
        let saved_id = reloaded.snapshot().shortcuts[0].id;
        assert_eq!(reloaded.snapshot().shortcuts[0].url, "https://docs.rs");
        assert!(reloaded.update_shortcut(saved_id, "Rust Docs", "https://docs.rs/").unwrap());
        assert!(reloaded.update_shortcut(saved_id, "Bad", "javascript:alert(1)").is_err());
        assert_eq!(reloaded.snapshot().shortcuts[0].title, "Rust Docs");
        assert_eq!(reloaded.snapshot().shortcuts[0].url, "https://docs.rs/");
        assert!(reloaded.add_shortcut("Example", "https://example.com").unwrap());
        assert!(!reloaded.update_shortcut(saved_id, "Dup", "https://EXAMPLE.COM/").unwrap());
        assert_eq!(LibraryStore::load(dir.clone()).snapshot().shortcuts.len(), 2);
        let other_id = reloaded.snapshot().shortcuts[1].id;
        assert!(reloaded.remove_shortcut(other_id));
        assert!(reloaded.remove_shortcut(saved_id));
        assert!(reloaded.snapshot().shortcuts.is_empty());

        reloaded.clear_history();
        assert!(reloaded.snapshot().history.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sorts_history_suggestions_by_frequency_then_recency_and_clears_since() {
        let mut store = LibraryStore::memory();
        store.history = vec![
            super::HistoryEntry {
                url: "https://rare-new.example/".to_string(),
                title: "Rare New".to_string(),
                visited_at: 200,
                visit_count: 1,
            },
            super::HistoryEntry {
                url: "https://freq-old.example/".to_string(),
                title: "Freq Old".to_string(),
                visited_at: 100,
                visit_count: 5,
            },
            super::HistoryEntry {
                url: "https://freq-new.example/".to_string(),
                title: "Freq New".to_string(),
                visited_at: 150,
                visit_count: 5,
            },
        ];

        let ranked = store.suggest("example", 10);
        assert_eq!(ranked.len(), 3);
        assert_eq!(ranked[0].url, "https://freq-new.example/");
        assert_eq!(ranked[1].url, "https://freq-old.example/");
        assert_eq!(ranked[2].url, "https://rare-new.example/");

        assert_eq!(store.clear_history_since(150), 2);
        assert_eq!(store.list_history("", 10).len(), 1);
        assert_eq!(store.list_history("", 10)[0].url, "https://freq-old.example/");
    }

    #[test]
    fn builds_new_tab_tiles_for_all_modes_and_deduplicates() {
        use super::{build_new_tab_tiles, normalize_tile_url, HistoryEntry, ShortcutEntry};
        use crate::settings::NewTabShortcutsMode;

        assert_eq!(normalize_tile_url("HTTPS://Example.COM/"), "https://example.com");
        assert_eq!(normalize_tile_url("https://example.com/a/?x=1"), "https://example.com/a?x=1");

        let shortcuts = vec![
            ShortcutEntry { id: 1, title: "Docs".to_string(), url: "https://docs.rs/".to_string() },
            ShortcutEntry { id: 2, title: "Rust".to_string(), url: "https://rust-lang.org".to_string() },
        ];
        let history = vec![
            HistoryEntry { url: "https://DOCS.RS".to_string(), title: "Docs Dup".to_string(), visited_at: 300, visit_count: 10 },
            HistoryEntry { url: "https://a.example/".to_string(), title: "A".to_string(), visited_at: 100, visit_count: 5 },
            HistoryEntry { url: "https://b.example/".to_string(), title: "B".to_string(), visited_at: 200, visit_count: 5 },
            HistoryEntry { url: "https://c.example/".to_string(), title: "C".to_string(), visited_at: 250, visit_count: 2 },
            HistoryEntry { url: "https://d.example/".to_string(), title: "D".to_string(), visited_at: 260, visit_count: 1 },
        ];

        let custom = build_new_tab_tiles(&shortcuts, &history, NewTabShortcutsMode::Custom, 8);
        assert_eq!(custom.len(), 2);
        assert!(custom.iter().all(|t| t.is_custom));
        assert_eq!(custom[0].id, Some(1));
        assert_eq!(custom[1].id, Some(2));

        let recent = build_new_tab_tiles(&shortcuts, &history, NewTabShortcutsMode::Recent, 4);
        assert_eq!(recent.len(), 4);
        assert!(recent.iter().all(|t| !t.is_custom));
        assert_eq!(recent[0].url, "https://DOCS.RS");
        assert_eq!(recent[1].url, "https://b.example/");
        assert_eq!(recent[2].url, "https://a.example/");
        assert_eq!(recent[3].url, "https://c.example/");

        let mixed = build_new_tab_tiles(&shortcuts, &history, NewTabShortcutsMode::Mixed, 4);
        assert_eq!(mixed.len(), 4);
        assert!(mixed[0].is_custom && mixed[0].url == "https://docs.rs/");
        assert!(mixed[1].is_custom && mixed[1].url == "https://rust-lang.org");
        assert!(!mixed[2].is_custom && mixed[2].url == "https://b.example/");
        assert!(!mixed[3].is_custom && mixed[3].url == "https://a.example/");

        let clamped = build_new_tab_tiles(&shortcuts, &history, NewTabShortcutsMode::Recent, 1);
        assert_eq!(clamped.len(), 4);
    }

    #[test]
    fn renames_bookmark_and_ignores_empty_title() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-bookmark-rename-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let mut store = LibraryStore::load(dir.clone());
        assert!(store.toggle_bookmark("https://example.com/", "Original Title"));
        assert!(store.rename_bookmark("https://example.com/", "  Renamed Title  "));
        assert_eq!(store.list_bookmarks()[0].title, "Renamed Title");
        assert!(!store.rename_bookmark("https://example.com/", "   "));
        assert!(!store.rename_bookmark("https://missing.example/", "Other"));
        assert_eq!(store.list_bookmarks()[0].title, "Renamed Title");

        let reloaded = LibraryStore::load(dir.clone());
        assert_eq!(reloaded.list_bookmarks().len(), 1);
        assert_eq!(reloaded.list_bookmarks()[0].title, "Renamed Title");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn incognito_store_never_records_or_overwrites_history() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-incognito-lib-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let mut normal = LibraryStore::load(dir.clone());
        assert!(normal.record_visit("https://existing.example/", "Existing"));
        assert!(normal.toggle_bookmark("https://bookmarked.example/", "Saved"));
        normal.flush_history();

        let mut incog = LibraryStore::load_incognito(dir.clone());
        assert!(incog.list_history("", 20).is_empty());
        assert_eq!(incog.list_bookmarks().len(), 1);
        assert!(!incog.record_visit("https://secret.example/", "Secret"));
        assert!(!incog.update_title("https://secret.example/", "Updated"));
        incog.clear_history();
        assert_eq!(incog.clear_history_since(0), 0);
        incog.flush_history();

        let reloaded = LibraryStore::load(dir.clone());
        assert_eq!(reloaded.list_history("", 20).len(), 1);
        assert_eq!(reloaded.list_history("", 20)[0].url, "https://existing.example/");

        let _ = fs::remove_dir_all(&dir);
    }
}
