use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::persist;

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
}

impl Default for LibraryStore {
    fn default() -> Self {
        Self::memory()
    }
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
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
        }
    }

    fn save_history(&mut self) {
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
        if self.shortcuts.iter().any(|s| s.url == normalized) {
            return Ok(false);
        }
        let clean_title = title.trim();
        let final_title = if clean_title.is_empty() {
            normalized
                .split("://")
                .nth(1)
                .unwrap_or(&normalized)
                .split('/')
                .next()
                .unwrap_or(&normalized)
                .to_string()
        } else {
            clean_title.chars().take(40).collect()
        };
        let next_id = self.shortcuts.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        self.shortcuts.push(ShortcutEntry {
            id: next_id,
            title: final_title,
            url: normalized,
        });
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
        self.history.clear();
        self.save_history();
    }

    pub fn clear_history_since(&mut self, since_secs: u64) -> usize {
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
        assert_eq!(LibraryStore::load(dir.clone()).snapshot().shortcuts.len(), 1);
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
}
