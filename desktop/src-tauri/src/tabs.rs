use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TabInfo {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub has_webview: bool,
    pub pinned: bool,
    pub favicon: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TabsSnapshot {
    pub tabs: Vec<TabInfo>,
    pub active_tab_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionData {
    pub tabs: Vec<SavedTab>,
    pub active_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloseResult {
    pub closed_had_webview: bool,
    pub active_tab_id: u64,
}

const MAX_CLOSED_STACK: usize = 20;

pub struct TabStore {
    next_id: u64,
    tabs: Vec<TabInfo>,
    active_tab_id: u64,
    closed_stack: Vec<String>,
}

impl Default for TabStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TabStore {
    pub fn new() -> Self {
        let first = Self::empty_tab(1, String::new());
        Self {
            next_id: 2,
            tabs: vec![first],
            active_tab_id: 1,
            closed_stack: Vec::new(),
        }
    }

    pub fn webview_label(id: u64) -> String {
        format!("content-{id}")
    }

    fn empty_tab(id: u64, url: String) -> TabInfo {
        TabInfo {
            id,
            url,
            title: String::new(),
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            has_webview: false,
            pinned: false,
            favicon: None,
        }
    }

    pub fn active_id(&self) -> u64 {
        self.active_tab_id
    }

    pub fn active(&self) -> Option<&TabInfo> {
        self.tabs.iter().find(|tab| tab.id == self.active_tab_id)
    }

    pub fn get(&self, id: u64) -> Option<&TabInfo> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut TabInfo> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    pub fn create(&mut self, url: String) -> TabInfo {
        let id = self.next_id;
        self.next_id += 1;
        let tab = Self::empty_tab(id, url);
        self.tabs.push(tab.clone());
        self.active_tab_id = id;
        tab
    }

    pub fn switch(&mut self, id: u64) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active_tab_id = id;
            true
        } else {
            false
        }
    }

    pub fn select_by_index(&mut self, index: usize) -> Option<u64> {
        if self.tabs.is_empty() {
            return None;
        }
        let target = if index >= 8 {
            self.tabs.last()
        } else {
            self.tabs.get(index)
        }?;
        let id = target.id;
        self.active_tab_id = id;
        Some(id)
    }

    pub fn cycle(&mut self, forward: bool) -> Option<u64> {
        let len = self.tabs.len();
        if len <= 1 {
            return None;
        }
        let idx = self.tabs.iter().position(|tab| tab.id == self.active_tab_id)?;
        let next_idx = if forward {
            (idx + 1) % len
        } else {
            (idx + len - 1) % len
        };
        let next_id = self.tabs[next_idx].id;
        self.active_tab_id = next_id;
        Some(next_id)
    }

    pub fn toggle_pin(&mut self, id: u64) -> Option<bool> {
        let idx = self.tabs.iter().position(|tab| tab.id == id)?;
        let next = !self.tabs[idx].pinned;
        self.tabs[idx].pinned = next;
        let tab = self.tabs.remove(idx);
        if next {
            let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
            self.tabs.insert(insert_at, tab);
        } else {
            let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
            self.tabs.insert(insert_at, tab);
        }
        Some(next)
    }

    pub fn duplicate(&mut self, id: u64) -> Option<TabInfo> {
        let url = self.get(id)?.url.clone();
        Some(self.create(url))
    }

    pub fn reopen_closed(&mut self) -> Option<TabInfo> {
        let url = self.closed_stack.pop()?;
        Some(self.create(url))
    }

    pub fn close(&mut self, id: u64) -> Option<CloseResult> {
        let idx = self.tabs.iter().position(|tab| tab.id == id)?;
        let removed = self.tabs.remove(idx);
        if !removed.url.trim().is_empty() {
            self.closed_stack.push(removed.url.clone());
            if self.closed_stack.len() > MAX_CLOSED_STACK {
                self.closed_stack.remove(0);
            }
        }
        if self.tabs.is_empty() {
            let replacement = self.create(String::new());
            return Some(CloseResult {
                closed_had_webview: removed.has_webview,
                active_tab_id: replacement.id,
            });
        }
        if self.active_tab_id == id {
            let next_idx = idx.min(self.tabs.len() - 1);
            self.active_tab_id = self.tabs[next_idx].id;
        }
        Some(CloseResult {
            closed_had_webview: removed.has_webview,
            active_tab_id: self.active_tab_id,
        })
    }

    pub fn webview_ids(&self) -> Vec<u64> {
        self.tabs
            .iter()
            .filter(|tab| tab.has_webview)
            .map(|tab| tab.id)
            .collect()
    }

    pub fn to_session(&self) -> SessionData {
        let active_index = self
            .tabs
            .iter()
            .position(|tab| tab.id == self.active_tab_id)
            .unwrap_or(0);
        let tabs = self
            .tabs
            .iter()
            .map(|tab| SavedTab {
                url: tab.url.clone(),
                title: tab.title.clone(),
                pinned: tab.pinned,
            })
            .collect();
        SessionData { tabs, active_index }
    }

    pub fn restore(&mut self, session: SessionData, allowed_url: impl Fn(&str) -> bool) {
        let mut restored = Vec::new();
        let mut next_active = None;
        let mut id = 1u64;
        for (idx, saved) in session.tabs.into_iter().enumerate() {
            let trimmed = saved.url.trim();
            if !trimmed.is_empty() && !allowed_url(trimmed) {
                continue;
            }
            if trimmed.is_empty() {
                continue;
            }
            if idx == session.active_index {
                next_active = Some(id);
            }
            restored.push(TabInfo {
                id,
                url: trimmed.to_string(),
                title: saved.title,
                loading: false,
                can_go_back: false,
                can_go_forward: false,
                has_webview: false,
                pinned: saved.pinned,
                favicon: None,
            });
            id += 1;
        }
        if restored.is_empty() {
            return;
        }
        self.active_tab_id = next_active.unwrap_or(restored[0].id);
        self.next_id = id;
        self.tabs = restored;
    }

    pub fn save_session(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = serde_json::to_string_pretty(&self.to_session()).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, body).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })
    }

    pub fn load_session(path: &Path) -> Option<SessionData> {
        let raw = fs::read_to_string(path).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn snapshot(&self) -> TabsSnapshot {
        TabsSnapshot {
            tabs: self.tabs.clone(),
            active_tab_id: self.active_tab_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TabStore;

    #[test]
    fn creates_switches_and_closes_tabs_safely() {
        let mut store = TabStore::new();
        assert_eq!(store.active_id(), 1);
        assert_eq!(store.snapshot().tabs.len(), 1);

        let second = store.create("https://example.com/".to_string());
        assert_eq!(second.id, 2);
        assert_eq!(store.active_id(), 2);
        if let Some(tab) = store.get_mut(2) {
            tab.has_webview = true;
        }

        assert!(store.switch(1));
        assert_eq!(store.active_id(), 1);
        assert!(!store.switch(99));

        assert!(store.switch(2));
        let closed = store.close(2).unwrap();
        assert!(closed.closed_had_webview);
        assert_eq!(closed.active_tab_id, 1);

        let last_closed = store.close(1).unwrap();
        assert!(!last_closed.closed_had_webview);
        assert_eq!(store.snapshot().tabs.len(), 1);
        assert_eq!(store.active_id(), 3);
        assert_eq!(store.active().unwrap().url, "");
    }

    #[test]
    fn cycles_tabs_with_wrap_around() {
        let mut store = TabStore::new();
        assert_eq!(store.cycle(true), None);

        store.create("https://two.example/".to_string());
        store.create("https://three.example/".to_string());
        assert_eq!(store.active_id(), 3);

        assert_eq!(store.cycle(true), Some(1));
        assert_eq!(store.cycle(true), Some(2));
        assert_eq!(store.cycle(false), Some(1));
        assert_eq!(store.cycle(false), Some(3));
        assert_eq!(store.select_by_index(0), Some(1));
        assert_eq!(store.select_by_index(1), Some(2));
        assert_eq!(store.select_by_index(7), None);
        assert_eq!(store.select_by_index(8), Some(3));
    }

    #[test]
    fn pins_duplicates_and_reopens_closed_tabs() {
        let mut store = TabStore::new();
        if let Some(t) = store.get_mut(1) {
            t.url = "https://one.example/".to_string();
        }
        store.create("https://two.example/".to_string());
        assert_eq!(store.toggle_pin(2), Some(true));
        assert_eq!(store.snapshot().tabs[0].id, 2);
        assert!(store.snapshot().tabs[0].pinned);

        let dup = store.duplicate(2).unwrap();
        assert_eq!(dup.url, "https://two.example/");

        store.close(dup.id);
        let reopened = store.reopen_closed().unwrap();
        assert_eq!(reopened.url, "https://two.example/");
        assert_eq!(store.toggle_pin(2), Some(false));
        assert!(!store.get(2).unwrap().pinned);
    }

    #[test]
    fn restores_valid_session_tabs_lazily() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let mut store = TabStore::new();
        store.create("https://example.com/".to_string());
        store.toggle_pin(2);
        if let Some(t) = store.get_mut(2) {
            t.title = "Example".to_string();
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("mirlum-session-test-{stamp}.json"));
        store.save_session(&path).unwrap();

        let mut loaded = TabStore::load_session(&path).unwrap();
        loaded.tabs.push(super::SavedTab {
            url: "javascript:alert(1)".to_string(),
            title: "Bad".to_string(),
            pinned: false,
        });
        let mut restored = TabStore::new();
        restored.restore(loaded, |u| u.starts_with("https://"));
        let snap = restored.snapshot();
        assert_eq!(snap.tabs.len(), 1);
        assert_eq!(snap.tabs[0].url, "https://example.com/");
        assert!(snap.tabs[0].pinned);
        assert!(!snap.tabs[0].has_webview);

        let _ = std::fs::remove_file(&path);
    }
}
