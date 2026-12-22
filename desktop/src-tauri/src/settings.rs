use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";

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

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub tab_position: TabPosition,
    pub search_engine: SearchEngine,
    #[serde(default = "default_true")]
    pub restore_session: bool,
    pub home_page: String,
    #[serde(default = "default_true")]
    pub adblock_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            tab_position: TabPosition::Top,
            search_engine: SearchEngine::DuckDuckGo,
            restore_session: true,
            home_page: String::new(),
            adblock_enabled: true,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SettingsPatch {
    pub tab_position: Option<TabPosition>,
    pub search_engine: Option<SearchEngine>,
    pub restore_session: Option<bool>,
    pub home_page: Option<String>,
    pub adblock_enabled: Option<bool>,
}

pub struct SettingsStore {
    path: Option<PathBuf>,
    settings: AppSettings,
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::memory()
    }
}

fn write_atomic(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

impl SettingsStore {
    pub fn memory() -> Self {
        Self {
            path: None,
            settings: AppSettings::default(),
        }
    }

    pub fn load(dir: PathBuf) -> Self {
        let path = dir.join(SETTINGS_FILE);
        let settings = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self {
            path: Some(path),
            settings,
        }
    }

    fn save(&self) {
        if let Some(path) = &self.path {
            if let Err(err) = write_atomic(path, &self.settings) {
                eprintln!("settings write error: {err}");
            }
        }
    }

    pub fn get(&self) -> AppSettings {
        self.settings.clone()
    }

    pub fn update(&mut self, patch: SettingsPatch) -> AppSettings {
        if let Some(tab_position) = patch.tab_position {
            self.settings.tab_position = tab_position;
        }
        if let Some(search_engine) = patch.search_engine {
            self.settings.search_engine = search_engine;
        }
        if let Some(restore_session) = patch.restore_session {
            self.settings.restore_session = restore_session;
        }
        if let Some(home_page) = patch.home_page {
            self.settings.home_page = home_page.trim().to_string();
        }
        if let Some(adblock_enabled) = patch.adblock_enabled {
            self.settings.adblock_enabled = adblock_enabled;
        }
        self.save();
        self.settings.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{AppSettings, SearchEngine, SettingsPatch, SettingsStore, TabPosition};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn persists_updates_and_recovers_from_corrupt_file() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-settings-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let corrupt = dir.join("settings.json");
        fs::write(&corrupt, "{not valid json").unwrap();
        let mut store = SettingsStore::load(dir.clone());
        assert_eq!(store.get(), AppSettings::default());

        store.update(SettingsPatch {
            tab_position: Some(TabPosition::Left),
            search_engine: Some(SearchEngine::Brave),
            restore_session: Some(false),
            home_page: Some("https://example.com/".to_string()),
            adblock_enabled: Some(false),
        });

        let reloaded = SettingsStore::load(dir.clone());
        let got = reloaded.get();
        assert_eq!(got.tab_position, TabPosition::Left);
        assert_eq!(got.search_engine, SearchEngine::Brave);
        assert!(!got.restore_session);
        assert_eq!(got.home_page, "https://example.com/");
        assert!(!got.adblock_enabled);

        let _ = fs::remove_dir_all(&dir);
    }
}
