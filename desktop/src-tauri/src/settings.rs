use std::collections::HashSet;
use std::path::PathBuf;

use crate::persist;

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";

const MAX_LAYOUT_SPACERS: usize = 8;
pub const DEFAULT_NEW_TAB_SHORTCUTS_LIMIT: u32 = 8;
pub const MIN_NEW_TAB_SHORTCUTS_LIMIT: u32 = 4;
pub const MAX_NEW_TAB_SHORTCUTS_LIMIT: u32 = 12;

pub const DEFAULT_TAB_BAR_LAYOUT: &[&str] = &["tabs", "new-tab"];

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

fn is_valid_chrome_key(key: &str) -> bool {
    matches!(
        key,
        "tabs"
            | "urlbar"
            | "new-tab"
            | "back"
            | "forward"
            | "reload"
            | "new-folder"
            | "tab-position"
            | "adblock"
            | "bookmark"
            | "downloads"
            | "history"
            | "settings"
            | "spacer"
    )
}

pub fn default_tab_bar_layout() -> Vec<String> {
    DEFAULT_TAB_BAR_LAYOUT.iter().map(|s| (*s).to_string()).collect()
}

pub fn default_tab_bar_right_layout() -> Vec<String> {
    Vec::new()
}

pub fn default_toolbar_layout() -> Vec<String> {
    DEFAULT_TOOLBAR_LAYOUT.iter().map(|s| (*s).to_string()).collect()
}

fn filter_zone(
    raw: &[String],
    allow_tabs: bool,
    allow_urlbar: bool,
    seen: &mut HashSet<String>,
    spacers: &mut usize,
) -> Vec<String> {
    let mut out = Vec::with_capacity(raw.len());
    for item in raw {
        let key = item.trim().to_ascii_lowercase();
        if !is_valid_chrome_key(&key) {
            continue;
        }
        if key == "tabs" && !allow_tabs {
            continue;
        }
        if key == "urlbar" && !allow_urlbar {
            continue;
        }
        if key == "spacer" {
            if *spacers >= MAX_LAYOUT_SPACERS {
                continue;
            }
            *spacers += 1;
            out.push(key);
            continue;
        }
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    out
}

fn insert_urlbar(toolbar: &mut Vec<String>) {
    let mut insert_at = 0usize;
    for (idx, k) in toolbar.iter().enumerate() {
        if NAV_KEYS.contains(&k.as_str()) {
            insert_at = idx + 1;
        } else {
            break;
        }
    }
    toolbar.insert(insert_at, "urlbar".to_string());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutPriority {
    TabBar,
    TabBarRight,
    Toolbar,
}

pub fn reconcile_chrome_layouts(
    raw_tab_bar: &[String],
    raw_tab_bar_right: &[String],
    raw_toolbar: &[String],
    priority: LayoutPriority,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut seen: HashSet<String> = HashSet::new();
    let mut spacers = 0usize;

    let (mut tab_bar, tab_bar_right, mut toolbar) = match priority {
        LayoutPriority::TabBar => {
            let bar = filter_zone(raw_tab_bar, true, true, &mut seen, &mut spacers);
            let right = filter_zone(raw_tab_bar_right, false, false, &mut seen, &mut spacers);
            let tb = filter_zone(raw_toolbar, false, true, &mut seen, &mut spacers);
            (bar, right, tb)
        }
        LayoutPriority::TabBarRight => {
            let right = filter_zone(raw_tab_bar_right, false, false, &mut seen, &mut spacers);
            let bar = filter_zone(raw_tab_bar, true, true, &mut seen, &mut spacers);
            let tb = filter_zone(raw_toolbar, false, true, &mut seen, &mut spacers);
            (bar, right, tb)
        }
        LayoutPriority::Toolbar => {
            let tb = filter_zone(raw_toolbar, false, true, &mut seen, &mut spacers);
            let bar = filter_zone(raw_tab_bar, true, true, &mut seen, &mut spacers);
            let right = filter_zone(raw_tab_bar_right, false, false, &mut seen, &mut spacers);
            (bar, right, tb)
        }
    };

    if tab_bar.is_empty() {
        for key in default_tab_bar_layout() {
            if !seen.contains(&key) {
                seen.insert(key.clone());
                tab_bar.push(key);
            }
        }
    }

    if !tab_bar.iter().any(|k| k == "tabs") {
        tab_bar.insert(0, "tabs".to_string());
        seen.insert("tabs".to_string());
    }

    let urlbar_in_tab_bar = tab_bar.iter().any(|k| k == "urlbar");
    let urlbar_in_toolbar = toolbar.iter().any(|k| k == "urlbar");

    if toolbar.is_empty() && !urlbar_in_tab_bar {
        for key in default_toolbar_layout() {
            if !seen.contains(&key) {
                seen.insert(key.clone());
                toolbar.push(key);
            }
        }
    } else if !urlbar_in_tab_bar && !urlbar_in_toolbar {
        insert_urlbar(&mut toolbar);
    }

    (tab_bar, tab_bar_right, toolbar)
}

fn extract_string_array(value: serde_json::Value) -> Option<Vec<String>> {
    let serde_json::Value::Array(items) = value else {
        return None;
    };
    Some(
        items
            .into_iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect(),
    )
}

fn deserialize_zone_layout<'de, D>(
    deserializer: D,
    allow_tabs: bool,
    allow_urlbar: bool,
    fallback: fn() -> Vec<String>,
    empty_fallback: bool,
) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let Some(strings) = extract_string_array(value) else {
        return Ok(fallback());
    };
    let mut seen = HashSet::new();
    let mut spacers = 0usize;
    let filtered = filter_zone(&strings, allow_tabs, allow_urlbar, &mut seen, &mut spacers);
    if empty_fallback && filtered.is_empty() {
        Ok(fallback())
    } else {
        Ok(filtered)
    }
}

fn deserialize_tab_bar_layout<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_zone_layout(deserializer, true, true, default_tab_bar_layout, true)
}

fn deserialize_tab_bar_right_layout<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_zone_layout(
        deserializer,
        false,
        false,
        default_tab_bar_right_layout,
        false,
    )
}

fn deserialize_toolbar_layout<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_zone_layout(deserializer, false, true, default_toolbar_layout, false)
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
    Crimson,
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
#[serde(rename_all = "lowercase")]
pub enum NewTabShortcutsMode {
    Custom,
    Recent,
    #[default]
    Mixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartupMode {
    #[default]
    Clean,
    Restore,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FindBarPosition {
    #[default]
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookmarksBarMode {
    #[default]
    Always,
    NewTab,
    Hidden,
}

fn deserialize_normalized_str<'de, D, T>(
    deserializer: D,
    map: impl FnOnce(Option<&str>) -> T,
) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let normalized = value.as_str().map(|s| s.trim().to_ascii_lowercase());
    Ok(map(normalized.as_deref()))
}

fn deserialize_language<'de, D>(deserializer: D) -> Result<Language, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("ru") => Language::Ru,
        Some("uk") => Language::Uk,
        _ => Language::En,
    })
}

fn deserialize_theme<'de, D>(deserializer: D) -> Result<Theme, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("light") => Theme::Light,
        Some("crimson") => Theme::Crimson,
        _ => Theme::Dark,
    })
}

fn deserialize_downloads_button_mode<'de, D>(
    deserializer: D,
) -> Result<DownloadsButtonMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("auto") => DownloadsButtonMode::Auto,
        _ => DownloadsButtonMode::Always,
    })
}

fn deserialize_history_open_mode<'de, D>(deserializer: D) -> Result<HistoryOpenMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("popup") => HistoryOpenMode::Popup,
        _ => HistoryOpenMode::Tab,
    })
}

fn deserialize_new_tab_shortcuts_mode<'de, D>(
    deserializer: D,
) -> Result<NewTabShortcutsMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("custom") => NewTabShortcutsMode::Custom,
        Some("recent") => NewTabShortcutsMode::Recent,
        _ => NewTabShortcutsMode::Mixed,
    })
}

fn default_new_tab_shortcuts_limit() -> u32 {
    DEFAULT_NEW_TAB_SHORTCUTS_LIMIT
}

pub fn clamp_new_tab_shortcuts_limit(limit: u32) -> u32 {
    limit.clamp(MIN_NEW_TAB_SHORTCUTS_LIMIT, MAX_NEW_TAB_SHORTCUTS_LIMIT)
}

fn deserialize_new_tab_shortcuts_limit<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let Some(num) = value.as_u64() else {
        return Ok(DEFAULT_NEW_TAB_SHORTCUTS_LIMIT);
    };
    let clamped = num
        .max(u64::from(MIN_NEW_TAB_SHORTCUTS_LIMIT))
        .min(u64::from(MAX_NEW_TAB_SHORTCUTS_LIMIT));
    Ok(clamped as u32)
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

fn deserialize_startup_mode<'de, D>(deserializer: D) -> Result<StartupMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("restore") => StartupMode::Restore,
        _ => StartupMode::Clean,
    })
}

fn deserialize_find_bar_position<'de, D>(deserializer: D) -> Result<FindBarPosition, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("bottom") => FindBarPosition::Bottom,
        _ => FindBarPosition::Top,
    })
}

fn deserialize_bookmarks_bar_mode<'de, D>(deserializer: D) -> Result<BookmarksBarMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_normalized_str(deserializer, |s| match s {
        Some("new_tab") => BookmarksBarMode::NewTab,
        Some("hidden") => BookmarksBarMode::Hidden,
        _ => BookmarksBarMode::Always,
    })
}

fn deserialize_smooth_scrolling<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(true))
}

fn deserialize_bool_false<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub tab_position: TabPosition,
    pub search_engine: SearchEngine,
    #[serde(default, deserialize_with = "deserialize_startup_mode")]
    pub startup_mode: StartupMode,
    #[serde(default)]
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
        default = "default_tab_bar_layout",
        deserialize_with = "deserialize_tab_bar_layout"
    )]
    pub tab_bar_layout: Vec<String>,
    #[serde(
        default = "default_tab_bar_right_layout",
        deserialize_with = "deserialize_tab_bar_right_layout"
    )]
    pub tab_bar_right_layout: Vec<String>,
    #[serde(
        default = "default_toolbar_layout",
        deserialize_with = "deserialize_toolbar_layout"
    )]
    pub toolbar_layout: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_downloads_button_mode")]
    pub downloads_button_mode: DownloadsButtonMode,
    #[serde(default, deserialize_with = "deserialize_history_open_mode")]
    pub history_open_mode: HistoryOpenMode,
    #[serde(default, deserialize_with = "deserialize_new_tab_shortcuts_mode")]
    pub new_tab_shortcuts_mode: NewTabShortcutsMode,
    #[serde(
        default = "default_new_tab_shortcuts_limit",
        deserialize_with = "deserialize_new_tab_shortcuts_limit"
    )]
    pub new_tab_shortcuts_limit: u32,
    #[serde(
        default = "default_true",
        deserialize_with = "deserialize_smooth_scrolling"
    )]
    pub smooth_scrolling: bool,
    #[serde(default, deserialize_with = "deserialize_find_bar_position")]
    pub find_bar_position: FindBarPosition,
    #[serde(default, deserialize_with = "deserialize_bookmarks_bar_mode")]
    pub bookmarks_bar_mode: BookmarksBarMode,
    #[serde(default, deserialize_with = "deserialize_bool_false")]
    pub sidebar_collapsed: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            tab_position: TabPosition::Top,
            search_engine: SearchEngine::DuckDuckGo,
            startup_mode: StartupMode::Clean,
            restore_session: false,
            home_page: String::new(),
            adblock_enabled: true,
            address_suggestions_mode: AddressSuggestionsMode::Full,
            newtab_suggestions_enabled: true,
            language: Language::En,
            theme: Theme::Dark,
            tab_bar_layout: default_tab_bar_layout(),
            tab_bar_right_layout: default_tab_bar_right_layout(),
            toolbar_layout: default_toolbar_layout(),
            downloads_button_mode: DownloadsButtonMode::Always,
            history_open_mode: HistoryOpenMode::Tab,
            new_tab_shortcuts_mode: NewTabShortcutsMode::Mixed,
            new_tab_shortcuts_limit: DEFAULT_NEW_TAB_SHORTCUTS_LIMIT,
            smooth_scrolling: true,
            find_bar_position: FindBarPosition::Top,
            bookmarks_bar_mode: BookmarksBarMode::Always,
            sidebar_collapsed: false,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SettingsPatch {
    pub tab_position: Option<TabPosition>,
    pub search_engine: Option<SearchEngine>,
    pub startup_mode: Option<StartupMode>,
    pub restore_session: Option<bool>,
    pub home_page: Option<String>,
    pub adblock_enabled: Option<bool>,
    pub address_suggestions_mode: Option<AddressSuggestionsMode>,
    pub newtab_suggestions_enabled: Option<bool>,
    pub language: Option<Language>,
    pub theme: Option<Theme>,
    #[serde(default, deserialize_with = "deserialize_opt_layout")]
    pub tab_bar_layout: Option<Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_opt_layout")]
    pub tab_bar_right_layout: Option<Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_opt_layout")]
    pub toolbar_layout: Option<Vec<String>>,
    pub downloads_button_mode: Option<DownloadsButtonMode>,
    pub history_open_mode: Option<HistoryOpenMode>,
    pub new_tab_shortcuts_mode: Option<NewTabShortcutsMode>,
    pub new_tab_shortcuts_limit: Option<u32>,
    pub smooth_scrolling: Option<bool>,
    pub find_bar_position: Option<FindBarPosition>,
    pub bookmarks_bar_mode: Option<BookmarksBarMode>,
    pub sidebar_collapsed: Option<bool>,
}

fn deserialize_opt_layout<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(value.and_then(extract_string_array))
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
        let raw_value = std::fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
        let legacy_no_tab_bar = raw_value
            .as_ref()
            .and_then(|val| val.as_object().map(|obj| !obj.contains_key("tab_bar_layout")))
            .unwrap_or(false);
        let mut settings: AppSettings = raw_value
            .and_then(|val| serde_json::from_value(val).ok())
            .unwrap_or_default();
        let priority = if legacy_no_tab_bar && settings.toolbar_layout.iter().any(|k| k == "new-tab") {
            LayoutPriority::Toolbar
        } else {
            LayoutPriority::TabBar
        };
        let (tab_bar, tab_bar_right, toolbar) = reconcile_chrome_layouts(
            &settings.tab_bar_layout,
            &settings.tab_bar_right_layout,
            &settings.toolbar_layout,
            priority,
        );
        settings.tab_bar_layout = tab_bar;
        settings.tab_bar_right_layout = tab_bar_right;
        settings.toolbar_layout = toolbar;
        Self {
            path: Some(path),
            settings,
        }
    }

    pub fn load_readonly(dir: PathBuf) -> Self {
        let mut store = Self::load(dir);
        store.path = None;
        store
    }

    fn save(&self) {
        if let Some(path) = &self.path {
            if let Err(err) = persist::write_json_atomic(path, &self.settings) {
                eprintln!("settings write error: {err}");
            }
        }
    }

    pub fn settings(&self) -> &AppSettings {
        &self.settings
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
        if let Some(mode) = patch.startup_mode {
            self.settings.startup_mode = mode;
            self.settings.restore_session = matches!(mode, StartupMode::Restore);
        } else if let Some(restore_session) = patch.restore_session {
            self.settings.restore_session = restore_session;
            self.settings.startup_mode = if restore_session {
                StartupMode::Restore
            } else {
                StartupMode::Clean
            };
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
        let tab_bar_updated = patch.tab_bar_layout.is_some();
        let tab_bar_right_updated = patch.tab_bar_right_layout.is_some();
        let toolbar_updated = patch.toolbar_layout.is_some();
        if let Some(layout) = patch.tab_bar_layout {
            self.settings.tab_bar_layout = layout;
        }
        if let Some(layout) = patch.tab_bar_right_layout {
            self.settings.tab_bar_right_layout = layout;
        }
        if let Some(layout) = patch.toolbar_layout {
            self.settings.toolbar_layout = layout;
        }
        if tab_bar_updated || tab_bar_right_updated || toolbar_updated {
            let priority = if tab_bar_right_updated && !tab_bar_updated && !toolbar_updated {
                LayoutPriority::TabBarRight
            } else if toolbar_updated && !tab_bar_updated && !tab_bar_right_updated {
                LayoutPriority::Toolbar
            } else {
                LayoutPriority::TabBar
            };
            let (tab_bar, tab_bar_right, toolbar) = reconcile_chrome_layouts(
                &self.settings.tab_bar_layout,
                &self.settings.tab_bar_right_layout,
                &self.settings.toolbar_layout,
                priority,
            );
            self.settings.tab_bar_layout = tab_bar;
            self.settings.tab_bar_right_layout = tab_bar_right;
            self.settings.toolbar_layout = toolbar;
        }
        if let Some(mode) = patch.downloads_button_mode {
            self.settings.downloads_button_mode = mode;
        }
        if let Some(mode) = patch.history_open_mode {
            self.settings.history_open_mode = mode;
        }
        if let Some(mode) = patch.new_tab_shortcuts_mode {
            self.settings.new_tab_shortcuts_mode = mode;
        }
        if let Some(limit) = patch.new_tab_shortcuts_limit {
            self.settings.new_tab_shortcuts_limit = clamp_new_tab_shortcuts_limit(limit);
        }
        if let Some(enabled) = patch.smooth_scrolling {
            self.settings.smooth_scrolling = enabled;
        }
        if let Some(pos) = patch.find_bar_position {
            self.settings.find_bar_position = pos;
        }
        if let Some(mode) = patch.bookmarks_bar_mode {
            self.settings.bookmarks_bar_mode = mode;
        }
        if let Some(collapsed) = patch.sidebar_collapsed {
            self.settings.sidebar_collapsed = collapsed;
        }
        self.save();
        self.settings.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        default_tab_bar_layout, default_tab_bar_right_layout, default_toolbar_layout,
        reconcile_chrome_layouts, AddressSuggestionsMode, AppSettings, BookmarksBarMode,
        DownloadsButtonMode, FindBarPosition, HistoryOpenMode, Language, LayoutPriority,
        NewTabShortcutsMode, SearchEngine, SettingsPatch, SettingsStore, StartupMode, TabPosition,
        Theme,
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
            startup_mode: Some(StartupMode::Restore),
            restore_session: None,
            home_page: Some("https://example.com/".to_string()),
            adblock_enabled: Some(false),
            address_suggestions_mode: Some(AddressSuggestionsMode::Compact),
            newtab_suggestions_enabled: Some(false),
            language: Some(Language::Uk),
            theme: Some(Theme::Light),
            tab_bar_layout: Some(vec![
                "back".to_string(),
                "tabs".to_string(),
                "spacer".to_string(),
            ]),
            tab_bar_right_layout: Some(vec!["new-tab".to_string(), "downloads".to_string()]),
            toolbar_layout: Some(vec![
                "urlbar".to_string(),
                "spacer".to_string(),
                "settings".to_string(),
            ]),
            downloads_button_mode: Some(DownloadsButtonMode::Auto),
            history_open_mode: Some(HistoryOpenMode::Popup),
            new_tab_shortcuts_mode: Some(NewTabShortcutsMode::Custom),
            new_tab_shortcuts_limit: Some(12),
            smooth_scrolling: Some(false),
            find_bar_position: Some(FindBarPosition::Bottom),
            bookmarks_bar_mode: Some(BookmarksBarMode::NewTab),
            sidebar_collapsed: Some(true),
        });

        let reloaded = SettingsStore::load(dir.clone());
        let got = reloaded.get();
        assert_eq!(got.tab_position, TabPosition::Left);
        assert_eq!(got.search_engine, SearchEngine::Brave);
        assert_eq!(got.startup_mode, StartupMode::Restore);
        assert!(got.restore_session);
        assert_eq!(got.home_page, "https://example.com/");
        assert!(!got.adblock_enabled);
        assert_eq!(got.address_suggestions_mode, AddressSuggestionsMode::Compact);
        assert!(!got.newtab_suggestions_enabled);
        assert_eq!(got.language, Language::Uk);
        assert_eq!(got.theme, Theme::Light);
        assert_eq!(got.tab_bar_layout, vec!["back", "tabs", "spacer"]);
        assert_eq!(got.tab_bar_right_layout, vec!["new-tab", "downloads"]);
        assert_eq!(got.toolbar_layout, vec!["urlbar", "spacer", "settings"]);
        assert_eq!(got.downloads_button_mode, DownloadsButtonMode::Auto);
        assert_eq!(got.history_open_mode, HistoryOpenMode::Popup);
        assert_eq!(got.new_tab_shortcuts_mode, NewTabShortcutsMode::Custom);
        assert_eq!(got.new_tab_shortcuts_limit, 12);
        assert!(!got.smooth_scrolling);
        assert_eq!(got.find_bar_position, FindBarPosition::Bottom);
        assert_eq!(got.bookmarks_bar_mode, BookmarksBarMode::NewTab);
        assert!(got.sidebar_collapsed);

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
        assert_eq!(loaded.startup_mode, StartupMode::Clean);
        assert!(!loaded.restore_session);
        assert_eq!(loaded.home_page, "https://example.org");
        assert!(!loaded.adblock_enabled);
        assert_eq!(loaded.address_suggestions_mode, AddressSuggestionsMode::Full);
        assert!(loaded.newtab_suggestions_enabled);
        assert_eq!(loaded.language, Language::En);
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.tab_bar_layout, default_tab_bar_layout());
        assert_eq!(loaded.tab_bar_right_layout, default_tab_bar_right_layout());
        assert_eq!(loaded.toolbar_layout, default_toolbar_layout());
        assert_eq!(loaded.downloads_button_mode, DownloadsButtonMode::Always);
        assert_eq!(loaded.history_open_mode, HistoryOpenMode::Tab);
        assert_eq!(loaded.new_tab_shortcuts_mode, NewTabShortcutsMode::Mixed);
        assert_eq!(loaded.new_tab_shortcuts_limit, 8);
        assert!(loaded.smooth_scrolling);
        assert_eq!(loaded.find_bar_position, FindBarPosition::Top);
        assert_eq!(loaded.bookmarks_bar_mode, BookmarksBarMode::Always);
        assert!(!loaded.sidebar_collapsed);

        let legacy_newtab = r#"{
            "toolbar_layout": ["back", "urlbar", "new-tab"]
        }"#;
        fs::write(dir.join("settings.json"), legacy_newtab).unwrap();
        let migrated = SettingsStore::load(dir.clone()).get();
        assert_eq!(migrated.tab_bar_layout, vec!["tabs"]);
        assert_eq!(migrated.toolbar_layout, vec!["back", "urlbar", "new-tab"]);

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
    fn reconciles_three_zones_dedupes_spacers_and_anchors() {
        let (bar, right, tb) = reconcile_chrome_layouts(&[], &[], &[], LayoutPriority::TabBar);
        assert_eq!(bar, default_tab_bar_layout());
        assert!(right.is_empty());
        assert_eq!(tb, default_toolbar_layout());

        let (bar, right, tb) = reconcile_chrome_layouts(
            &[
                " Back ".to_string(),
                "unknown".to_string(),
                "tabs".to_string(),
                "spacer".to_string(),
                "new-tab".to_string(),
                "new-tab".to_string(),
            ],
            &[
                "tabs".to_string(),
                "urlbar".to_string(),
                "new-tab".to_string(),
                "settings".to_string(),
                "spacer".to_string(),
                "bogus".to_string(),
            ],
            &[
                "tabs".to_string(),
                "back".to_string(),
                "forward".to_string(),
                "settings".to_string(),
                "spacer".to_string(),
                "downloads".to_string(),
                "downloads".to_string(),
            ],
            LayoutPriority::TabBar,
        );
        assert_eq!(bar, vec!["back", "tabs", "spacer", "new-tab"]);
        assert_eq!(right, vec!["settings", "spacer"]);
        assert_eq!(tb, vec!["forward", "urlbar", "spacer", "downloads"]);

        let (bar, right, tb) = reconcile_chrome_layouts(
            &["tabs".to_string(), "urlbar".to_string(), "new-tab".to_string()],
            &["settings".to_string()],
            &[],
            LayoutPriority::TabBar,
        );
        assert_eq!(bar, vec!["tabs", "urlbar", "new-tab"]);
        assert_eq!(right, vec!["settings"]);
        assert!(tb.is_empty());

        let (bar, right, tb) = reconcile_chrome_layouts(
            &["tabs".to_string(), "settings".to_string()],
            &["settings".to_string(), "new-tab".to_string()],
            &["urlbar".to_string(), "new-tab".to_string()],
            LayoutPriority::TabBarRight,
        );
        assert_eq!(bar, vec!["tabs"]);
        assert_eq!(right, vec!["settings", "new-tab"]);
        assert_eq!(tb, vec!["urlbar"]);

        let many_spacers: Vec<String> = (0..5).map(|_| "spacer".to_string()).collect();
        let (bar, right, tb) = reconcile_chrome_layouts(
            &many_spacers,
            &many_spacers,
            &many_spacers,
            LayoutPriority::TabBar,
        );
        let total_spacers = bar
            .iter()
            .chain(right.iter())
            .chain(tb.iter())
            .filter(|k| k.as_str() == "spacer")
            .count();
        assert_eq!(total_spacers, 8);
        assert!(bar.iter().any(|k| k == "tabs"));
        assert!(tb.iter().any(|k| k == "urlbar"));
    }

    #[test]
    fn recovers_from_corrupt_layouts_in_settings_json() {
        let dir = temp_dir("settings-layouts-corrupt");
        let wrong_type = r#"{"tab_bar_layout": 42, "tab_bar_right_layout": "bad", "toolbar_layout": "not-an-array"}"#;
        fs::write(dir.join("settings.json"), wrong_type).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.tab_bar_layout, default_tab_bar_layout());
        assert!(got.tab_bar_right_layout.is_empty());
        assert_eq!(got.toolbar_layout, default_toolbar_layout());

        let mixed = r#"{"tab_bar_layout": ["bogus", "settings"], "tab_bar_right_layout": ["tabs", "urlbar", "downloads", "settings", "bogus"], "toolbar_layout": [123, null, "reload", "bogus", "downloads", "urlbar", "tabs"]}"#;
        fs::write(dir.join("settings.json"), mixed).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.tab_bar_layout, vec!["tabs", "settings"]);
        assert_eq!(got.tab_bar_right_layout, vec!["downloads"]);
        assert_eq!(got.toolbar_layout, vec!["reload", "urlbar"]);

        let empty = r#"{"tab_bar_layout": [], "tab_bar_right_layout": [], "toolbar_layout": []}"#;
        fs::write(dir.join("settings.json"), empty).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.tab_bar_layout, default_tab_bar_layout());
        assert!(got.tab_bar_right_layout.is_empty());
        assert_eq!(got.toolbar_layout, default_toolbar_layout());

        let mut store = SettingsStore::load(dir.clone());
        let moved = store.update(SettingsPatch {
            tab_bar_layout: Some(vec!["tabs".to_string(), "urlbar".to_string()]),
            tab_bar_right_layout: Some(vec!["new-tab".to_string()]),
            toolbar_layout: Some(vec![]),
            ..Default::default()
        });
        assert_eq!(moved.tab_bar_layout, vec!["tabs", "urlbar"]);
        assert_eq!(moved.tab_bar_right_layout, vec!["new-tab"]);
        assert!(moved.toolbar_layout.is_empty());

        let reset = store.update(SettingsPatch {
            tab_bar_layout: Some(default_tab_bar_layout()),
            tab_bar_right_layout: Some(default_tab_bar_right_layout()),
            toolbar_layout: Some(default_toolbar_layout()),
            ..Default::default()
        });
        assert_eq!(reset.tab_bar_layout, default_tab_bar_layout());
        assert!(reset.tab_bar_right_layout.is_empty());
        assert_eq!(reset.toolbar_layout, default_toolbar_layout());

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
    fn validates_new_tab_shortcuts_mode_and_limit() {
        let dir = temp_dir("settings-newtab");

        let valid = r#"{"new_tab_shortcuts_mode": " Recent ", "new_tab_shortcuts_limit": 6}"#;
        fs::write(dir.join("settings.json"), valid).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_shortcuts_mode, NewTabShortcutsMode::Recent);
        assert_eq!(got.new_tab_shortcuts_limit, 6);

        let unknown = r#"{"new_tab_shortcuts_mode": "bookmarks", "new_tab_shortcuts_limit": 99}"#;
        fs::write(dir.join("settings.json"), unknown).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_shortcuts_mode, NewTabShortcutsMode::Mixed);
        assert_eq!(got.new_tab_shortcuts_limit, 12);

        let low = r#"{"new_tab_shortcuts_limit": 0}"#;
        fs::write(dir.join("settings.json"), low).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_shortcuts_limit, 4);

        let wrong_type = r#"{"new_tab_shortcuts_mode": 42, "new_tab_shortcuts_limit": "many"}"#;
        fs::write(dir.join("settings.json"), wrong_type).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.new_tab_shortcuts_mode, NewTabShortcutsMode::Mixed);
        assert_eq!(got.new_tab_shortcuts_limit, 8);

        let mut store = SettingsStore::load(dir.clone());
        let clamped_low = store.update(SettingsPatch {
            new_tab_shortcuts_limit: Some(1),
            ..Default::default()
        });
        assert_eq!(clamped_low.new_tab_shortcuts_limit, 4);
        let clamped_high = store.update(SettingsPatch {
            new_tab_shortcuts_limit: Some(25),
            ..Default::default()
        });
        assert_eq!(clamped_high.new_tab_shortcuts_limit, 12);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_startup_mode_with_safe_fallback() {
        let dir = temp_dir("settings-startup");

        fs::write(dir.join("settings.json"), r#"{"startup_mode": " Restore "}"#).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.startup_mode, StartupMode::Restore);

        fs::write(dir.join("settings.json"), r#"{"startup_mode": "clean"}"#).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.startup_mode, StartupMode::Clean);

        fs::write(dir.join("settings.json"), r#"{"startup_mode": "invalid"}"#).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.startup_mode, StartupMode::Clean);

        fs::write(dir.join("settings.json"), r#"{"startup_mode": 123}"#).unwrap();
        let got = SettingsStore::load(dir.clone()).get();
        assert_eq!(got.startup_mode, StartupMode::Clean);

        let mut store = SettingsStore::load(dir.clone());
        let restored = store.update(SettingsPatch {
            startup_mode: Some(StartupMode::Restore),
            ..Default::default()
        });
        assert_eq!(restored.startup_mode, StartupMode::Restore);
        assert!(restored.restore_session);
        assert_eq!(SettingsStore::load(dir.clone()).get().startup_mode, StartupMode::Restore);

        let cleaned = store.update(SettingsPatch {
            startup_mode: Some(StartupMode::Clean),
            ..Default::default()
        });
        assert_eq!(cleaned.startup_mode, StartupMode::Clean);
        assert!(!cleaned.restore_session);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_smooth_scrolling_default_and_persistence() {
        let dir = temp_dir("settings-smooth-scroll");

        fs::write(dir.join("settings.json"), "{}").unwrap();
        assert!(SettingsStore::load(dir.clone()).get().smooth_scrolling);

        fs::write(dir.join("settings.json"), r#"{"smooth_scrolling": "invalid"}"#).unwrap();
        assert!(SettingsStore::load(dir.clone()).get().smooth_scrolling);

        fs::write(dir.join("settings.json"), r#"{"smooth_scrolling": false}"#).unwrap();
        assert!(!SettingsStore::load(dir.clone()).get().smooth_scrolling);

        let mut store = SettingsStore::load(dir.clone());
        assert!(store.update(SettingsPatch {
            smooth_scrolling: Some(true),
            ..Default::default()
        }).smooth_scrolling);
        assert!(SettingsStore::load(dir.clone()).get().smooth_scrolling);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_find_bar_position_default_and_persistence() {
        let dir = temp_dir("settings-find-pos");

        fs::write(dir.join("settings.json"), "{}").unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().find_bar_position, FindBarPosition::Top);

        fs::write(dir.join("settings.json"), r#"{"find_bar_position": "sideways"}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().find_bar_position, FindBarPosition::Top);

        fs::write(dir.join("settings.json"), r#"{"find_bar_position": "BOTTOM"}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().find_bar_position, FindBarPosition::Bottom);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_bookmarks_bar_mode_default_and_persistence() {
        let dir = temp_dir("settings-bookmarks-bar");

        fs::write(dir.join("settings.json"), "{}").unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::Always);

        fs::write(dir.join("settings.json"), r#"{"bookmarks_bar_mode": " NEW_TAB "}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::NewTab);

        fs::write(dir.join("settings.json"), r#"{"bookmarks_bar_mode": "hidden"}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::Hidden);

        fs::write(dir.join("settings.json"), r#"{"bookmarks_bar_mode": "invalid"}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::Always);

        fs::write(dir.join("settings.json"), r#"{"bookmarks_bar_mode": 42}"#).unwrap();
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::Always);

        let mut store = SettingsStore::load(dir.clone());
        assert_eq!(
            store.update(SettingsPatch {
                bookmarks_bar_mode: Some(BookmarksBarMode::Hidden),
                ..Default::default()
            }).bookmarks_bar_mode,
            BookmarksBarMode::Hidden
        );
        assert_eq!(SettingsStore::load(dir.clone()).get().bookmarks_bar_mode, BookmarksBarMode::Hidden);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_sidebar_collapsed_default_and_persistence() {
        let dir = temp_dir("settings-sidebar-collapsed");

        fs::write(dir.join("settings.json"), "{}").unwrap();
        assert!(!SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        fs::write(dir.join("settings.json"), r#"{"sidebar_collapsed": "yes"}"#).unwrap();
        assert!(!SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        fs::write(dir.join("settings.json"), r#"{"sidebar_collapsed": 1}"#).unwrap();
        assert!(!SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        fs::write(dir.join("settings.json"), r#"{"sidebar_collapsed": true}"#).unwrap();
        assert!(SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        let mut ro = SettingsStore::load_readonly(dir.clone());
        assert!(!ro.update(SettingsPatch {
            sidebar_collapsed: Some(false),
            ..Default::default()
        }).sidebar_collapsed);
        assert!(SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        let mut store = SettingsStore::load(dir.clone());
        assert!(!store.update(SettingsPatch {
            sidebar_collapsed: Some(false),
            ..Default::default()
        }).sidebar_collapsed);
        assert!(!SettingsStore::load(dir.clone()).get().sidebar_collapsed);

        let _ = fs::remove_dir_all(&dir);
    }
}
