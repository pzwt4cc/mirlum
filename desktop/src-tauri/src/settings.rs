use std::path::PathBuf;

use crate::persist;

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AddressSuggestionsMode {
    #[default]
    Full,
    Compact,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ru,
    Uk,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

fn deserialize_language<'de, D>(deserializer: D) -> Result<Language, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(match raw.as_deref().map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("ru") => Language::Ru,
        Some("uk") => Language::Uk,
        _ => Language::En,
    })
}

fn deserialize_theme<'de, D>(deserializer: D) -> Result<Theme, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(match raw.as_deref().map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("light") => Theme::Light,
        _ => Theme::Dark,
    })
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
    pub address_suggestions_mode: AddressSuggestionsMode,
    #[serde(default = "default_true")]
    pub newtab_suggestions_enabled: bool,
    #[serde(default, deserialize_with = "deserialize_language")]
    pub language: Language,
    #[serde(default, deserialize_with = "deserialize_theme")]
    pub theme: Theme,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            tab_position: TabPosition::Top,
            search_engine: SearchEngine::DuckDuckGo,
            restore_session: true,
            home_page: String::new(),
            adblock_enabled: true,
            address_suggestions_mode: AddressSuggestionsMode::Full,
            newtab_suggestions_enabled: true,
            language: Language::En,
            theme: Theme::Dark,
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
    pub address_suggestions_mode: Option<AddressSuggestionsMode>,
    pub newtab_suggestions_enabled: Option<bool>,
    pub language: Option<Language>,
    pub theme: Option<Theme>,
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

impl SettingsStore {
    pub fn memory() -> Self {
        Self {
            path: None,
            settings: AppSettings::default(),
        }
    }

    pub fn load(dir: PathBuf) -> Self {
        let path = dir.join(SETTINGS_FILE);
        let settings = persist::read_json_or_default(&path);
        Self {
            path: Some(path),
            settings,
        }
    }

    fn save(&self) {
        if let Some(path) = &self.path {
            if let Err(err) = persist::write_json_atomic(path, &self.settings) {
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
        if let Some(mode) = patch.address_suggestions_mode {
            self.settings.address_suggestions_mode = mode;
        }
        if let Some(enabled) = patch.newtab_suggestions_enabled {
            self.settings.newtab_suggestions_enabled = enabled;
        }
        if let Some(language) = patch.language {
            self.settings.language = language;
        }
        if let Some(theme) = patch.theme {
            self.settings.theme = theme;
        }
        self.save();
        self.settings.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AddressSuggestionsMode, AppSettings, Language, SearchEngine, SettingsPatch, SettingsStore,
        TabPosition, Theme,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-{label}-{stamp}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }


    #[test]
    fn persists_updates_and_recovers_from_corrupt_file() {
        let dir = temp_dir("settings-test");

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
            address_suggestions_mode: Some(AddressSuggestionsMode::Compact),
            newtab_suggestions_enabled: Some(false),
            language: Some(Language::Uk),
            theme: Some(Theme::Light),
        });

        let reloaded = SettingsStore::load(dir.clone());
        let got = reloaded.get();
        assert_eq!(got.tab_position, TabPosition::Left);
        assert_eq!(got.search_engine, SearchEngine::Brave);
        assert!(!got.restore_session);
        assert_eq!(got.home_page, "https://example.com/");
        assert!(!got.adblock_enabled);
        assert_eq!(got.address_suggestions_mode, AddressSuggestionsMode::Compact);
        assert!(!got.newtab_suggestions_enabled);
        assert_eq!(got.language, Language::Uk);
        assert_eq!(got.theme, Theme::Light);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn defaults_new_fields_when_loading_legacy_json() {
        let dir = temp_dir("settings-legacy");
        let legacy = r#"{
            "tab_position": "left",
            "search_engine": "google",
            "restore_session": false,
            "home_page": "https://example.org",
            "adblock_enabled": false
        }"#;
        fs::write(dir.join("settings.json"), legacy).unwrap();

        let loaded = SettingsStore::load(dir.clone()).get();
        assert_eq!(loaded.tab_position, TabPosition::Left);
        assert_eq!(loaded.search_engine, SearchEngine::Google);
        assert!(!loaded.restore_session);
        assert_eq!(loaded.home_page, "https://example.org");
        assert!(!loaded.adblock_enabled);
        assert_eq!(loaded.address_suggestions_mode, AddressSuggestionsMode::Full);
        assert!(loaded.newtab_suggestions_enabled);
        assert_eq!(loaded.language, Language::En);
        assert_eq!(loaded.theme, Theme::Dark);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn falls_back_on_unknown_language_and_theme_values() {
        let dir = temp_dir("settings-fallback");
        let raw = r#"{
            "tab_position": "left",
            "search_engine": "brave",
            "language": "de",
            "theme": "sepia"
        }"#;
        fs::write(dir.join("settings.json"), raw).unwrap();

        let loaded = SettingsStore::load(dir.clone()).get();
        assert_eq!(loaded.tab_position, TabPosition::Left);
        assert_eq!(loaded.search_engine, SearchEngine::Brave);
        assert_eq!(loaded.language, Language::En);
        assert_eq!(loaded.theme, Theme::Dark);

        let _ = fs::remove_dir_all(&dir);
    }
}
