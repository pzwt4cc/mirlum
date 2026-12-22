use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const MAX_HISTORY: usize = 500;
const HISTORY_FILE: &str = "history.json";
const BOOKMARKS_FILE: &str = "bookmarks.json";
const SETTINGS_FILE: &str = "settings.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub timestamp: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    pub url: String,
    pub title: String,
    pub is_bookmark: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TabPosition {
    #[default]
    Top,
    Left,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchEngine {
    #[default]
    DuckDuckGo,
    Brave,
    Google,
    Startpage,
}

impl SearchEngine {
    pub fn search_url(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "https://duckduckgo.com/",
            Self::Brave => "https://search.brave.com/search",
            Self::Google => "https://www.google.com/search",
            Self::Startpage => "https://www.startpage.com/sp/search",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub tab_position: TabPosition,
    pub search_engine: SearchEngine,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibrarySnapshot {
    pub history: Vec<HistoryEntry>,
    pub bookmarks: Vec<BookmarkEntry>,
}

pub struct LibraryStore {
    dir: Option<PathBuf>,
    history: Vec<HistoryEntry>,
    bookmarks: Vec<BookmarkEntry>,
    settings: AppSettings,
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

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    let Ok(content) = fs::read_to_string(path) else {
        return T::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

impl LibraryStore {
    pub fn memory() -> Self {
        Self {
            dir: None,
            history: Vec::new(),
            bookmarks: Vec::new(),
            settings: AppSettings::default(),
        }
    }

    pub fn load(dir: PathBuf) -> Self {
        let history = read_json(&dir.join(HISTORY_FILE));
        let bookmarks = read_json(&dir.join(BOOKMARKS_FILE));
        let settings = read_json(&dir.join(SETTINGS_FILE));
        Self {
            dir: Some(dir),
            history,
            bookmarks,
            settings,
        }
    }

    fn save_history(&self) {
        if let Some(dir) = &self.dir {
            if let Err(err) = write_json(&dir.join(HISTORY_FILE), &self.history) {
                eprintln!("library history write error: {err}");
            }
        }
    }

    fn save_bookmarks(&self) {
        if let Some(dir) = &self.dir {
            if let Err(err) = write_json(&dir.join(BOOKMARKS_FILE), &self.bookmarks) {
                eprintln!("library bookmarks write error: {err}");
            }
        }
    }

    fn save_settings(&self) {
        if let Some(dir) = &self.dir {
            if let Err(err) = write_json(&dir.join(SETTINGS_FILE), &self.settings) {
                eprintln!("library settings write error: {err}");
            }
        }
    }

    pub fn settings(&self) -> AppSettings {
        self.settings.clone()
    }

    pub fn tab_position(&self) -> TabPosition {
        self.settings.tab_position
    }

    pub fn set_tab_position(&mut self, position: TabPosition) -> TabPosition {
        self.settings.tab_position = position;
        self.save_settings();
        position
    }

    pub fn search_engine(&self) -> SearchEngine {
        self.settings.search_engine
    }

    pub fn set_search_engine(&mut self, engine: SearchEngine) -> AppSettings {
        self.settings.search_engine = engine;
        self.save_settings();
        self.settings.clone()
    }

    pub fn record_visit(&mut self, url: &str, title: &str) -> bool {
        let trimmed = url.trim();
        if !is_http_url(trimmed) {
            return false;
        }
        let next_title = title.trim();
        let existing_title = self
            .history
            .iter()
            .position(|item| item.url == trimmed)
            .map(|idx| self.history.remove(idx).title)
            .unwrap_or_default();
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
                timestamp: now_secs(),
            },
        );
        self.history.truncate(MAX_HISTORY);
        self.save_history();
        true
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
            self.bookmarks.insert(
                0,
                BookmarkEntry {
                    url: trimmed.to_string(),
                    title: title.trim().to_string(),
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
        for item in &self.history {
            if out.len() >= limit {
                break;
            }
            if matches_query(&item.url, &item.title, &needle) && seen.insert(item.url.as_str()) {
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
        assert!(store.record_visit("https://docs.rs/", "Docs.rs"));
        assert!(store.toggle_bookmark("https://example.com/", "Example Site"));

        let suggestions = store.suggest("example", 5);
        assert_eq!(suggestions.len(), 1);
        assert!(suggestions[0].is_bookmark);
        assert_eq!(suggestions[0].title, "Example Site");

        let reloaded = LibraryStore::load(dir.clone());
        assert_eq!(reloaded.snapshot().history.len(), 2);
        assert_eq!(reloaded.snapshot().history[0].url, "https://docs.rs/");
        assert_eq!(reloaded.snapshot().bookmarks.len(), 1);

        let mut reloaded = reloaded;
        assert!(!reloaded.toggle_bookmark("https://example.com/", "Example Site"));
        assert!(reloaded.snapshot().bookmarks.is_empty());

        reloaded.clear_history();
        assert!(reloaded.snapshot().history.is_empty());

        assert_eq!(reloaded.tab_position(), super::TabPosition::Top);
        assert_eq!(reloaded.search_engine(), super::SearchEngine::DuckDuckGo);
        reloaded.set_tab_position(super::TabPosition::Left);
        reloaded.set_search_engine(super::SearchEngine::Brave);
        let reopened = LibraryStore::load(dir.clone());
        assert_eq!(reopened.tab_position(), super::TabPosition::Left);
        assert_eq!(reopened.search_engine(), super::SearchEngine::Brave);

        let _ = fs::remove_dir_all(&dir);
    }
}
