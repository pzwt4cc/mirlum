use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::persist;
use crate::settings::StartupMode;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabFolder {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TabInfo {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub has_webview: bool,
    pub unloaded: bool,
    pub pinned: bool,
    pub favicon: Option<String>,
    pub folder_id: Option<u64>,
    pub zoom: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TabsSnapshot {
    pub tabs: Vec<TabInfo>,
    pub folders: Vec<TabFolder>,
    pub active_tab_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub folder_id: Option<u64>,
    #[serde(default)]
    pub favicon: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosedTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub folder_id: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionData {
    pub tabs: Vec<SavedTab>,
    #[serde(default)]
    pub folders: Vec<TabFolder>,
    pub active_index: usize,
    #[serde(default)]
    pub closed_tabs: Vec<ClosedTab>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloseResult {
    pub closed_had_webview: bool,
    pub active_tab_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderDeleteResult {
    pub removed_tabs: Vec<(u64, bool)>,
    pub active_tab_id: u64,
}

const MAX_CLOSED_STACK: usize = 25;
const DEFAULT_FOLDER_NAME: &str = "New Folder";

pub struct TabStore {
    next_id: u64,
    next_folder_id: u64,
    tabs: Vec<TabInfo>,
    folders: Vec<TabFolder>,
    folders_path: Option<PathBuf>,
    active_tab_id: u64,
    closed_stack: Vec<ClosedTab>,
}

impl Default for TabStore {
    fn default() -> Self {
        Self::new()
    }
}

fn normalize_folder_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        DEFAULT_FOLDER_NAME.to_string()
    } else {
        trimmed.chars().take(60).collect()
    }
}

impl TabStore {
    pub fn new() -> Self {
        let first = Self::empty_tab(1, String::new(), None);
        Self {
            next_id: 2,
            next_folder_id: 1,
            tabs: vec![first],
            folders: Vec::new(),
            folders_path: None,
            active_tab_id: 1,
            closed_stack: Vec::new(),
        }
    }

    pub fn webview_label(id: u64) -> String {
        format!("content-{id}")
    }

    fn empty_tab(id: u64, url: String, folder_id: Option<u64>) -> TabInfo {
        TabInfo {
            id,
            url,
            title: String::new(),
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            has_webview: false,
            unloaded: false,
            pinned: false,
            favicon: None,
            folder_id,
            zoom: 1.0,
        }
    }

    pub fn load_folders(&mut self, path: PathBuf) {
        let loaded: Vec<TabFolder> = persist::read_json_or_default(&path);
        let max_id = loaded.iter().map(|f| f.id).max().unwrap_or(0);
        self.next_folder_id = max_id.saturating_add(1).max(1);
        self.folders = loaded;
        self.folders_path = Some(path);
    }

    fn save_folders(&self) {
        if let Some(path) = &self.folders_path {
            if let Err(err) = persist::write_json_atomic(path, &self.folders) {
                eprintln!("folders write error: {err}");
            }
        }
    }

    fn has_folder(&self, id: u64) -> bool {
        self.folders.iter().any(|folder| folder.id == id)
    }

    pub fn folder_create(&mut self, name: String) -> TabFolder {
        let id = self.next_folder_id;
        self.next_folder_id = self.next_folder_id.saturating_add(1);
        let folder = TabFolder {
            id,
            name: normalize_folder_name(&name),
            collapsed: false,
        };
        self.folders.push(folder.clone());
        self.save_folders();
        folder
    }

    pub fn folder_rename(&mut self, id: u64, name: String) -> bool {
        if name.trim().is_empty() {
            return false;
        }
        let Some(folder) = self.folders.iter_mut().find(|folder| folder.id == id) else {
            return false;
        };
        folder.name = normalize_folder_name(&name);
        self.save_folders();
        true
    }

    pub fn folder_toggle(&mut self, id: u64) -> Option<bool> {
        let folder = self.folders.iter_mut().find(|folder| folder.id == id)?;
        folder.collapsed = !folder.collapsed;
        let collapsed = folder.collapsed;
        self.save_folders();
        Some(collapsed)
    }

    pub fn folder_delete(&mut self, id: u64, delete_tabs: bool) -> Option<FolderDeleteResult> {
        let idx = self.folders.iter().position(|folder| folder.id == id)?;
        self.folders.remove(idx);
        let mut removed_tabs = Vec::new();
        if delete_tabs {
            let active_idx = self.tabs.iter().position(|tab| tab.id == self.active_tab_id);
            self.tabs.retain(|tab| {
                if tab.folder_id == Some(id) {
                    removed_tabs.push((tab.id, tab.has_webview));
                    false
                } else {
                    true
                }
            });
            if self.tabs.is_empty() {
                let replacement = self.create(String::new());
                self.active_tab_id = replacement.id;
            } else if !self.tabs.iter().any(|tab| tab.id == self.active_tab_id) {
                let next_idx = active_idx.unwrap_or(0).min(self.tabs.len() - 1);
                self.active_tab_id = self.tabs[next_idx].id;
            }
        } else {
            for tab in &mut self.tabs {
                if tab.folder_id == Some(id) {
                    tab.folder_id = None;
                }
            }
        }
        self.save_folders();
        Some(FolderDeleteResult {
            removed_tabs,
            active_tab_id: self.active_tab_id,
        })
    }

    pub fn tab_move_to_folder(&mut self, tab_id: u64, folder_id: Option<u64>) -> bool {
        if let Some(fid) = folder_id {
            if !self.has_folder(fid) {
                return false;
            }
        }
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) else {
            return false;
        };
        if tab.pinned && folder_id.is_some() {
            return false;
        }
        if tab.folder_id == folder_id {
            return false;
        }
        tab.folder_id = folder_id;
        true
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
        self.create_in_folder(url, None)
    }

    pub fn create_in_folder(&mut self, url: String, folder_id: Option<u64>) -> TabInfo {
        let valid_folder = folder_id.filter(|fid| self.has_folder(*fid));
        let id = self.next_id;
        self.next_id += 1;
        let tab = Self::empty_tab(id, url, valid_folder);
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
        if next {
            self.tabs[idx].folder_id = None;
        }
        let tab = self.tabs.remove(idx);
        let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
        self.tabs.insert(insert_at, tab);
        Some(next)
    }

    pub fn duplicate(&mut self, id: u64) -> Option<TabInfo> {
        let (url, folder_id) = {
            let tab = self.get(id)?;
            (tab.url.clone(), tab.folder_id)
        };
        Some(self.create_in_folder(url, folder_id))
    }

    pub fn reopen_closed(&mut self) -> Option<TabInfo> {
        let closed = self.closed_stack.pop()?;
        let valid_folder = closed.folder_id.filter(|fid| self.has_folder(*fid));
        let id = self.next_id;
        self.next_id += 1;
        let mut tab = Self::empty_tab(id, closed.url, valid_folder);
        tab.title = closed.title;
        let insert_at = closed.index.min(self.tabs.len());
        self.tabs.insert(insert_at, tab.clone());
        self.active_tab_id = id;
        Some(tab)
    }

    fn pick_loaded_fallback(&self, exclude_id: u64, near_idx: usize) -> Option<u64> {
        self.tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.id != exclude_id
                    && (t.has_webview
                        || t.url.trim().is_empty()
                        || t.url.starts_with("mirlum://"))
            })
            .min_by_key(|(i, _)| i.abs_diff(near_idx))
            .map(|(_, t)| t.id)
    }

    pub fn unload(&mut self, id: u64) -> Option<CloseResult> {
        let idx = self.tabs.iter().position(|tab| tab.id == id)?;
        let had_webview = {
            let tab = &mut self.tabs[idx];
            let had = tab.has_webview;
            let http = tab.url.starts_with("http://") || tab.url.starts_with("https://");
            tab.has_webview = false;
            tab.loading = false;
            tab.can_go_back = false;
            tab.can_go_forward = false;
            tab.unloaded = http;
            had
        };
        if self.active_tab_id == id {
            if let Some(next_id) = self.pick_loaded_fallback(id, idx) {
                self.active_tab_id = next_id;
            } else {
                let replacement = self.create(String::new());
                self.active_tab_id = replacement.id;
            }
        }
        Some(CloseResult {
            closed_had_webview: had_webview,
            active_tab_id: self.active_tab_id,
        })
    }

    pub fn close(&mut self, id: u64) -> Option<CloseResult> {
        let idx = self.tabs.iter().position(|tab| tab.id == id)?;
        let removed = self.tabs.remove(idx);
        if !removed.url.trim().is_empty() {
            self.closed_stack.push(ClosedTab {
                url: removed.url,
                title: removed.title,
                index: idx,
                folder_id: removed.folder_id,
            });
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

    pub fn tab_urls(&self) -> Vec<(u64, String)> {
        self.tabs.iter().map(|tab| (tab.id, tab.url.clone())).collect()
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
                folder_id: tab.folder_id,
                favicon: tab.favicon.clone(),
            })
            .collect();
        SessionData {
            tabs,
            folders: self.folders.clone(),
            active_index,
            closed_tabs: self.closed_stack.clone(),
        }
    }

    pub fn restore(&mut self, session: SessionData, allowed_url: impl Fn(&str) -> bool) {
        self.restore_with_mode(session, StartupMode::Restore, allowed_url);
    }

    pub fn restore_with_mode(
        &mut self,
        session: SessionData,
        mode: StartupMode,
        allowed_url: impl Fn(&str) -> bool,
    ) {
        if !session.folders.is_empty() {
            let max_id = session.folders.iter().map(|f| f.id).max().unwrap_or(0);
            self.next_folder_id = max_id.saturating_add(1).max(1);
            self.folders = session.folders;
        }
        let mut restored = Vec::new();
        let mut next_active = None;
        let mut id = 1u64;
        for (idx, saved) in session.tabs.into_iter().enumerate() {
            let trimmed = saved.url.trim();
            if !trimmed.is_empty() && !allowed_url(trimmed) {
                continue;
            }
            let folder_id = if saved.pinned {
                None
            } else {
                saved.folder_id.filter(|fid| self.has_folder(*fid))
            };
            if mode == StartupMode::Clean && folder_id.is_none() {
                continue;
            }
            if mode == StartupMode::Restore && idx == session.active_index {
                next_active = Some(id);
            }
            let is_http = trimmed.starts_with("http://") || trimmed.starts_with("https://");
            restored.push(TabInfo {
                id,
                url: trimmed.to_string(),
                title: saved.title,
                loading: false,
                can_go_back: false,
                can_go_forward: false,
                has_webview: false,
                unloaded: is_http,
                pinned: saved.pinned,
                favicon: saved.favicon,
                folder_id,
                zoom: 1.0,
            });
            id += 1;
        }
        if mode == StartupMode::Clean {
            let fresh = Self::empty_tab(id, String::new(), None);
            self.active_tab_id = fresh.id;
            self.next_id = id + 1;
            restored.push(fresh);
            self.tabs = restored;
            self.closed_stack.clear();
            return;
        }
        self.closed_stack = session
            .closed_tabs
            .into_iter()
            .filter(|c| !c.url.trim().is_empty() && allowed_url(c.url.trim()))
            .rev()
            .take(MAX_CLOSED_STACK)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if restored.is_empty() {
            return;
        }
        self.active_tab_id = next_active.unwrap_or(restored[0].id);
        self.next_id = id;
        self.tabs = restored;
    }

    pub fn save_session(&self, path: &Path) -> Result<(), String> {
        persist::write_json_atomic(path, &self.to_session())
    }

    pub fn load_session(path: &Path) -> Option<SessionData> {
        let raw = std::fs::read_to_string(path).ok()?;
        if raw.trim().is_empty() {
            return None;
        }
        serde_json::from_str(&raw).ok()
    }

    pub fn snapshot(&self) -> TabsSnapshot {
        TabsSnapshot {
            tabs: self.tabs.clone(),
            folders: self.folders.clone(),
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
            folder_id: None,
            favicon: None,
        });
        let mut restored = TabStore::new();
        restored.restore(loaded, |u| u.starts_with("https://"));
        let snap = restored.snapshot();
        assert_eq!(snap.tabs.len(), 2);
        assert_eq!(snap.tabs[0].url, "https://example.com/");
        assert!(snap.tabs[0].pinned);
        assert!(!snap.tabs[0].has_webview);
        assert_eq!(snap.tabs[1].url, "");

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn manages_tab_folders_and_preserves_tabs_on_delete() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("mirlum-folders-test-{stamp}.json"));

        let mut store = TabStore::new();
        store.load_folders(path.clone());

        let unnamed = store.folder_create("   ".to_string());
        assert_eq!(unnamed.name, "New Folder");
        assert!(!unnamed.collapsed);

        assert!(!store.folder_rename(unnamed.id, "  ".to_string()));
        assert!(store.folder_rename(unnamed.id, "Work".to_string()));
        assert_eq!(store.snapshot().folders[0].name, "Work");

        assert_eq!(store.folder_toggle(unnamed.id), Some(true));
        assert!(store.snapshot().folders[0].collapsed);
        assert_eq!(store.folder_toggle(unnamed.id), Some(false));
        assert!(!store.snapshot().folders[0].collapsed);

        let tab_in = store.create_in_folder("https://work.example/".to_string(), Some(unnamed.id));
        assert_eq!(tab_in.folder_id, Some(unnamed.id));
        let tab_lazy = store.create_in_folder("https://lazy.example/".to_string(), Some(unnamed.id));
        store.unload(tab_lazy.id);
        assert!(store.get(tab_lazy.id).unwrap().unloaded);

        assert!(!store.tab_move_to_folder(1, Some(999)));
        assert!(store.tab_move_to_folder(1, Some(unnamed.id)));
        assert_eq!(store.get(1).unwrap().folder_id, Some(unnamed.id));

        assert!(store.tab_move_to_folder(1, None));
        assert_eq!(store.get(1).unwrap().folder_id, None);

        assert!(store.tab_move_to_folder(1, Some(unnamed.id)));
        let mut reloaded = TabStore::new();
        reloaded.load_folders(path.clone());
        assert_eq!(reloaded.snapshot().folders.len(), 1);
        assert_eq!(reloaded.snapshot().folders[0].name, "Work");

        assert!(store.folder_delete(unnamed.id, false).is_some());
        assert!(store.snapshot().folders.is_empty());
        assert_eq!(store.snapshot().tabs.len(), 3);
        assert_eq!(store.get(1).unwrap().folder_id, None);
        assert_eq!(store.get(tab_in.id).unwrap().folder_id, None);
        assert_eq!(store.get(tab_lazy.id).unwrap().folder_id, None);
        assert!(store.get(tab_lazy.id).unwrap().unloaded);
        assert!(store.folder_delete(unnamed.id, false).is_none());

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn deletes_folder_with_tabs_including_unloaded_and_keeps_valid_active_tab() {
        let mut store = TabStore::new();
        let folder = store.folder_create("Temp".to_string());
        let tab_loaded = store.create_in_folder("https://a.example/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(tab_loaded.id) {
            t.has_webview = true;
        }
        let tab_lazy = store.create_in_folder("https://b.example/".to_string(), Some(folder.id));
        store.unload(tab_lazy.id);
        store.switch(tab_loaded.id);

        let res = store.folder_delete(folder.id, true).expect("folder removed");
        assert!(store.snapshot().folders.is_empty());
        assert_eq!(res.removed_tabs, vec![(tab_loaded.id, true), (tab_lazy.id, false)]);
        assert_eq!(res.active_tab_id, 1);
        assert_eq!(store.active_id(), 1);
        assert_eq!(store.snapshot().tabs.len(), 1);

        let all_folder = store.folder_create("All".to_string());
        assert!(store.tab_move_to_folder(1, Some(all_folder.id)));
        let res_all = store.folder_delete(all_folder.id, true).expect("all folder removed");
        assert_eq!(res_all.removed_tabs.len(), 1);
        assert_eq!(store.snapshot().tabs.len(), 1);
        assert_ne!(res_all.active_tab_id, 1);
        assert_eq!(store.active_id(), res_all.active_tab_id);
        assert!(store.get(res_all.active_tab_id).unwrap().url.is_empty());
    }

    #[test]
    fn persists_folders_active_tab_blank_tabs_and_closed_stack() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("mirlum-full-session-{stamp}.json"));

        assert!(TabStore::load_session(&path).is_none());
        std::fs::write(&path, "   ").unwrap();
        assert!(TabStore::load_session(&path).is_none());
        std::fs::write(&path, "{broken").unwrap();
        assert!(TabStore::load_session(&path).is_none());

        let mut store = TabStore::new();
        let folder = store.folder_create("Research".to_string());
        store.folder_toggle(folder.id);
        let second = store.create_in_folder("https://rust-lang.org/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(second.id) {
            t.title = "Rust".to_string();
        }
        let internal = store.create("mirlum://settings".to_string());
        if let Some(t) = store.get_mut(internal.id) {
            t.title = "Settings".to_string();
        }
        let closed = store.create("https://closed.example/".to_string());
        if let Some(t) = store.get_mut(closed.id) {
            t.title = "Closed".to_string();
        }
        store.close(closed.id);
        assert!(store.switch(second.id));
        store.save_session(&path).unwrap();

        let loaded = TabStore::load_session(&path).unwrap();
        let mut restored = TabStore::new();
        restored.restore(loaded, |u| u.starts_with("https://") || u.starts_with("mirlum://"));
        let snap = restored.snapshot();
        assert_eq!(snap.folders.len(), 1);
        assert_eq!(snap.folders[0].name, "Research");
        assert!(snap.folders[0].collapsed);
        assert_eq!(snap.tabs.len(), 3);
        assert_eq!(snap.tabs[0].url, "");
        assert_eq!(snap.tabs[1].url, "https://rust-lang.org/");
        assert_eq!(snap.tabs[1].title, "Rust");
        assert_eq!(snap.tabs[1].folder_id, Some(folder.id));
        assert!(!snap.tabs[1].has_webview);
        assert_eq!(snap.tabs[2].url, "mirlum://settings");
        assert_eq!(snap.active_tab_id, snap.tabs[1].id);

        let reopened = restored.reopen_closed().unwrap();
        assert_eq!(reopened.url, "https://closed.example/");
        assert_eq!(reopened.title, "Closed");

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn reopens_closed_tabs_lifo_with_metadata_and_cap() {
        let mut store = TabStore::new();
        assert!(store.reopen_closed().is_none());

        let blank = store.create("   ".to_string());
        store.close(blank.id);
        assert!(store.reopen_closed().is_none());

        let folder = store.folder_create("Work".to_string());
        let first = store.create_in_folder("https://first.example/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(first.id) {
            t.title = "First".to_string();
        }
        let second = store.create("https://second.example/".to_string());
        if let Some(t) = store.get_mut(second.id) {
            t.title = "Second".to_string();
        }
        let _third = store.create("https://third.example/".to_string());

        store.close(first.id);
        store.close(second.id);

        let reopened_second = store.reopen_closed().unwrap();
        assert_eq!(reopened_second.url, "https://second.example/");
        assert_eq!(reopened_second.title, "Second");
        assert_eq!(store.snapshot().tabs[1].id, reopened_second.id);

        let reopened_first = store.reopen_closed().unwrap();
        assert_eq!(reopened_first.url, "https://first.example/");
        assert_eq!(reopened_first.title, "First");
        assert_eq!(reopened_first.folder_id, Some(folder.id));
        assert_eq!(store.snapshot().tabs[1].id, reopened_first.id);
        assert!(store.reopen_closed().is_none());

        for i in 0..(super::MAX_CLOSED_STACK + 3) {
            let tab = store.create(format!("https://cap-{i}.example/"));
            store.close(tab.id);
        }
        let mut reopened_count = 0;
        let mut newest = String::new();
        while let Some(tab) = store.reopen_closed() {
            if reopened_count == 0 {
                newest = tab.url;
            }
            reopened_count += 1;
        }
        assert_eq!(reopened_count, super::MAX_CLOSED_STACK);
        assert_eq!(newest, format!("https://cap-{}.example/", super::MAX_CLOSED_STACK + 2));
    }

    #[test]
    fn restores_clean_and_restore_modes_with_lazy_tabs() {
        use crate::settings::StartupMode;

        let mut store = TabStore::new();
        let folder = store.folder_create("Work".to_string());
        if let Some(t) = store.get_mut(1) {
            t.url = "https://root-one.example/".to_string();
            t.title = "Root One".to_string();
        }
        let in_folder = store.create_in_folder("https://docs.rs/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(in_folder.id) {
            t.title = "Docs".to_string();
            t.favicon = Some("https://docs.rs/favicon.ico".to_string());
        }
        let root_two = store.create("https://root-two.example/".to_string());
        let closed = store.create("https://closed.example/".to_string());
        store.close(closed.id);
        assert!(store.switch(root_two.id));
        let session = store.to_session();

        let mut clean = TabStore::new();
        clean.restore_with_mode(session.clone(), StartupMode::Clean, |u| u.starts_with("https://"));
        let clean_snap = clean.snapshot();
        assert_eq!(clean_snap.folders.len(), 1);
        assert_eq!(clean_snap.tabs.len(), 2);
        let folder_tab = clean_snap.tabs.iter().find(|t| t.folder_id == Some(folder.id)).unwrap();
        assert_eq!(folder_tab.url, "https://docs.rs/");
        assert_eq!(folder_tab.title, "Docs");
        assert_eq!(folder_tab.favicon.as_deref(), Some("https://docs.rs/favicon.ico"));
        assert!(folder_tab.unloaded);
        assert!(!folder_tab.has_webview);
        let active_clean = clean.active().unwrap();
        assert_eq!(active_clean.url, "");
        assert!(!active_clean.unloaded);
        assert!(clean.reopen_closed().is_none());

        let mut full = TabStore::new();
        full.restore_with_mode(session, StartupMode::Restore, |u| u.starts_with("https://"));
        let full_snap = full.snapshot();
        assert_eq!(full_snap.folders.len(), 1);
        assert_eq!(full_snap.tabs.len(), 3);
        assert!(full_snap.tabs.iter().all(|t| t.unloaded && !t.has_webview));
        assert_eq!(full.active().unwrap().url, "https://root-two.example/");
        assert_eq!(full.reopen_closed().unwrap().url, "https://closed.example/");
    }

    #[test]
    fn unloads_folder_tab_without_removing_and_picks_safe_focus() {
        let mut store = TabStore::new();
        let folder = store.folder_create("Read".to_string());
        let first = store.create_in_folder("https://a.example/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(first.id) {
            t.title = "A".to_string();
            t.favicon = Some("https://a.example/fav.ico".to_string());
            t.has_webview = true;
        }
        let res = store.unload(first.id).unwrap();
        assert!(res.closed_had_webview);
        assert_eq!(res.active_tab_id, 1);
        let unloaded = store.get(first.id).unwrap();
        assert_eq!(unloaded.folder_id, Some(folder.id));
        assert_eq!(unloaded.url, "https://a.example/");
        assert_eq!(unloaded.title, "A");
        assert_eq!(unloaded.favicon.as_deref(), Some("https://a.example/fav.ico"));
        assert!(unloaded.unloaded);
        assert!(!unloaded.has_webview);

        let only_folder = store.create_in_folder("https://only.example/".to_string(), Some(folder.id));
        if let Some(t) = store.get_mut(only_folder.id) {
            t.has_webview = true;
        }
        store.close(1);
        assert!(store.switch(only_folder.id));
        let res2 = store.unload(only_folder.id).unwrap();
        assert!(res2.closed_had_webview);
        assert_ne!(res2.active_tab_id, only_folder.id);
        assert_ne!(res2.active_tab_id, first.id);
        assert_eq!(store.active().unwrap().url, "");
        assert!(store.get(only_folder.id).unwrap().unloaded);
    }
}
