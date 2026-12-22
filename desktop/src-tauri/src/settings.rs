use std::path::PathBuf;

use crate::persist;

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";

const MAX_TOOLBAR_SPACERS: usize = 8;

pub const DEFAULT_TOOLBAR_LAYOUT: &[&str] = &[
    "back",
    "forward",
    "reload",
    "urlbar",
    "new-folder",
    "tab-position",
    "adblock",
    "bookmark",
    "downloads",
    "history",
    "settings",
];

const NAV_KEYS: &[&str] = &["back", "forward", "reload"];

fn is_valid_toolbar_key(key: &str) -> bool {
    matches!(
        key,
        "back"
            | "forward"
            | "reload"
            | "urlbar"
            | "new-folder"
            | "tab-position"
            | "adblock"
            | "bookmark"
            | "downloads"
            | "history"
            | "settings"
            | "new-tab"
            | "spacer"
    )
}

pub fn default_toolbar_layout() -> Vec<String> {
    DEFAULT_TOOLBAR_LAYOUT.iter().map(|s| (*s).to_string()).collect()
}

pub fn sanitize_toolbar_layout(raw: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(raw.len() + 1);
    let mut spacers = 0usize;
    let mut has_urlbar = false;

    for item in raw {
        let key = item.trim().to_ascii_lowercase();
        if !is_valid_toolbar_key(&key) {
            continue;
        }
        if key == "spacer" {
            if spacers >= MAX_TOOLBAR_SPACERS {
                continue;
            }
            spacers += 1;
            out.push(key);
            continue;
        }
        if out.iter().any(|existing: &String| existing == &key) {
            continue;
        }
        if key == "urlbar" {
            has_urlbar = true;
        }
        out.push(key);
    }

    if out.is_empty() {
        return default_toolbar_layout();
    }

    if !has_urlbar {
        let mut insert_at = 0usize;
        for (idx, k) in out.iter().enumerate() {
            if NAV_KEYS.contains(&k.as_str()) {
                insert_at = idx + 1;
            } else {
                break;
            }
        }
        out.insert(insert_at, "urlbar".to_string());
    }

    out
}

fn deserialize_toolbar_layout<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let serde_json::Value::Array(items) = value else {
        return Ok(default_toolbar_layout());
    };
    let strings: Vec<String> = items
        .into_iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string()))
        .collect();
    Ok(sanitize_toolbar_layout(&strings))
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadsButtonMode {
    #[default]
    Always,
    Auto,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HistoryOpenMode {
    #[default]
    Tab,
    Popup,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NewTabPosition {
    #[default]
    #[serde(rename = "tabs-end")]
    TabsEnd,
    #[serde(rename = "right")]
    Right,
    #[serde(rename = "toolbar")]
    Toolbar,
}

fn deserialize_new_tab_position<'de, D>(deserializer: D) -> Result<NewTabPosition, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value
        .as_str()
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("right") => NewTabPosition::Right,
        Some("toolbar") => NewTabPosition::Toolbar,
        _ => NewTabPosition::TabsEnd,
    })
}

pub fn reconcile_new_tab_placement(
    position: NewTabPosition,
    layout: &mut Vec<String>,
) -> NewTabPosition {
    let has_in_layout = layout.iter().any(|k| k == "new-tab");
    if has_in_layout {
        NewTabPosition::Toolbar
    } else if position == NewTabPosition::Toolbar {
        NewTabPosition::TabsEnd
    } else {
        position
    }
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

fn deserialize_downloads_button_mode<'de, D>(
    deserializer: D,
) -> Result<DownloadsButtonMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value
        .as_str()
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("auto") => DownloadsButtonMode::Auto,
        _ => DownloadsButtonMode::Always,
    })
}

fn deserialize_history_open_mode<'de, D>(deserializer: D) -> Result<HistoryOpenMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value
        .as_str()
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("popup") => HistoryOpenMode::Popup,
        _ => HistoryOpenMode::Tab,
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
    #[serde(
        default = "default_toolbar_layout",
        deserialize_with = "deserialize_toolbar_layout"
    )]
    pub toolbar_layout: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_downloads_button_mode")]
    pub downloads_button_mode: DownloadsButtonMode,
    #[serde(default, deserialize_with = "deserialize_history_open_mode")]
    pub history_open_mode: HistoryOpenMode,
    #[serde(default, deserialize_with = "deserialize_new_tab_position")]
    pub new_tab_position: NewTabPosition,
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
            toolbar_layout: default_toolbar_layout(),
            downloads_button_mode: DownloadsButtonMode::Always,
            history_open_mode: HistoryOpenMode::Tab,
            new_tab_position: NewTabPosition::TabsEnd,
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
    pub toolbar_layout: Option<Vec<String>>,
    pub downloads_button_mode: Option<DownloadsButtonMode>,
    pub history_open_mode: Option<HistoryOpenMode>,
    pub new_tab_position: Option<NewTabPosition>,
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
        let mut settings: AppSettings = persist::read_json_or_default(&path);
        settings.new_tab_position =
            reconcile_new_tab_placement(settings.new_tab_position, &mut settings.toolbar_layout);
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
        let layout_updated = patch.toolbar_layout.is_some();
        if let Some(layout) = patch.toolbar_layout {
            self.settings.toolbar_layout = sanitize_toolbar_layout(&layout);
        }
        if let Some(mode) = patch.downloads_button_mode {
            self.settings.downloads_button_mode = mode;
        }
        if let Some(mode) = patch.history_open_mode {
            self.settings.history_open_mode = mode;
        }
        if let Some(pos) = patch.new_tab_position {
            if pos != NewTabPosition::Toolbar {
                self.settings.toolbar_layout.retain(|k| k != "new-tab");
            }
            self.settings.new_tab_position = pos;
        }
        if layout_updated || patch.new_tab_position.is_some() {
            self.settings.new_tab_position = reconcile_new_tab_placement(
                self.settings.new_tab_position,
                &mut self.settings.toolbar_layout,
            );
        }
        self.save();
        self.settings.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        default_toolbar_layout, sanitize_toolbar_layout, AddressSuggestionsMode, AppSettings,
        DownloadsButtonMode, HistoryOpenMode, Language, NewTabPosition, SearchEngine, SettingsPatch,
        SettingsStore, TabPosition, Theme,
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
            toolbar_layout: Some(vec![
                "back".to_string(),
                "spacer".to_string(),
                "urlbar".to_string(),
                "spacer".to_string(),
                "settings".to_string(),
            ]),
            downloads_button_mode: Some(DownloadsButtonMode::Auto),
            history_open_mode: Some(HistoryOpenMode::Popup),
            new_tab_position: Some(NewTabPosition::Right),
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
        assert_eq!(
            got.toolbar_layout,
            vec!["back", "spacer", "urlbar", "spacer", "settings"]
        );
        assert_eq!(got.downloads_button_mode, DownloadsButtonMode::Auto);
        assert_eq!(got.history_open_mode, HistoryOpenMode::Popup);
        assert_eq!(got.new_tab_position, NewTabPosition::Right);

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
        assert_eq!(loaded.toolbar_layout, default_toolbar_layout());
        assert_eq!(loaded.downloads_button_mode, DownloadsButtonMode::Always);
        assert_eq!(loaded.history_open_mode, HistoryOpenMode::Tab);
        assert_eq!(loaded.new_tab_position, NewTabPosition::TabsEnd);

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

    #[test]
    fn sanitizes_toolbar_layout_keys_duplicates_and_urlbar() {
        assert_eq!(
            sanitize_toolbar_layout(&[]),
            default_toolbar_layout()
        );
        assert_eq!(
            sanitize_toolbar_layout(&["bogus".to_string(), "nope".to_string()]),
            default_toolbar_layout()
        );
        assert_eq!(
            sanitize_toolbar_layout(&[
                " Back ".to_string(),
                "BACK".to_string(),
                "unknown".to_string(),
                "forward".to_string(),
                "spacer".to_string(),
                "spacer".to_string(),
                "downloads".to_string(),
                "downloads".to_string(),
            ]),
            vec!["back", "forward", "urlbar", "spacer", "spacer", "downloads"]
        );
        let too_many_spacers: Vec<String> = (0..12).map(|_| "spacer".to_string()).collect();
        let got = sanitize_toolbar_layout(&too_many_spacers);
        assert_eq!(got.iter().filter(|k| k.as_str() == "spacer").count(), 8);
        assert_eq!(got.iter().filter(|k| k.as_str() == "urlbar").count(), 1);
    }

    #[test]
    fn recovers_from_corrupt_toolbar_layout_in_settings_json() {
        let dir = temp_dir("settings-toolbar-corrupt");
        let wrong_type = r#"{"toolbar_layout": "not-an-array"}"#;
        fs::write(dir.join("settings.json"), wrong_type).unwrap();
        assert_eq!(
            SettingsStore::load(dir.clone()).get().toolbar_layout,
            default_toolbar_layout()
        );

        let mixed = r#"{"toolbar_layout": [123, null, "reload", "bogus", "settings", "urlbar", "settings"]}"#;
        fs::write(dir.join("settings.json"), mixed).unwrap();
        assert_eq!(
            SettingsStore::load(dir.clone()).get().toolbar_layout,
            vec!["reload", "settings", "urlbar"]
        );

        let empty = r#"{"toolbar_layout": []}"#;
        fs::write(dir.join("settings.json"), empty).unwrap();
        assert_eq!(
            SettingsStore::load(dir.clone()).get().toolbar_layout,
            default_toolbar_layout()
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_downloads_button_and_history_open_modes() {
        let dir = temp_dir("settings-button-modes");

        let valid = r#"{"downloads_button_mode": " AUTO ", "history_open_mode": "Popup"}"#;
        fs::write(dir.join("settings.json"), valid).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.downloads_button_mode, DownloadsButtonMode::Auto);
        assert_eq!(got.history_open_mode, HistoryOpenMode::Popup);

        let unknown = r#"{"downloads_button_mode": "sometimes", "history_open_mode": "drawer"}"#;
        fs::write(dir.join("settings.json"), unknown).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.downloads_button_mode, DownloadsButtonMode::Always);
        assert_eq!(got.history_open_mode, HistoryOpenMode::Tab);

        let wrong_type = r#"{"downloads_button_mode": 42, "history_open_mode": true}"#;
        fs::write(dir.join("settings.json"), wrong_type).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.downloads_button_mode, DownloadsButtonMode::Always);
        assert_eq!(got.history_open_mode, HistoryOpenMode::Tab);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_and_reconciles_new_tab_position() {
        let dir = temp_dir("settings-newtab-pos");

        let unknown = r#"{"new_tab_position": "middle"}"#;
        fs::write(dir.join("settings.json"), unknown).unwrap();
        assert_eq!(
            SettingsStore::load(dir.clone()).get().new_tab_position,
            NewTabPosition::TabsEnd
        );

        let orphan_toolbar = r#"{"new_tab_position": "toolbar", "toolbar_layout": ["back", "urlbar"]}"#;
        fs::write(dir.join("settings.json"), orphan_toolbar).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_position, NewTabPosition::TabsEnd);
        assert!(!got.toolbar_layout.iter().any(|k| k == "new-tab"));

        let in_layout = r#"{"new_tab_position": "right", "toolbar_layout": ["back", "urlbar", "new-tab", "new-tab"]}"#;
        fs::write(dir.join("settings.json"), in_layout).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_position, NewTabPosition::Toolbar);
        assert_eq!(got.toolbar_layout.iter().filter(|k| k.as_str() == "new-tab").count(), 1);

        let mut store = SettingsStore::load(dir.clone());
        let moved_right = store.update(SettingsPatch {
            new_tab_position: Some(NewTabPosition::Right),
            ..Default::default()
        });
        assert_eq!(moved_right.new_tab_position, NewTabPosition::Right);
        assert!(!moved_right.toolbar_layout.iter().any(|k| k == "new-tab"));

        let reset = store.update(SettingsPatch {
            toolbar_layout: Some(default_toolbar_layout()),
            new_tab_position: Some(NewTabPosition::TabsEnd),
            ..Default::default()
        });
        assert_eq!(reset.new_tab_position, NewTabPosition::TabsEnd);
        assert_eq!(reset.toolbar_layout, default_toolbar_layout());

        let _ = fs::remove_dir_all(&dir);
    }
}
