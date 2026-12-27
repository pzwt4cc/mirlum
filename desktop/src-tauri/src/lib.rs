pub mod adblock;
pub mod content_blocker;
pub mod context_menu;
pub mod downloads;
pub mod commands;
pub mod filter_lists;
pub mod import_export;
pub mod layout;
pub mod persist;
pub mod settings;
pub mod native_popup;
pub mod storage;
pub mod suggestions_popup;
pub mod tabs;
pub mod zoom;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::webview::{Color, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
#[cfg(target_os = "linux")]
use commands::{go_back, go_forward, open_incognito_window, reload, tab_close_sync, tab_cycle_sync, tab_create_sync, tab_reopen_closed_sync, tab_select_index_sync, toggle_devtools, zoom_adjust};
#[cfg(target_os = "linux")]
use layout::cache_native_webview;
#[cfg(not(target_os = "linux"))]
use layout::{normalize_scale, sync_layout_for_size};
use layout::{apply_window_bg, attach_gtk_size_allocate, logical_layout, sync_layout};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Url, Webview, WebviewUrl, Window,
    WindowEvent,
};

pub(crate) const WINDOW_LABEL: &str = "main";
pub(crate) const UI_LABEL: &str = "ui";
pub(crate) const ZOOM_MIN: f64 = 0.25;
pub(crate) const ZOOM_MAX: f64 = 5.0;
pub(crate) const ZOOM_STEPS: &[f64] = &[
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];
pub(crate) fn clamp_zoom(factor: f64) -> f64 {
    if !factor.is_finite() {
        return 1.0;
    }
    factor.clamp(ZOOM_MIN, ZOOM_MAX)
}

pub(crate) fn step_zoom(current: f64, direction: i8) -> f64 {
    let cur = clamp_zoom(current);
    if direction == 0 {
        return 1.0;
    }
    if direction > 0 {
        ZOOM_STEPS
            .iter()
            .copied()
            .find(|&s| s > cur + 1e-4)
            .unwrap_or_else(|| cur.max(*ZOOM_STEPS.last().unwrap_or(&3.0)))
    } else {
        ZOOM_STEPS
            .iter()
            .rev()
            .copied()
            .find(|&s| s < cur - 1e-4)
            .unwrap_or_else(|| cur.min(*ZOOM_STEPS.first().unwrap_or(&0.5)))
    }
}
const BG_COLOR: Color = Color(0x0F, 0x0F, 0x0F, 0xFF);
const LIGHT_BG_COLOR: Color = Color(0xEE, 0xEE, 0xEC, 0xFF);
const CRIMSON_BG_COLOR: Color = Color(0x14, 0x11, 0x10, 0xFF);

fn theme_bg_color(theme: settings::Theme) -> Color {
    match theme {
        settings::Theme::Dark => BG_COLOR,
        settings::Theme::Light => LIGHT_BG_COLOR,
        settings::Theme::Crimson => CRIMSON_BG_COLOR,
    }
}

#[cfg(target_os = "windows")]
fn webview2_data_dir(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_local_data_dir().ok()?.join("webview2");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}
const INITIAL_NAV_TIMEOUT: Duration = Duration::from_secs(8);
pub(crate) const MANIFEST_FILE: &str = "manifest.tsv";

#[derive(Default)]
pub(crate) struct InitialNavGate {
    pending: Option<(u64, Url)>,
    released: bool,
}

impl InitialNavGate {
    pub(crate) fn queue_or_update(&mut self, tab_id: u64, url: Url) -> bool {
        if self.released {
            return false;
        }
        self.pending = Some((tab_id, url));
        true
    }

    pub(crate) fn release(&mut self) -> Option<(u64, Url)> {
        if self.released {
            return None;
        }
        self.released = true;
        self.pending.take()
    }

    pub(crate) fn clear_if_tab(&mut self, tab_id: u64) {
        if let Some((pending_id, _)) = &self.pending {
            if *pending_id == tab_id {
                self.pending = None;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct FilterInner {
    pub(crate) specs: Vec<content_blocker::FilterSpec>,
    pub(crate) pending_manifest: HashMap<String, filter_lists::ManifestEntry>,
    pub(crate) cache_scanned: bool,
    pub(crate) gate: InitialNavGate,
}

#[derive(Default)]
pub(crate) struct FilterState(pub(crate) Mutex<FilterInner>);

#[derive(Default)]
pub(crate) struct TabsState(pub(crate) Mutex<tabs::TabStore>);

#[derive(Default)]
pub(crate) struct SettingsState(pub(crate) Mutex<settings::SettingsStore>);

#[derive(Default)]
pub(crate) struct LibraryState(pub(crate) Mutex<storage::LibraryStore>);

#[derive(Default)]
pub(crate) struct ZoomState(pub(crate) Mutex<zoom::ZoomStore>);

#[derive(Default)]
pub(crate) struct UiOverlay(pub(crate) Mutex<(f64, f64)>);

#[derive(Default)]
pub(crate) struct ToolbarCustomizing(pub(crate) AtomicBool);

#[derive(Default)]
pub(crate) struct FilterSyncBusy(pub(crate) AtomicBool);

#[derive(Default)]
pub(crate) struct IncognitoMode(pub(crate) bool);

pub(crate) fn is_incognito(app: &AppHandle) -> bool {
    app.state::<IncognitoMode>().0
}

fn has_incognito_flag<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| {
        let s = arg.as_ref();
        s == "--incognito" || s == "--private"
    })
}

const SESSION_FILE: &str = "session.json";
const FOLDERS_FILE: &str = "folders.json";
const SESSION_DEBOUNCE: Duration = Duration::from_millis(600);

#[derive(Default)]
struct SessionInner {
    path: Option<PathBuf>,
    generation: u64,
    dirty: bool,
}

#[derive(Default)]
struct SessionState(Mutex<SessionInner>);

#[derive(Default)]
pub(crate) struct DownloadsState(pub(crate) Mutex<downloads::DownloadStore>);

#[derive(Clone, Serialize)]
struct FilterStatus {
    busy: bool,
    message: String,
}

#[derive(Clone, Serialize)]
struct NavState {
    url: String,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
    zoom: f64,
}

pub(crate) fn normalize_internal_url(raw: &str) -> Option<&'static str> {
    match raw.trim().trim_end_matches('/').to_ascii_lowercase().as_str() {
        "mirlum://history" => Some("mirlum://history"),
        "mirlum://bookmarks" => Some("mirlum://bookmarks"),
        "mirlum://settings" => Some("mirlum://settings"),
        "mirlum://downloads" => Some("mirlum://downloads"),
        _ => None,
    }
}

pub(crate) fn is_internal_url(url: &str) -> bool {
    normalize_internal_url(url).is_some()
}

pub(crate) fn internal_tab_title(url: &str) -> &'static str {
    match url {
        "mirlum://history" => "History",
        "mirlum://bookmarks" => "Bookmarks",
        "mirlum://settings" => "Settings",
        "mirlum://downloads" => "Downloads",
        _ => "Mirlum",
    }
}

fn is_restorable_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://") || is_internal_url(url)
}

fn flush_session_path(app: &AppHandle, path: &Path) {
    if let Ok(store) = app.state::<TabsState>().0.lock() {
        if let Err(err) = store.save_session(path) {
            eprintln!("session write error: {err}");
        }
    }
}

fn persist_session(app: &AppHandle, force: bool) {
    if is_incognito(app) {
        return;
    }
    if force {
        let path = {
            let state = app.state::<SessionState>();
            let Ok(mut guard) = state.0.lock() else {
                return;
            };
            guard.generation = guard.generation.wrapping_add(1);
            guard.dirty = false;
            guard.path.clone()
        };
        if let Some(path) = path {
            flush_session_path(app, &path);
        }
        return;
    }

    let scheduled_gen = {
        let state = app.state::<SessionState>();
        let Ok(mut guard) = state.0.lock() else {
            return;
        };
        if guard.path.is_none() {
            return;
        }
        guard.generation = guard.generation.wrapping_add(1);
        guard.dirty = true;
        guard.generation
    };

    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SESSION_DEBOUNCE);
        let path = {
            let state = app_handle.state::<SessionState>();
            let Ok(mut guard) = state.0.lock() else {
                return;
            };
            if !guard.dirty || guard.generation != scheduled_gen {
                return;
            }
            guard.dirty = false;
            guard.path.clone()
        };
        if let Some(path) = path {
            flush_session_path(&app_handle, &path);
        }
    });
}

pub(crate) fn is_blank_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.is_empty() || trimmed.eq_ignore_ascii_case("about:blank")
}

pub(crate) fn saved_zoom(app: &AppHandle, url: &str) -> f64 {
    app.state::<ZoomState>()
        .0
        .lock()
        .map(|store| store.get(url))
        .unwrap_or(1.0)
}

pub(crate) fn persist_zoom(app: &AppHandle, url: &str, factor: f64) {
    let gen = app
        .state::<ZoomState>()
        .0
        .lock()
        .ok()
        .and_then(|mut store| store.set(url, factor));
    if is_incognito(app) {
        return;
    }
    let Some(gen) = gen else {
        return;
    };
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(zoom::ZOOM_SAVE_DEBOUNCE);
        if let Ok(mut store) = app_handle.state::<ZoomState>().0.lock() {
            store.flush_if_gen(gen);
        }
    });
}

fn apply_saved_zooms(app: &AppHandle) {
    let urls: Vec<(u64, String)> = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.tab_urls())
        .unwrap_or_default();
    let updates: Vec<(u64, f64)> = app
        .state::<ZoomState>()
        .0
        .lock()
        .ok()
        .map(|store| urls.into_iter().map(|(id, url)| (id, store.get(&url))).collect())
        .unwrap_or_default();
    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        for (id, zoom) in updates {
            if let Some(tab) = store.get_mut(id) {
                tab.zoom = zoom;
            }
        }
    }
}

pub(crate) fn active_tab_is_internal(app: &AppHandle) -> bool {
    app.state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| {
            store
                .active()
                .map(|tab| is_internal_url(&tab.url) || is_blank_url(&tab.url))
        })
        .unwrap_or(false)
}

pub(crate) fn resolve_target_url(raw: &str, engine: settings::SearchEngine) -> Option<Url> {
    let input = raw.trim();
    if input.is_empty() {
        return None;
    }

    let lower = input.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Url::parse(input).ok();
    }

    let looks_like_domain = !input.chars().any(char::is_whitespace)
        && input.contains('.')
        && !input.starts_with('.')
        && !input.ends_with('.');

    if looks_like_domain {
        Url::parse(&format!("https://{input}")).ok()
    } else {
        Url::parse_with_params(engine.search_url(), &[("q", input)]).ok()
    }
}



pub(crate) fn read_settings<R>(
    app: &AppHandle,
    f: impl FnOnce(&settings::AppSettings) -> R,
) -> Option<R> {
    app.state::<SettingsState>()
        .0
        .lock()
        .ok()
        .map(|store| f(store.settings()))
}

pub(crate) fn tab_position(app: &AppHandle) -> settings::TabPosition {
    read_settings(app, |s| s.tab_position).unwrap_or_default()
}

pub(crate) fn search_engine(app: &AppHandle) -> settings::SearchEngine {
    read_settings(app, |s| s.search_engine).unwrap_or_default()
}

pub(crate) fn adblock_enabled(app: &AppHandle) -> bool {
    read_settings(app, |s| s.adblock_enabled).unwrap_or(true)
}

pub(crate) fn filter_dirs(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let cache_root = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    Ok((
        cache_root.join("filter-lists"),
        cache_root.join("content-filters"),
    ))
}

pub(crate) fn emit_filter_status(app: &AppHandle, busy: bool, message: impl Into<String>) {
    let _ = app.emit_to(
        UI_LABEL,
        "filters-status",
        FilterStatus {
            busy,
            message: message.into(),
        },
    );
}

pub(crate) fn overlay_heights(app: &AppHandle) -> (f64, f64) {
    app.state::<UiOverlay>()
        .0
        .lock()
        .map(|guard| *guard)
        .unwrap_or((0.0, 0.0))
}

pub(crate) fn active_tab_is_blank(app: &AppHandle) -> bool {
    app.state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| store.active().map(|tab| is_blank_url(&tab.url)))
        .unwrap_or(false)
}





pub(crate) fn emit_downloads_snapshot(app: &AppHandle) {
    let snapshot = app
        .state::<DownloadsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.snapshot());
    if let Some(snapshot) = snapshot {
        let _ = app.emit_to(UI_LABEL, "downloads-state", snapshot);
    }
}

pub(crate) fn downloads_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Ok(dir) = app.path().download_dir() {
        return Ok(dir);
    }
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("downloads"))
}

#[cfg(target_os = "linux")]
thread_local! {
    static HOOKED_CONTEXTS: std::cell::RefCell<std::collections::HashSet<usize>> = Default::default();
    pub(crate) static ACTIVE_DOWNLOADS: std::cell::RefCell<HashMap<u64, webkit2gtk::Download>> = Default::default();
}

#[cfg(target_os = "linux")]
fn hook_context_downloads(app: AppHandle, context: &webkit2gtk::WebContext) {
    use glib::object::ObjectType;
    use webkit2gtk::{DownloadExt, URIResponseExt, WebContextExt};

    let key = context.as_ptr() as usize;
    let inserted = HOOKED_CONTEXTS.with(|set| set.borrow_mut().insert(key));
    if !inserted {
        return;
    }
    if !is_incognito(&app) && context.favicon_database_directory().is_none() {
        if let Ok(cache) = app.path().app_cache_dir() {
            let fav_dir = cache.join("favicons");
            let _ = std::fs::create_dir_all(&fav_dir);
            context.set_favicon_database_directory(fav_dir.to_str());
        }
    }
    context.connect_download_started(move |_ctx, download| {
        let dl_app = app.clone();
        let dl_id = std::rc::Rc::new(std::cell::Cell::new(0u64));
        let id_for_decide = dl_id.clone();
        let app_for_decide = dl_app.clone();
        download.connect_decide_destination(move |dl, suggested| {
            let Ok(dir) = downloads_dir(&app_for_decide) else {
                return false;
            };
            let _ = std::fs::create_dir_all(&dir);
            let dest = downloads::unique_destination(&dir, suggested);
            let Some(file_url) = Url::from_file_path(&dest).ok() else {
                return false;
            };
            let filename = dest
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("download")
                .to_string();
            dl.set_destination(file_url.as_str());
            let path_str = dest.to_string_lossy().to_string();
            let id = app_for_decide
                .state::<DownloadsState>()
                .0
                .lock()
                .map(|mut store| store.start(filename, path_str))
                .unwrap_or(0);
            id_for_decide.set(id);
            if id != 0 {
                ACTIVE_DOWNLOADS.with(|map| {
                    map.borrow_mut().insert(id, dl.clone());
                });
                emit_downloads_snapshot(&app_for_decide);
            }
            true
        });
        let id_for_progress = dl_id.clone();
        let app_for_progress = dl_app.clone();
        download.connect_received_data(move |dl, _len| {
            let id = id_for_progress.get();
            if id == 0 {
                return;
            }
            let total = dl.response().map(|r| r.content_length()).unwrap_or(0);
            let progress = dl.estimated_progress();
            let received = if total > 0 {
                (total as f64 * progress) as u64
            } else {
                0
            };
            if let Ok(mut store) = app_for_progress.state::<DownloadsState>().0.lock() {
                store.update_progress(id, received, total, progress);
            }
            emit_downloads_snapshot(&app_for_progress);
        });
        let id_for_done = dl_id.clone();
        let app_for_done = dl_app.clone();
        download.connect_finished(move |_dl| {
            let id = id_for_done.get();
            if id == 0 {
                return;
            }
            ACTIVE_DOWNLOADS.with(|map| {
                map.borrow_mut().remove(&id);
            });
            if let Ok(mut store) = app_for_done.state::<DownloadsState>().0.lock() {
                store.set_status(id, "done");
            }
            emit_downloads_snapshot(&app_for_done);
        });
        let id_for_fail = dl_id;
        let app_for_fail = dl_app;
        download.connect_failed(move |_dl, err| {
            let id = id_for_fail.get();
            if id == 0 {
                return;
            }
            ACTIVE_DOWNLOADS.with(|map| {
                map.borrow_mut().remove(&id);
            });
            let status = if err.message().to_ascii_lowercase().contains("cancel") {
                "canceled"
            } else {
                "failed"
            };
            if let Ok(mut store) = app_for_fail.state::<DownloadsState>().0.lock() {
                store.set_status(id, status);
            }
            emit_downloads_snapshot(&app_for_fail);
        });
    });
}

pub(crate) fn emit_library_snapshot(app: &AppHandle) {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .ok()
        .map(|store| store.snapshot());
    if let Some(snapshot) = snapshot {
        let _ = app.emit_to(UI_LABEL, "library-state", snapshot);
    }
}

pub(crate) fn emit_tabs_snapshot(app: &AppHandle) {
    let snapshot = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.snapshot());
    let Some(snapshot) = snapshot else {
        return;
    };
    let active_nav = snapshot
        .tabs
        .iter()
        .find(|tab| tab.id == snapshot.active_tab_id)
        .map(|tab| NavState {
            url: tab.url.clone(),
            loading: tab.loading,
            can_go_back: tab.can_go_back,
            can_go_forward: tab.can_go_forward,
            zoom: tab.zoom,
        });
    let _ = app.emit_to(UI_LABEL, "tabs-state", snapshot);
    if let Some(nav) = active_nav {
        let _ = app.emit_to(UI_LABEL, "nav-state", nav);
    }
    persist_session(app, false);
}

fn record_finished_visit(app: &AppHandle, url: &str, title: &str) {
    if is_incognito(app) {
        return;
    }
    let recorded = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| store.record_visit(url, title))
        .unwrap_or(false);
    if recorded {
        emit_library_snapshot(app);
    }
}

pub(crate) fn set_tab_loading(app: &AppHandle, tab_id: u64, loading: bool) {
    let mut changed = false;
    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            if tab.loading != loading {
                tab.loading = loading;
                changed = true;
            }
        }
    }
    if changed {
        emit_tabs_snapshot(app);
    }
}

fn is_cancelled_load_message(message: &str) -> bool {
    let lower = message.trim().to_ascii_lowercase();
    lower == "operation was cancelled"
        || lower == "operation was canceled"
        || lower.contains("load request cancelled")
        || lower.contains("load request canceled")
        || lower.contains("frame load was interrupted")
}

#[cfg(target_os = "linux")]
fn is_cancelled_load_error(err: &glib::Error) -> bool {
    if err.matches(webkit2gtk::NetworkError::Cancelled)
        || err.matches(webkit2gtk::PolicyError::FrameLoadInterruptedByPolicyChange)
    {
        return true;
    }
    let is_gio_cancelled = unsafe {
        let quark: glib::Quark = glib::translate::from_glib(gio_sys::g_io_error_quark());
        err.domain() == quark && err.code() == gio_sys::G_IO_ERROR_CANCELLED
    };
    is_gio_cancelled || is_cancelled_load_message(err.message())
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_load_error_html(
    url: &str,
    message: &str,
    theme: settings::Theme,
    lang: settings::Language,
) -> String {
    let (title, retry_label) = match lang {
        settings::Language::Ru => ("Не удалось загрузить страницу", "Повторить"),
        settings::Language::Uk => ("Не вдалося завантажити сторінку", "Повторити"),
        settings::Language::En => ("Unable to load page", "Reload"),
    };
    let (bg, card, border, text, muted, btn_bg, btn_hover) = match theme {
        settings::Theme::Dark => (
            "#0f0f0f", "#181818", "#2c2c2c", "#e8e8e8", "#9a9a9a", "#262626", "#303030",
        ),
        settings::Theme::Light => (
            "#eeeeec", "#ffffff", "#d4d4d2", "#1b1b1b", "#666666", "#e5e5e3", "#dadad8",
        ),
        settings::Theme::Crimson => (
            "#141110", "#221d1c", "rgba(235,229,218,0.173)", "#ebe5da", "#b4aba0", "#2f2928", "#38312f",
        ),
    };
    let escaped_url = html_escape(url);
    let detail = if message.trim().is_empty() { title } else { message.trim() };
    let escaped_detail = html_escape(detail);
    let retry_action = if url.starts_with("http://") || url.starts_with("https://") {
        format!("<a class=\"btn\" href=\"{escaped_url}\">{retry_label}</a>")
    } else {
        String::new()
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title><style>*{{box-sizing:border-box}}html,body{{margin:0;height:100%;background:{bg};color:{text};font:14px/1.5 system-ui,-apple-system,sans-serif}}body{{display:flex;align-items:center;justify-content:center;padding:24px}}.card{{width:100%;max-width:480px;background:{card};border:1px solid {border};border-radius:12px;padding:24px}}h1{{margin:0 0 8px;font-size:18px;font-weight:600}}.url{{margin:0 0 12px;color:{muted};word-break:break-all;font-size:13px}}.msg{{margin:0 0 20px;color:{text};opacity:.86;font-size:13px}}.btn{{display:inline-flex;align-items:center;justify-content:center;height:34px;padding:0 16px;border-radius:8px;border:1px solid {border};background:{btn_bg};color:{text};text-decoration:none;font-size:13px;font-weight:500}}.btn:hover{{background:{btn_hover}}}</style></head><body><main class=\"card\"><h1>{title}</h1><p class=\"url\">{escaped_url}</p><p class=\"msg\">{escaped_detail}</p>{retry_action}</main></body></html>"
    )
}

fn update_tab_nav(app: &AppHandle, tab_id: u64, url: String, loading: bool) {
    let target_zoom = saved_zoom(app, &url);
    let label = tabs::TabStore::webview_label(tab_id);
    #[cfg(target_os = "linux")]
    if let Some(content) = app.get_webview(&label) {
        let app_handle = app.clone();
        let next_url = url.clone();
        let res = content.with_webview(move |platform| {
            use webkit2gtk::WebViewExt;
            let view = platform.inner();
            let can_go_back = view.can_go_back();
            let can_go_forward = view.can_go_forward();
            let mut visit_title = String::new();
            let mut sync_zoom = false;
            if let Ok(mut store) = app_handle.state::<TabsState>().0.lock() {
                if let Some(tab) = store.get_mut(tab_id) {
                    let key_changed = zoom::zoom_key(&tab.url) != zoom::zoom_key(&next_url);
                    tab.url = next_url.clone();
                    tab.loading = loading;
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
                    if key_changed || (!loading && (tab.zoom - target_zoom).abs() > 1e-4) {
                        tab.zoom = target_zoom;
                    }
                    sync_zoom = key_changed || !loading;
                    visit_title = tab.title.clone();
                }
            }
            if sync_zoom && (view.zoom_level() - target_zoom).abs() > 1e-4 {
                view.set_zoom_level(target_zoom);
            }
            if !loading {
                record_finished_visit(&app_handle, &next_url, &visit_title);
            }
            emit_tabs_snapshot(&app_handle);
        });
        if res.is_ok() {
            return;
        }
    }

    let mut visit_title = String::new();
    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            let key_changed = zoom::zoom_key(&tab.url) != zoom::zoom_key(&url);
            tab.url = url.clone();
            tab.loading = loading;
            if key_changed || (!loading && (tab.zoom - target_zoom).abs() > 1e-4) {
                tab.zoom = target_zoom;
            }
            visit_title = tab.title.clone();
        }
    }
    if !loading {
        record_finished_visit(app, &url, &visit_title);
    }
    emit_tabs_snapshot(app);
}

fn update_tab_title(app: &AppHandle, tab_id: u64, title: String) {
    let mut current_url = String::new();
    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            tab.title = title.clone();
            current_url = tab.url.clone();
        }
    }
    if !is_incognito(app) {
        let changed = app
            .state::<LibraryState>()
            .0
            .lock()
            .map(|mut store| store.update_title(&current_url, &title))
            .unwrap_or(false);
        if changed {
            emit_library_snapshot(app);
        }
    }
    emit_tabs_snapshot(app);
}

fn clear_cosmetic(webview: &Webview) {
    let _ = content_blocker::apply_cosmetic(webview, String::new(), 0, String::new());
}

fn inject_cosmetic(webview: &Webview, url: &str) {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return;
    }
    if !adblock_enabled(webview.app_handle()) {
        clear_cosmetic(webview);
        return;
    }
    let res = adblock::cosmetic_resources(url);
    if let Err(err) =
        content_blocker::apply_cosmetic(webview, res.css, res.selector_count, res.injected_script)
    {
        eprintln!("adblock cosmetic error: {err}");
    }
}

pub(crate) fn is_initial_nav_released(app: &AppHandle) -> bool {
    app.state::<FilterState>()
        .0
        .lock()
        .map(|guard| guard.gate.released)
        .unwrap_or(true)
}

fn navigate_tab_now(app: &AppHandle, tab_id: u64, target: Url) {
    let label = tabs::TabStore::webview_label(tab_id);
    if let Some(content) = app.get_webview(&label) {
        inject_cosmetic(&content, target.as_str());
        if let Err(err) = content.navigate(target) {
            eprintln!("adblock tab navigation error ({label}): {err}");
        }
    }
}

fn release_initial_navigation(app: &AppHandle, _reason: &str) {
    let pending = app
        .state::<FilterState>()
        .0
        .lock()
        .ok()
        .and_then(|mut guard| guard.gate.release());
    let Some((tab_id, target)) = pending else {
        return;
    };
    navigate_tab_now(app, tab_id, target);
}

fn update_manifest_after_attach(
    app: &AppHandle,
    filter_dir: &Path,
    saved_entries: &HashMap<String, filter_lists::ManifestEntry>,
    failed_lists: &[String],
) {
    if saved_entries.is_empty() && failed_lists.is_empty() {
        return;
    }
    let manifest_path = filter_dir.join(MANIFEST_FILE);
    let mut manifest = filter_lists::read_manifest(&manifest_path);
    let mut changed = false;

    for (name, entry) in saved_entries {
        if failed_lists.iter().any(|failed| failed == name) {
            continue;
        }
        if manifest.get(name) != Some(entry) {
            manifest.insert(name.clone(), entry.clone());
            changed = true;
        }
    }
    for name in failed_lists {
        if manifest.remove(name).is_some() {
            changed = true;
        }
    }

    if changed {
        if let Err(err) = filter_lists::write_manifest(&manifest_path, &manifest) {
            eprintln!("adblock manifest write error: {err}");
        }
    }

    if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
        for name in saved_entries.keys() {
            if failed_lists.iter().any(|failed| failed == name) {
                continue;
            }
            if let Some(spec) = guard.specs.iter_mut().find(|item| &item.name == name) {
                spec.chunks = None;
            }
            guard.pending_manifest.remove(name);
        }
    }
}

fn attach_specs(
    app: &AppHandle,
    webview: &Webview,
    filter_dir: &Path,
    specs: &[content_blocker::FilterSpec],
    saved_entries: HashMap<String, filter_lists::ManifestEntry>,
    after_done: Option<Box<dyn FnOnce() + Send>>,
) {
    let done_app = app.clone();
    let done_dir = filter_dir.to_path_buf();
    let mut after_done = after_done;
    let on_done: Box<dyn FnOnce(Vec<String>) + Send> = Box::new(move |failed_lists| {
        update_manifest_after_attach(&done_app, &done_dir, &saved_entries, &failed_lists);
        if let Some(cb) = after_done.take() {
            cb();
        }
    });
    if let Err(err) = content_blocker::attach_lists(webview, filter_dir, specs, Some(on_done)) {
        eprintln!("adblock content blocker error: {err}");
    }
}

pub(crate) fn default_filter_spec() -> Vec<content_blocker::FilterSpec> {
    adblock::compile_content_blocking_chunks(adblock::DEFAULT_FILTERS, adblock::MAX_RULES_PER_LIST)
        .map(|(chunks, _, _)| {
            vec![content_blocker::FilterSpec {
                name: "default".to_string(),
                chunk_count: chunks.len(),
                chunks: Some(chunks),
            }]
        })
        .unwrap_or_default()
}

fn existing_tab_ids(app: &AppHandle) -> Vec<u64> {
    app.state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.webview_ids())
        .unwrap_or_default()
}

pub(crate) fn attach_to_all_tabs(
    app: &AppHandle,
    filter_dir: &Path,
    specs: &[content_blocker::FilterSpec],
    pending_manifest: HashMap<String, filter_lists::ManifestEntry>,
    release_tab_id: Option<u64>,
) {
    let ids = existing_tab_ids(app);
    let adblock_on = adblock_enabled(app);
    for (idx, tab_id) in ids.into_iter().enumerate() {
        let label = tabs::TabStore::webview_label(tab_id);
        let Some(webview) = app.get_webview(&label) else {
            continue;
        };
        let saved = if idx == 0 {
            pending_manifest.clone()
        } else {
            HashMap::new()
        };
        let is_release_target = release_tab_id == Some(tab_id);
        let after_done = if is_release_target {
            let release_app = app.clone();
            Some(Box::new(move || {
                release_initial_navigation(&release_app, "filters ready");
            }) as Box<dyn FnOnce() + Send>)
        } else {
            None
        };
        if adblock_on {
            attach_specs(app, &webview, filter_dir, specs, saved, after_done);
            if !is_release_target {
                if let Ok(current_url) = webview.url() {
                    inject_cosmetic(&webview, current_url.as_str());
                }
            }
        } else {
            attach_specs(app, &webview, filter_dir, &[], HashMap::new(), after_done);
            clear_cosmetic(&webview);
        }
    }
}

pub(crate) fn apply_filter_lists(app: &AppHandle, filter_dir: &Path, lists: &[filter_lists::FilterList]) {
    if lists.is_empty() {
        return;
    }
    let combined = lists
        .iter()
        .map(|list| list.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    adblock::replace_engine(&combined);

    let manifest = filter_lists::read_manifest(&filter_dir.join(MANIFEST_FILE));
    let mut specs = Vec::new();
    let mut pending_manifest = HashMap::new();

    for list in lists {
        if let Some(stamp) = list.stamp {
            if let Some(entry) = manifest.get(&list.name) {
                if entry.stamp == stamp && entry.chunk_count > 0 {
                    specs.push(content_blocker::FilterSpec {
                        name: list.name.clone(),
                        chunk_count: entry.chunk_count,
                        chunks: None,
                    });
                    continue;
                }
            }
        }

        match adblock::compile_content_blocking_chunks(&list.content, adblock::MAX_RULES_PER_LIST) {
            Ok((chunks, total_rules, ignore_rules)) => {
                let _ = (total_rules, ignore_rules);
                let chunk_count = chunks.len();
                if let Some(stamp) = list.stamp {
                    pending_manifest.insert(
                        list.name.clone(),
                        filter_lists::ManifestEntry { chunk_count, stamp },
                    );
                }
                specs.push(content_blocker::FilterSpec {
                    name: list.name.clone(),
                    chunk_count,
                    chunks: Some(chunks),
                });
            }
            Err(err) => eprintln!("adblock compile error ({}): {err}", list.name),
        }
    }

    if specs.is_empty() {
        return;
    }

    let release_tab_id = app
        .state::<FilterState>()
        .0
        .lock()
        .ok()
        .and_then(|mut guard| {
            guard.specs = specs.clone();
            guard.pending_manifest = pending_manifest.clone();
            guard.cache_scanned = true;
            if guard.gate.released {
                None
            } else {
                guard.gate.pending.as_ref().map(|(id, _)| *id)
            }
        });

    attach_to_all_tabs(app, filter_dir, &specs, pending_manifest, release_tab_id);
}

pub(crate) fn start_filter_sync(app: AppHandle) {
    std::thread::spawn(move || {
        let (lists_dir, filter_dir) = match filter_dirs(&app) {
            Ok(dirs) => dirs,
            Err(err) => {
                eprintln!("adblock cache dir error: {err}");
                if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
                    guard.cache_scanned = true;
                }
                release_initial_navigation(&app, "cache dir error");
                return;
            }
        };

        let cached = filter_lists::read_cached(&lists_dir);
        if !cached.is_empty() {
            apply_filter_lists(&app, &filter_dir, &cached);
        } else {
            let defaults = default_filter_spec();
            let release_tab_id = app
                .state::<FilterState>()
                .0
                .lock()
                .ok()
                .and_then(|mut guard| {
                    guard.specs = defaults.clone();
                    guard.pending_manifest.clear();
                    guard.cache_scanned = true;
                    if guard.gate.released {
                        None
                    } else {
                        guard.gate.pending.as_ref().map(|(id, _)| *id)
                    }
                });
            attach_to_all_tabs(&app, &filter_dir, &defaults, HashMap::new(), release_tab_id);
        }

        if filter_lists::needs_refresh(&lists_dir) {
            match filter_lists::refresh_cache(&lists_dir) {
                Ok(updated) => apply_filter_lists(&app, &filter_dir, &updated),
                Err(err) => eprintln!("adblock filter sync fallback: {err}"),
            }
        }
    });
}

fn spawn_initial_nav_timeout(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(INITIAL_NAV_TIMEOUT);
        release_initial_navigation(&app, "timeout");
    });
}

pub(crate) fn show_only_active_tab(app: &AppHandle, window: &Window, active_id: u64) {
    sync_layout(app, window);
    if active_tab_is_internal(app) {
        return;
    }
    let lazy_url = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| {
            store.get(active_id).and_then(|tab| {
                if !tab.has_webview && (tab.url.starts_with("http://") || tab.url.starts_with("https://")) {
                    Url::parse(&tab.url).ok()
                } else {
                    None
                }
            })
        });
    if let Some(target) = lazy_url {
        let _ = create_tab_webview(app, window, active_id, target);
        return;
    }
    for id in existing_tab_ids(app) {
        let label = tabs::TabStore::webview_label(id);
        let Some(webview) = window.get_webview(&label) else {
            continue;
        };
        if id == active_id {
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
    }
}

#[cfg(target_os = "linux")]
fn apply_webview_smooth_scrolling(view: &webkit2gtk::WebView, enabled: bool) {
    if let Some(settings) = webkit2gtk::WebViewExt::settings(view) {
        webkit2gtk::SettingsExt::set_enable_smooth_scrolling(&settings, enabled);
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn apply_smooth_scrolling(app: &AppHandle, enabled: bool) {
    if let Some(ui) = app.get_webview(UI_LABEL) {
        let _ = ui.with_webview(move |platform| {
            apply_webview_smooth_scrolling(&platform.inner(), enabled);
        });
    }
    for id in existing_tab_ids(app) {
        let label = tabs::TabStore::webview_label(id);
        if let Some(content) = app.get_webview(&label) {
            let _ = content.with_webview(move |platform| {
                apply_webview_smooth_scrolling(&platform.inner(), enabled);
            });
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn apply_smooth_scrolling(_app: &AppHandle, _enabled: bool) {}

pub(crate) fn hide_all_tabs(app: &AppHandle, window: &Window) {
    for id in existing_tab_ids(app) {
        let label = tabs::TabStore::webview_label(id);
        if let Some(webview) = window.get_webview(&label) {
            let _ = webview.hide();
        }
    }
}

pub(crate) fn create_tab_webview(
    app: &AppHandle,
    window: &Window,
    tab_id: u64,
    target: Url,
) -> Result<(), String> {
    let label = tabs::TabStore::webview_label(tab_id);
    let layout = logical_layout(app, window);
    let blank = Url::parse("about:blank").map_err(|e| e.to_string())?;

    let nav_app = app.clone();
    let load_app = app.clone();
    let title_app = app.clone();
    let nav_label = label.clone();

    let tab_theme = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get().theme)
        .unwrap_or(settings::Theme::Dark);
    let mut builder = WebviewBuilder::new(label.clone(), WebviewUrl::External(blank))
        .background_color(theme_bg_color(tab_theme))
        .on_navigation(move |next_url| {
            let next = next_url.as_str();
            if next == "about:blank" {
                return true;
            }
            if adblock_enabled(&nav_app) && adblock::should_block(next, next, "document", "GET") {
                let current = nav_app
                    .get_webview(&nav_label)
                    .and_then(|wv| wv.url().ok())
                    .map(|u| u.to_string())
                    .unwrap_or_default();
                update_tab_nav(&nav_app, tab_id, current, false);
                return false;
            }
            if let Some(content) = nav_app.get_webview(&nav_label) {
                inject_cosmetic(&content, next);
            }
            #[cfg(not(target_os = "linux"))]
            update_tab_nav(&nav_app, tab_id, next_url.to_string(), true);
            true
        })
        .on_page_load(move |_wv, payload| {
            let url_str = payload.url().to_string();
            if url_str.is_empty() || url_str == "about:blank" {
                return;
            }
            let loading = matches!(payload.event(), PageLoadEvent::Started);
            update_tab_nav(&load_app, tab_id, url_str, loading);
        })
        .on_document_title_changed(move |_wv, title| {
            update_tab_title(&title_app, tab_id, title);
        });
    #[cfg(target_os = "windows")]
    if let Some(dir) = webview2_data_dir(app) {
        builder = builder.data_directory(dir);
    }
    if is_incognito(app) {
        builder = builder.incognito(true);
    }

    hide_all_tabs(app, window);

    let content_webview = window
        .add_child(
            builder,
            LogicalPosition::new(layout.content_x, layout.content_y),
            LogicalSize::new(layout.content_width, layout.content_height),
        )
        .map_err(|e| e.to_string())?;

    let initial_zoom = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| store.get(tab_id).map(|t| clamp_zoom(t.zoom)))
        .unwrap_or(1.0);

    #[cfg(target_os = "linux")]
    {
        let create_app = app.clone();
        let cache_label = label.clone();
        let _ = content_webview.with_webview(move |platform| {
            use webkit2gtk::{URIRequestExt, WebViewExt};
            let view = platform.inner();
            view.set_zoom_level(initial_zoom);
            cache_native_webview(cache_label, view.clone());
            let app_for_create = create_app.clone();
            use gtk::prelude::WidgetExt;
            use webkit2gtk::{FaviconDatabaseExt, HitTestResultExt, WebContextExt};
            if let Some(context) = view.context() {
                hook_context_downloads(app_for_create.clone(), &context);
            }
            context_menu::attach(&view, app_for_create.clone());
            if let Some(settings) = webkit2gtk::WebViewExt::settings(&view) {
                webkit2gtk::SettingsExt::set_enable_developer_extras(&settings, true);
            }
            let smooth = app_for_create
                .state::<SettingsState>()
                .0
                .lock()
                .map(|store| store.get().smooth_scrolling)
                .unwrap_or(true);
            apply_webview_smooth_scrolling(&view, smooth);
            if let Some(find_ctrl) = view.find_controller() {
                use webkit2gtk::FindControllerExt;
                let count_app = app_for_create.clone();
                find_ctrl.connect_counted_matches(move |_ctrl, count| {
                    let _ = count_app.emit_to(
                        UI_LABEL,
                        "find-count",
                        serde_json::json!({ "tab_id": tab_id, "count": count }),
                    );
                });
                let fail_app = app_for_create.clone();
                find_ctrl.connect_failed_to_find_text(move |_ctrl| {
                    let _ = fail_app.emit_to(
                        UI_LABEL,
                        "find-count",
                        serde_json::json!({ "tab_id": tab_id, "count": 0 }),
                    );
                });
            }
            let load_changed_app = app_for_create.clone();
            view.connect_load_changed(move |_wv, event| {
                if event == webkit2gtk::LoadEvent::Started {
                    set_tab_loading(&load_changed_app, tab_id, true);
                }
            });
            let fail_app = app_for_create.clone();
            view.connect_load_failed(move |wv, _event, failed_uri, err| {
                if is_cancelled_load_error(err) {
                    if !wv.is_loading() {
                        set_tab_loading(&fail_app, tab_id, false);
                    }
                    return true;
                }
                set_tab_loading(&fail_app, tab_id, false);
                let (theme, lang) = fail_app
                    .state::<SettingsState>()
                    .0
                    .lock()
                    .map(|store| {
                        let s = store.get();
                        (s.theme, s.language)
                    })
                    .unwrap_or((settings::Theme::Dark, settings::Language::En));
                let html = build_load_error_html(failed_uri, err.message(), theme, lang);
                wv.load_alternate_html(&html, failed_uri, None);
                true
            });
            let app_for_fav = app_for_create.clone();
            view.connect_favicon_notify(move |wv| {
                let page_uri = wv.uri().map(|g| g.to_string()).unwrap_or_default();
                let fav_uri = wv
                    .context()
                    .and_then(|ctx| ctx.favicon_database())
                    .and_then(|db| db.favicon_uri(&page_uri))
                    .map(|g| g.to_string());
                if let Ok(mut store) = app_for_fav.state::<TabsState>().0.lock() {
                    if let Some(tab) = store.get_mut(tab_id) {
                        if tab.favicon != fav_uri {
                            tab.favicon = fav_uri;
                        } else {
                            return;
                        }
                    }
                }
                emit_tabs_snapshot(&app_for_fav);
            });
            let app_for_hover = app_for_create.clone();
            view.connect_mouse_target_changed(move |wv, hit, _mods| {
                let uri = if hit.context_is_link() {
                    hit.link_uri().map(|g| g.to_string())
                } else {
                    None
                };
                wv.set_tooltip_text(uri.as_deref());
                let _ = app_for_hover.emit_to(UI_LABEL, "hover-url", uri.unwrap_or_default());
            });
            view.connect_create(move |_wv, action| {
                let uri = action
                    .request()
                    .and_then(|req| req.uri())
                    .map(|g| g.to_string());
                if let Some(target_uri) = uri {
                    if target_uri.starts_with("http://") || target_uri.starts_with("https://") {
                        let next_app = app_for_create.clone();
                        glib::idle_add_local_once(move || {
                            let _ = commands::tab_create_sync(next_app, Some(target_uri), None);
                        });
                    }
                }
                None
            });
            let app_for_scroll = create_app;
            let smooth_acc = std::cell::Cell::new(0.0_f64);
            let smooth_last = std::cell::Cell::new(std::time::Instant::now());
            view.connect_scroll_event(move |_wv, event| {
                if !event.state().contains(gdk::ModifierType::CONTROL_MASK) {
                    return glib::Propagation::Proceed;
                }
                let dir = match event.direction() {
                    gdk::ScrollDirection::Up => {
                        smooth_acc.set(0.0);
                        1
                    }
                    gdk::ScrollDirection::Down => {
                        smooth_acc.set(0.0);
                        -1
                    }
                    gdk::ScrollDirection::Smooth => {
                        let (_, dy) = event.delta();
                        let now = std::time::Instant::now();
                        let mut acc = if now.duration_since(smooth_last.get()) > Duration::from_millis(180) {
                            0.0
                        } else {
                            smooth_acc.get()
                        };
                        smooth_last.set(now);
                        if (acc > 0.0 && dy < 0.0) || (acc < 0.0 && dy > 0.0) {
                            acc = 0.0;
                        }
                        acc += dy;
                        if acc <= -0.8 {
                            smooth_acc.set(0.0);
                            1
                        } else if acc >= 0.8 {
                            smooth_acc.set(0.0);
                            -1
                        } else {
                            smooth_acc.set(acc);
                            return glib::Propagation::Stop;
                        }
                    }
                    _ => 0,
                };
                if dir != 0 {
                    let _ = zoom_adjust(app_for_scroll.clone(), dir);
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
        });
    }
    #[cfg(not(target_os = "linux"))]
    let _ = initial_zoom;

    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            tab.has_webview = true;
            tab.unloaded = false;
            tab.url = target.to_string();
            tab.loading = true;
        }
    }
    emit_tabs_snapshot(app);

    let (deferred_initial, cache_scanned, specs, pending_manifest) = app
        .state::<FilterState>()
        .0
        .lock()
        .map(|mut guard| {
            let deferred = guard.gate.queue_or_update(tab_id, target.clone());
            (
                deferred,
                guard.cache_scanned,
                guard.specs.clone(),
                guard.pending_manifest.clone(),
            )
        })
        .unwrap_or((false, false, Vec::new(), HashMap::new()));

    if deferred_initial {
        spawn_initial_nav_timeout(app.clone());
        if cache_scanned {
            if let Ok((_, filter_dir)) = filter_dirs(app) {
                let release_app = app.clone();
                let after_done: Box<dyn FnOnce() + Send> = Box::new(move || {
                    release_initial_navigation(&release_app, "filters ready");
                });
                attach_specs(
                    app,
                    &content_webview,
                    &filter_dir,
                    &specs,
                    pending_manifest,
                    Some(after_done),
                );
            } else {
                release_initial_navigation(app, "cache dir unavailable");
            }
        }
        return Ok(());
    }

    if cache_scanned && !specs.is_empty() {
        if let Ok((_, filter_dir)) = filter_dirs(app) {
            let nav_app = app.clone();
            let nav_target = target.clone();
            let after_done: Box<dyn FnOnce() + Send> = Box::new(move || {
                navigate_tab_now(&nav_app, tab_id, nav_target);
            });
            attach_specs(
                app,
                &content_webview,
                &filter_dir,
                &specs,
                pending_manifest,
                Some(after_done),
            );
            return Ok(());
        }
    }

    navigate_tab_now(app, tab_id, target);
    Ok(())
}

pub(crate) fn active_tab_id(app: &AppHandle) -> Option<u64> {
    app.state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.active_id())
}


fn focus_ui_and_emit(app: &AppHandle, event: &str) {
    if let Some(ui) = app.get_webview(UI_LABEL) {
        let _ = ui.set_focus();
    }
    let _ = app.emit_to(UI_LABEL, event, ());
}

pub(crate) fn focus_address(app: &AppHandle) {
    focus_ui_and_emit(app, "focus-address");
}

pub(crate) fn focus_find(app: &AppHandle) {
    if active_tab_is_internal(app) {
        return;
    }
    focus_ui_and_emit(app, "focus-find");
}


#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShortcutAction {
    NewTab,
    CloseTab,
    CycleTab(bool),
    SelectTab(usize),
    FocusAddress,
    Find,
    OpenSettings,
    Reload,
    ReopenClosed,
    GoBack,
    GoForward,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleDevTools,
    ToggleBookmarksBar,
    ToggleSidebar,
    NewIncognitoWindow,
    Escape,
}

#[cfg(target_os = "linux")]
fn match_shortcut(key: gdk::keys::Key, state: gdk::ModifierType) -> Option<ShortcutAction> {
    use gdk::keys::constants as keys;
    use gdk::ModifierType;

    let mods = state & (ModifierType::CONTROL_MASK | ModifierType::SHIFT_MASK | ModifierType::MOD1_MASK);
    let ctrl = mods.contains(ModifierType::CONTROL_MASK);
    let shift = mods.contains(ModifierType::SHIFT_MASK);
    let alt = mods.contains(ModifierType::MOD1_MASK);
    let lower = key.to_lower();

    if ctrl && !alt && shift && (lower == keys::t || lower == keys::Cyrillic_ie) {
        return Some(ShortcutAction::ReopenClosed);
    }
    if ctrl && !alt && shift && (lower == keys::i || lower == keys::Cyrillic_sha) {
        return Some(ShortcutAction::ToggleDevTools);
    }
    if ctrl && !alt && shift && (lower == keys::b || lower == keys::Cyrillic_i) {
        return Some(ShortcutAction::ToggleBookmarksBar);
    }
    if ctrl && !alt && shift && (lower == keys::n || lower == keys::Cyrillic_te) {
        return Some(ShortcutAction::NewIncognitoWindow);
    }
    if !ctrl && !alt && !shift && key == keys::F12 {
        return Some(ShortcutAction::ToggleDevTools);
    }
    if ctrl && !alt && (key == keys::Tab || key == keys::ISO_Left_Tab) {
        let forward = !shift && key != keys::ISO_Left_Tab;
        return Some(ShortcutAction::CycleTab(forward));
    }
    if ctrl && !alt {
        match key {
            keys::plus | keys::equal | keys::KP_Add => return Some(ShortcutAction::ZoomIn),
            keys::minus | keys::KP_Subtract => return Some(ShortcutAction::ZoomOut),
            keys::_0 | keys::KP_0 if !shift => return Some(ShortcutAction::ZoomReset),
            _ => {}
        }
    }
    if ctrl && !alt && !shift {
        let indexed = match key {
            keys::_1 => Some(0),
            keys::_2 => Some(1),
            keys::_3 => Some(2),
            keys::_4 => Some(3),
            keys::_5 => Some(4),
            keys::_6 => Some(5),
            keys::_7 => Some(6),
            keys::_8 => Some(7),
            keys::_9 => Some(8),
            _ => None,
        };
        if let Some(index) = indexed {
            return Some(ShortcutAction::SelectTab(index));
        }
        return match lower {
            keys::t | keys::Cyrillic_ie => Some(ShortcutAction::NewTab),
            keys::w | keys::Cyrillic_tse => Some(ShortcutAction::CloseTab),
            keys::l | keys::Cyrillic_de => Some(ShortcutAction::FocusAddress),
            keys::f | keys::Cyrillic_a => Some(ShortcutAction::Find),
            keys::comma | keys::Cyrillic_be => Some(ShortcutAction::OpenSettings),
            keys::r | keys::Cyrillic_ka => Some(ShortcutAction::Reload),
            keys::s | keys::Cyrillic_yeru => Some(ShortcutAction::ToggleSidebar),
            _ => None,
        };
    }
    if !ctrl && !alt && !shift && key == keys::Escape {
        return Some(ShortcutAction::Escape);
    }
    if !ctrl && !alt && !shift && key == keys::F5 {
        return Some(ShortcutAction::Reload);
    }
    if alt && !ctrl && !shift {
        return match key {
            keys::Left => Some(ShortcutAction::GoBack),
            keys::Right => Some(ShortcutAction::GoForward),
            _ => None,
        };
    }
    None
}

#[cfg(target_os = "linux")]
fn attach_shortcuts(window: &Window, app: AppHandle) {
    use gtk::prelude::WidgetExt;

    let Ok(gtk_win) = window.gtk_window() else {
        eprintln!("shortcut init error: missing gtk window");
        return;
    };
    gtk_win.connect_key_press_event(move |_win, event| {
        let Some(action) = match_shortcut(event.keyval(), event.state()) else {
            return glib::Propagation::Proceed;
        };
        let app_handle = app.clone();
        match action {
            ShortcutAction::NewTab => {
                let _ = tab_create_sync(app_handle, None, None);
            }
            ShortcutAction::CloseTab => {
                if let Some(id) = active_tab_id(&app_handle) {
                    let _ = tab_close_sync(app_handle, id);
                }
            }
            ShortcutAction::CycleTab(forward) => {
                let _ = tab_cycle_sync(app_handle, forward);
            }
            ShortcutAction::SelectTab(index) => {
                let _ = tab_select_index_sync(app_handle, index);
            }
            ShortcutAction::FocusAddress => focus_address(&app_handle),
            ShortcutAction::Find => focus_find(&app_handle),
            ShortcutAction::OpenSettings => {
                let _ = app_handle.emit_to(UI_LABEL, "open-settings", ());
            }
            ShortcutAction::Reload => {
                let _ = reload(app_handle);
            }
            ShortcutAction::ReopenClosed => {
                let _ = tab_reopen_closed_sync(app_handle);
            }
            ShortcutAction::GoBack => {
                let _ = go_back(app_handle);
            }
            ShortcutAction::GoForward => {
                let _ = go_forward(app_handle);
            }
            ShortcutAction::ZoomIn => {
                let _ = zoom_adjust(app_handle, 1);
            }
            ShortcutAction::ZoomOut => {
                let _ = zoom_adjust(app_handle, -1);
            }
            ShortcutAction::ZoomReset => {
                let _ = zoom_adjust(app_handle, 0);
            }
            ShortcutAction::ToggleDevTools => {
                let _ = toggle_devtools(app_handle);
            }
            ShortcutAction::ToggleBookmarksBar => {
                let _ = app_handle.emit_to(UI_LABEL, "toggle-bookmarks-bar", ());
            }
            ShortcutAction::ToggleSidebar => {
                if tab_position(&app_handle) == settings::TabPosition::Left {
                    let _ = app_handle.emit_to(UI_LABEL, "toggle-sidebar", ());
                } else {
                    return glib::Propagation::Proceed;
                }
            }
            ShortcutAction::NewIncognitoWindow => {
                let _ = open_incognito_window();
            }
            ShortcutAction::Escape => {
                let _ = app_handle.emit_to(UI_LABEL, "escape-pressed", ());
                return glib::Propagation::Proceed;
            }
        }
        glib::Propagation::Stop
    });
}

#[cfg(not(target_os = "linux"))]
fn attach_shortcuts(_window: &Window, _app: AppHandle) {}



pub fn run() {
    let incognito = has_incognito_flag(std::env::args().skip(1));
    tauri::Builder::default()
        .manage(FilterState::default())
        .manage(TabsState::default())
        .manage(SettingsState::default())
        .manage(LibraryState::default())
        .manage(ZoomState::default())
        .manage(UiOverlay::default())
        .manage(ToolbarCustomizing::default())
        .manage(FilterSyncBusy::default())
        .manage(IncognitoMode(incognito))
        .manage(SessionState::default())
        .manage(DownloadsState::default())
        .setup(move |app| {
            let mut initial_nav: Option<(u64, Url)> = None;
            if let Ok(data_dir) = app.path().app_data_dir() {
                let loaded_settings = {
                    let store = if incognito {
                        settings::SettingsStore::load_readonly(data_dir.clone())
                    } else {
                        settings::SettingsStore::load(data_dir.clone())
                    };
                    let s = store.get();
                    if let Ok(mut guard) = app.state::<SettingsState>().0.lock() {
                        *guard = store;
                    }
                    s
                };
                if incognito {
                    if let Ok(mut guard) = app.state::<LibraryState>().0.lock() {
                        *guard = storage::LibraryStore::load_incognito(data_dir.clone());
                    }
                } else {
                    if let Ok(mut guard) = app.state::<LibraryState>().0.lock() {
                        *guard = storage::LibraryStore::load(data_dir.clone());
                    }
                    if let Ok(mut guard) = app.state::<ZoomState>().0.lock() {
                        *guard = zoom::ZoomStore::load(data_dir.join(zoom::ZOOM_FILE));
                    }
                    let folders_path = data_dir.join(FOLDERS_FILE);
                    if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                        guard.load_folders(folders_path);
                    }
                    let session_path = data_dir.join(SESSION_FILE);
                    if let Some(session) = tabs::TabStore::load_session(&session_path) {
                        if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                            guard.restore_with_mode(session, loaded_settings.startup_mode, is_restorable_url);
                        }
                    }
                    if loaded_settings.startup_mode == settings::StartupMode::Clean
                        && !loaded_settings.home_page.trim().is_empty()
                    {
                        let active_id = app
                            .state::<TabsState>()
                            .0
                            .lock()
                            .ok()
                            .map(|guard| guard.active_id());
                        let home = &loaded_settings.home_page;
                        if let Some(aid) = active_id {
                            if let Some(internal) = normalize_internal_url(home) {
                                if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                                    if let Some(tab) = guard.get_mut(aid) {
                                        tab.url = internal.to_string();
                                        tab.title = internal_tab_title(internal).to_string();
                                    }
                                }
                            } else if let Some(target) = resolve_target_url(home, loaded_settings.search_engine) {
                                if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                                    if let Some(tab) = guard.get_mut(aid) {
                                        tab.url = target.to_string();
                                    }
                                }
                            }
                        }
                    }

                    apply_saved_zooms(app.handle());
                    if let Ok(mut guard) = app.state::<SessionState>().0.lock() {
                        guard.path = Some(session_path);
                    }
                    initial_nav = app
                        .state::<TabsState>()
                        .0
                        .lock()
                        .ok()
                        .and_then(|guard| {
                            guard.active().and_then(|tab| {
                                if tab.url.starts_with("http://") || tab.url.starts_with("https://") {
                                    Url::parse(&tab.url).ok().map(|u| (tab.id, u))
                                } else {
                                    None
                                }
                            })
                        });
                }
            }
            let (initial_theme, initial_smooth_scroll) = app
                .state::<SettingsState>()
                .0
                .lock()
                .map(|store| {
                    let s = store.get();
                    (s.theme, s.smooth_scrolling)
                })
                .unwrap_or((settings::Theme::Dark, true));
            let window = WindowBuilder::new(app, WINDOW_LABEL)
                .title(if incognito { "Mirlum (Incognito)" } else { "Mirlum" })
                .decorations(false)
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 420.0)
                .background_color(theme_bg_color(initial_theme))
                .build()?;

            let layout = logical_layout(app.handle(), &window);
            #[allow(unused_mut)]
            let mut ui_builder = WebviewBuilder::new(UI_LABEL, WebviewUrl::App("index.html".into()))
                .background_color(theme_bg_color(initial_theme));
            #[cfg(target_os = "windows")]
            if let Some(dir) = webview2_data_dir(app.handle()) {
                ui_builder = ui_builder.data_directory(dir);
            }

            let ui_webview = window.add_child(
                ui_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(layout.ui_width, layout.ui_height),
            )?;
            #[cfg(target_os = "linux")]
            let _ = ui_webview.with_webview(move |platform| {
                let view = platform.inner();
                if let Some(settings) = webkit2gtk::WebViewExt::settings(&view) {
                    webkit2gtk::SettingsExt::set_enable_developer_extras(&settings, true);
                }
                apply_webview_smooth_scrolling(&view, initial_smooth_scroll);
                cache_native_webview(UI_LABEL.to_string(), view);
            });


            #[cfg(target_os = "linux")]
            {
                apply_window_bg(&window, initial_theme);
                context_menu::apply_theme(initial_theme);
            }
            attach_shortcuts(&window, app.handle().clone());
            attach_gtk_size_allocate(&window, app.handle().clone());

            let win = window.clone();
            let app_handle = app.handle().clone();
            let last_maximized = AtomicBool::new(window.is_maximized().unwrap_or(false));
            window.on_window_event(move |event| {
                match event {
                    WindowEvent::Resized(size) => {
                        #[cfg(not(target_os = "linux"))]
                        if size.width > 0 && size.height > 0 {
                            let logical = size.to_logical::<f64>(normalize_scale(&win));
                            sync_layout_for_size(&app_handle, &win, logical.width, logical.height);
                        }
                        #[cfg(target_os = "linux")]
                        let _ = size;
                        if let Ok(is_max) = win.is_maximized() {
                            if last_maximized.swap(is_max, std::sync::atomic::Ordering::AcqRel) != is_max {
                                let _ = app_handle.emit_to(UI_LABEL, "window-maximized", is_max);
                            }
                        }
                    }
                    WindowEvent::ScaleFactorChanged {
                        scale_factor,
                        new_inner_size,
                        ..
                    } => {
                        #[cfg(not(target_os = "linux"))]
                        {
                            let scale = if *scale_factor > 0.0 && scale_factor.is_finite() {
                                *scale_factor
                            } else {
                                1.0
                            };
                            let logical = new_inner_size.to_logical::<f64>(scale);
                            sync_layout_for_size(&app_handle, &win, logical.width, logical.height);
                        }
                        #[cfg(target_os = "linux")]
                        let _ = (scale_factor, new_inner_size);
                        if let Ok(is_max) = win.is_maximized() {
                            if last_maximized.swap(is_max, std::sync::atomic::Ordering::AcqRel) != is_max {
                                let _ = app_handle.emit_to(UI_LABEL, "window-maximized", is_max);
                            }
                        }
                    }
                    WindowEvent::CloseRequested { .. } => {
                        if !is_incognito(&app_handle) {
                            persist_session(&app_handle, true);
                            if let Ok(mut store) = app_handle.state::<LibraryState>().0.lock() {
                                store.flush_history();
                            }
                            if let Ok(mut store) = app_handle.state::<ZoomState>().0.lock() {
                                store.flush();
                            }
                        }
                    }
                    _ => {}
                }
            });

            if let Some((tab_id, target)) = initial_nav {
                let _ = create_tab_webview(app.handle(), &window, tab_id, target);
            } else if active_tab_is_blank(app.handle()) {
                let app_focus = app.handle().clone();
                #[cfg(target_os = "linux")]
                {
                    let _ = app.handle().run_on_main_thread(move || {
                        glib::timeout_add_local_once(Duration::from_millis(80), move || {
                            if active_tab_is_blank(&app_focus) {
                                focus_address(&app_focus);
                            }
                        });
                    });
                }
                #[cfg(not(target_os = "linux"))]
                {
                    focus_address(&app_focus);
                }
            }

            start_filter_sync(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_incognito_mode,
            commands::open_incognito_window,
            commands::get_window_controls_mode,
            commands::get_settings,
            commands::update_settings,
            commands::refresh_filters,
            commands::get_filter_lists_info,
            commands::clear_filter_cache,
            commands::get_custom_filters,
            commands::save_custom_filters,
            commands::get_tab_position,
            commands::set_ui_overlay,
            commands::set_customizing_toolbar,
            commands::clipboard_read_text,
            commands::clipboard_write_text,
            commands::get_downloads,
            commands::download_cancel,
            commands::download_open,
            commands::download_reveal,
            commands::downloads_clear_finished,
            commands::downloads_open_dir,
            commands::get_library_state,
            commands::get_suggestions,
            commands::bookmark_toggle,
            commands::bookmark_remove,
            commands::bookmark_rename,
            commands::bookmark_reorder,
            commands::history_list,
            commands::history_delete,
            commands::bookmark_list,
            commands::history_clear,
            commands::history_clear_today,
            commands::import_detect_browsers,
            commands::import_bookmarks_from_file,
            commands::import_bookmarks_from_browser,
            commands::export_bookmarks_html,
            commands::import_cookies_from_file,
            commands::get_tabs_state,
            commands::tab_create,
            commands::tab_switch,
            commands::tab_cycle,
            commands::tab_select_index,
            commands::zoom_adjust,
            commands::tab_set_zoom,
            commands::tab_reset_zoom,
            commands::find_in_page,
            commands::find_next,
            commands::find_previous,
            commands::find_finish,
            commands::toggle_devtools,
            commands::stop_loading,
            commands::folder_create,
            commands::folder_rename,
            commands::folder_toggle,
            commands::folder_delete,
            commands::folder_delete_dialog,
            commands::show_folder_popup,
            commands::show_context_menu,
            commands::close_folder_popup,
            commands::show_suggestions_popup,
            commands::hide_suggestions_popup,
            commands::show_downloads_popup,
            commands::hide_downloads_popup,
            commands::show_history_popup,
            commands::hide_history_popup,
            commands::show_zoom_popup,
            commands::hide_zoom_popup,
            commands::show_bookmarks_overflow_popup,
            commands::hide_bookmarks_overflow_popup,
            commands::set_bookmarks_overflow_drop_hint,
            commands::tab_move_to_folder,
            commands::shortcut_add,
            commands::shortcut_update,
            commands::shortcut_remove,
            commands::tab_toggle_pin,
            commands::tab_duplicate,
            commands::tab_reopen_closed,
            commands::tab_unload,
            commands::tab_remove,
            commands::tab_close,
            commands::navigate,
            commands::go_back,
            commands::go_forward,
            commands::reload,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::{is_blank_url, resolve_target_url, InitialNavGate};
    use crate::settings::SearchEngine;
    use tauri::Url;

    #[test]
    fn resolves_search_queries_with_selected_engine() {
        let ddg = resolve_target_url("rust lang", SearchEngine::DuckDuckGo).unwrap();
        assert_eq!(ddg.host_str(), Some("duckduckgo.com"));
        let brave = resolve_target_url("rust lang", SearchEngine::Brave).unwrap();
        assert_eq!(brave.host_str(), Some("search.brave.com"));
        let domain = resolve_target_url("example.com", SearchEngine::Google).unwrap();
        assert_eq!(domain.as_str(), "https://example.com/");
    }

    #[test]
    fn detects_blank_urls() {
        assert!(is_blank_url(""));
        assert!(is_blank_url("  about:blank  "));
        assert!(is_blank_url("ABOUT:BLANK"));
        assert!(!is_blank_url("https://example.com/"));
    }

    #[test]
    fn defers_initial_navigation_until_released_once() {
        let mut gate = InitialNavGate::default();
        let first = Url::parse("https://first.example/").unwrap();
        let second = Url::parse("https://second.example/").unwrap();

        assert!(gate.queue_or_update(1, first));
        assert!(gate.queue_or_update(1, second.clone()));
        assert_eq!(gate.release(), Some((1, second)));
        assert_eq!(gate.release(), None);
        assert!(!gate.queue_or_update(1, Url::parse("https://third.example/").unwrap()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matches_browser_shortcuts_with_lock_masks() {
        use super::{match_shortcut, ShortcutAction};
        use gdk::keys::constants as keys;
        use gdk::ModifierType;

        let ctrl_num = ModifierType::CONTROL_MASK | ModifierType::MOD2_MASK;
        assert_eq!(match_shortcut(keys::t, ctrl_num), Some(ShortcutAction::NewTab));
        assert_eq!(
            match_shortcut(keys::Cyrillic_ie, ctrl_num),
            Some(ShortcutAction::NewTab)
        );
        assert_eq!(match_shortcut(keys::w, ctrl_num), Some(ShortcutAction::CloseTab));
        assert_eq!(match_shortcut(keys::l, ctrl_num), Some(ShortcutAction::FocusAddress));
        assert_eq!(match_shortcut(keys::f, ctrl_num), Some(ShortcutAction::Find));
        assert_eq!(match_shortcut(keys::comma, ctrl_num), Some(ShortcutAction::OpenSettings));
        assert_eq!(match_shortcut(keys::Cyrillic_a, ctrl_num), Some(ShortcutAction::Find));
        assert_eq!(match_shortcut(keys::Cyrillic_A, ctrl_num), Some(ShortcutAction::Find));
        assert_eq!(match_shortcut(keys::r, ctrl_num), Some(ShortcutAction::Reload));
        assert_eq!(match_shortcut(keys::Tab, ctrl_num), Some(ShortcutAction::CycleTab(true)));
        assert_eq!(
            match_shortcut(keys::ISO_Left_Tab, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::CycleTab(false))
        );
        assert_eq!(
            match_shortcut(keys::Tab, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::CycleTab(false))
        );
        assert_eq!(match_shortcut(keys::F5, ModifierType::MOD2_MASK), Some(ShortcutAction::Reload));
        assert_eq!(match_shortcut(keys::Left, ModifierType::MOD1_MASK), Some(ShortcutAction::GoBack));
        assert_eq!(
            match_shortcut(keys::Right, ModifierType::MOD1_MASK),
            Some(ShortcutAction::GoForward)
        );
        assert_eq!(match_shortcut(keys::_1, ctrl_num), Some(ShortcutAction::SelectTab(0)));
        assert_eq!(match_shortcut(keys::_9, ctrl_num), Some(ShortcutAction::SelectTab(8)));
        assert_eq!(match_shortcut(keys::equal, ctrl_num), Some(ShortcutAction::ZoomIn));
        assert_eq!(
            match_shortcut(keys::plus, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ZoomIn)
        );
        assert_eq!(match_shortcut(keys::minus, ctrl_num), Some(ShortcutAction::ZoomOut));
        assert_eq!(match_shortcut(keys::_0, ctrl_num), Some(ShortcutAction::ZoomReset));
        assert_eq!(
            match_shortcut(keys::b, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ToggleBookmarksBar)
        );
        assert_eq!(
            match_shortcut(keys::Cyrillic_i, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ToggleBookmarksBar)
        );
        assert_eq!(match_shortcut(keys::s, ctrl_num), Some(ShortcutAction::ToggleSidebar));
        assert_eq!(match_shortcut(keys::Cyrillic_yeru, ctrl_num), Some(ShortcutAction::ToggleSidebar));
        assert_eq!(
            match_shortcut(keys::N, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::NewIncognitoWindow)
        );
        assert_eq!(
            match_shortcut(keys::Cyrillic_te, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::NewIncognitoWindow)
        );
        assert_eq!(match_shortcut(keys::Escape, ModifierType::empty()), Some(ShortcutAction::Escape));
        assert_eq!(
            match_shortcut(keys::T, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ReopenClosed)
        );
        assert_eq!(
            match_shortcut(keys::I, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ToggleDevTools)
        );
        assert_eq!(
            match_shortcut(keys::Cyrillic_sha, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ToggleDevTools)
        );
        assert_eq!(match_shortcut(keys::F12, ModifierType::MOD2_MASK), Some(ShortcutAction::ToggleDevTools));
        assert_eq!(match_shortcut(keys::t, ModifierType::empty()), None);
    }

    #[test]
    fn clamps_and_steps_zoom_levels() {
        use super::{clamp_zoom, step_zoom, ZOOM_MAX, ZOOM_MIN};

        assert_eq!(clamp_zoom(0.1), ZOOM_MIN);
        assert_eq!(clamp_zoom(10.0), ZOOM_MAX);
        assert_eq!(clamp_zoom(f64::NAN), 1.0);
        assert_eq!(clamp_zoom(1.25), 1.25);

        assert_eq!(step_zoom(1.0, 1), 1.1);
        assert_eq!(step_zoom(1.1, 1), 1.25);
        assert_eq!(step_zoom(1.0, -1), 0.9);
        assert_eq!(step_zoom(0.9, -1), 0.8);
        assert_eq!(step_zoom(1.75, 0), 1.0);
        assert_eq!(step_zoom(3.0, 1), 3.0);
        assert_eq!(step_zoom(3.5, 1), 3.5);
        assert_eq!(step_zoom(0.5, -1), 0.5);
        assert_eq!(step_zoom(0.3, -1), 0.3);
        assert_eq!(step_zoom(1.05, 1), 1.1);
        assert_eq!(step_zoom(1.05, -1), 1.0);
    }

    #[test]
    fn detects_cancelled_load_messages() {
        use super::is_cancelled_load_message;

        assert!(is_cancelled_load_message("Operation was cancelled"));
        assert!(is_cancelled_load_message("Load request cancelled"));
        assert!(is_cancelled_load_message("Frame load was interrupted by policy change"));
        assert!(!is_cancelled_load_message("Could not resolve host"));
        assert!(!is_cancelled_load_message("TLS certificate error"));
    }

    #[test]
    fn escapes_and_themes_load_error_html() {
        use super::{build_load_error_html, html_escape};
        use crate::settings::{Language, Theme};

        assert_eq!(
            html_escape("https://a.test/?x=1&y=<script>\"'"),
            "https://a.test/?x=1&amp;y=&lt;script&gt;&quot;&#39;"
        );

        let dark = build_load_error_html(
            "https://duckduckgo.com/?q=<b>wiki</b>",
            "Could not resolve host",
            Theme::Dark,
            Language::Ru,
        );
        assert!(dark.contains("background:#0f0f0f"));
        assert!(dark.contains("color:#e8e8e8"));
        assert!(dark.contains("Не удалось загрузить страницу"));
        assert!(dark.contains("https://duckduckgo.com/?q=&lt;b&gt;wiki&lt;/b&gt;"));
        assert!(dark.contains("class=\"btn\""));

        let light = build_load_error_html(
            "javascript:alert(1)",
            "",
            Theme::Light,
            Language::En,
        );
        assert!(light.contains("background:#eeeeec"));
        assert!(light.contains("color:#1b1b1b"));
        assert!(!light.contains("href=\"javascript:"));
    }

    #[test]
    fn detects_incognito_cli_flags() {
        use super::has_incognito_flag;

        assert!(!has_incognito_flag(Vec::<&str>::new()));
        assert!(!has_incognito_flag(["--foo", "https://example.com"]));
        assert!(has_incognito_flag(["--incognito"]));
        assert!(has_incognito_flag(["--private"]));
    }
}
