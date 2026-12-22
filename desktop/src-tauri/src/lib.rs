pub mod adblock;
pub mod content_blocker;
pub mod downloads;
pub mod filter_lists;
pub mod settings;
pub mod storage;
pub mod tabs;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::webview::{Color, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Url, Webview, WebviewUrl, Window,
    WindowEvent,
};

const WINDOW_LABEL: &str = "main";
const UI_LABEL: &str = "ui";
const TAB_BAR_HEIGHT: f64 = 36.0;
const TOOLBAR_HEIGHT: f64 = 44.0;
const CHROME_TOP_HEIGHT: f64 = TAB_BAR_HEIGHT + TOOLBAR_HEIGHT;
const SIDEBAR_WIDTH: f64 = 228.0;
const ZOOM_MIN: f64 = 0.3;
const ZOOM_MAX: f64 = 3.0;
const ZOOM_STEP: f64 = 0.1;
const BG_COLOR: Color = Color(0x0F, 0x0F, 0x0F, 0xFF);
const INITIAL_NAV_TIMEOUT: Duration = Duration::from_secs(8);
const MANIFEST_FILE: &str = "manifest.tsv";

#[derive(Default)]
struct InitialNavGate {
    pending: Option<(u64, Url)>,
    released: bool,
}

impl InitialNavGate {
    fn queue_or_update(&mut self, tab_id: u64, url: Url) -> bool {
        if self.released {
            return false;
        }
        self.pending = Some((tab_id, url));
        true
    }

    fn release(&mut self) -> Option<(u64, Url)> {
        if self.released {
            return None;
        }
        self.released = true;
        self.pending.take()
    }

    fn clear_if_tab(&mut self, tab_id: u64) {
        if let Some((pending_id, _)) = &self.pending {
            if *pending_id == tab_id {
                self.pending = None;
            }
        }
    }
}

#[derive(Default)]
struct FilterInner {
    specs: Vec<content_blocker::FilterSpec>,
    pending_manifest: HashMap<String, filter_lists::ManifestEntry>,
    cache_scanned: bool,
    gate: InitialNavGate,
}

#[derive(Default)]
struct FilterState(Mutex<FilterInner>);

#[derive(Default)]
struct TabsState(Mutex<tabs::TabStore>);

#[derive(Default)]
struct SettingsState(Mutex<settings::SettingsStore>);

#[derive(Default)]
struct LibraryState(Mutex<storage::LibraryStore>);

#[derive(Default)]
struct UiOverlay(Mutex<f64>);

#[derive(Default)]
struct FilterSyncBusy(AtomicBool);

const SESSION_FILE: &str = "session.json";
const FOLDERS_FILE: &str = "folders.json";
const SESSION_THROTTLE: Duration = Duration::from_secs(1);

#[derive(Default)]
struct SessionInner {
    path: Option<PathBuf>,
    last_saved: Option<Instant>,
}

#[derive(Default)]
struct SessionState(Mutex<SessionInner>);

#[derive(Default)]
struct DownloadsState(Mutex<downloads::DownloadStore>);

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
}

fn normalize_internal_url(raw: &str) -> Option<&'static str> {
    match raw.trim().trim_end_matches('/').to_ascii_lowercase().as_str() {
        "mirlum://history" => Some("mirlum://history"),
        "mirlum://bookmarks" => Some("mirlum://bookmarks"),
        "mirlum://settings" => Some("mirlum://settings"),
        "mirlum://downloads" => Some("mirlum://downloads"),
        _ => None,
    }
}

fn is_internal_url(url: &str) -> bool {
    normalize_internal_url(url).is_some()
}

fn internal_tab_title(url: &str) -> &'static str {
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

fn persist_session(app: &AppHandle, force: bool) {
    let path = {
        let state = app.state::<SessionState>();
        let Ok(mut guard) = state.0.lock() else {
            return;
        };
        let Some(path) = guard.path.clone() else {
            return;
        };
        if !force {
            if let Some(last) = guard.last_saved {
                if last.elapsed() < SESSION_THROTTLE {
                    return;
                }
            }
        }
        guard.last_saved = Some(Instant::now());
        path
    };
    if let Ok(store) = app.state::<TabsState>().0.lock() {
        if let Err(err) = store.save_session(&path) {
            eprintln!("session write error: {err}");
        }
    }
}

fn is_blank_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.is_empty() || trimmed.eq_ignore_ascii_case("about:blank")
}

fn active_tab_is_internal(app: &AppHandle) -> bool {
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

fn resolve_target_url(raw: &str, engine: settings::SearchEngine) -> Option<Url> {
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    ui_width: f64,
    ui_height: f64,
    content_x: f64,
    content_y: f64,
    content_width: f64,
    content_height: f64,
}

fn compute_layout(
    width: f64,
    height: f64,
    position: settings::TabPosition,
    overlay: f64,
    full_ui: bool,
) -> Layout {
    let width = width.max(1.0);
    if full_ui {
        let height = height.max(TOOLBAR_HEIGHT);
        return Layout {
            ui_width: width,
            ui_height: height,
            content_x: 0.0,
            content_y: height,
            content_width: 0.0,
            content_height: 0.0,
        };
    }
    let overlay = overlay.max(0.0);
    match position {
        settings::TabPosition::Top => {
            let height = height.max(CHROME_TOP_HEIGHT);
            let ui_height = (CHROME_TOP_HEIGHT + overlay).min(height);
            Layout {
                ui_width: width,
                ui_height,
                content_x: 0.0,
                content_y: ui_height,
                content_width: width,
                content_height: (height - ui_height).max(0.0),
            }
        }
        settings::TabPosition::Left => {
            let height = height.max(TOOLBAR_HEIGHT);
            let sidebar = SIDEBAR_WIDTH.min(width);
            let content_y = (TOOLBAR_HEIGHT + overlay).min(height);
            Layout {
                ui_width: width,
                ui_height: height,
                content_x: sidebar,
                content_y,
                content_width: (width - sidebar).max(0.0),
                content_height: (height - content_y).max(0.0),
            }
        }
    }
}

fn tab_position(app: &AppHandle) -> settings::TabPosition {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get().tab_position)
        .unwrap_or_default()
}

fn search_engine(app: &AppHandle) -> settings::SearchEngine {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get().search_engine)
        .unwrap_or_default()
}

fn adblock_enabled(app: &AppHandle) -> bool {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get().adblock_enabled)
        .unwrap_or(true)
}

fn filter_dirs(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let cache_root = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    Ok((
        cache_root.join("filter-lists"),
        cache_root.join("content-filters"),
    ))
}

fn emit_filter_status(app: &AppHandle, busy: bool, message: impl Into<String>) {
    let _ = app.emit_to(
        UI_LABEL,
        "filters-status",
        FilterStatus {
            busy,
            message: message.into(),
        },
    );
}

fn overlay_height(app: &AppHandle) -> f64 {
    app.state::<UiOverlay>()
        .0
        .lock()
        .map(|guard| *guard)
        .unwrap_or(0.0)
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum GtkSyncResult {
    NotFixed,
    Unchanged,
    Updated,
}

#[cfg(target_os = "linux")]
thread_local! {
    static NATIVE_WEBVIEWS: std::cell::RefCell<HashMap<String, webkit2gtk::WebView>> = Default::default();
    static LAST_BOUNDS: std::cell::RefCell<HashMap<String, (i32, i32, i32, i32)>> = Default::default();
    static IN_SIZE_ALLOCATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(target_os = "linux")]
fn apply_widget_dark_bg(widget: &impl gtk::prelude::IsA<gtk::Widget>) {
    use gtk::prelude::{CssProviderExt, StyleContextExt, WidgetExt};
    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(b"* { background-color: #0f0f0f; background-image: none; }");
    widget
        .style_context()
        .add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}

#[cfg(target_os = "linux")]
fn apply_window_dark_bg(window: &Window) {
    use gtk::prelude::{Cast, ContainerExt};
    if let Ok(gtk_win) = window.gtk_window() {
        apply_widget_dark_bg(&gtk_win);
    }
    if let Ok(vbox) = window.default_vbox() {
        apply_widget_dark_bg(&vbox);
        for child in vbox.children() {
            if let Ok(fixed) = child.downcast::<gtk::Fixed>() {
                apply_widget_dark_bg(&fixed);
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn cache_native_webview(label: String, view: webkit2gtk::WebView) {
    use gtk::prelude::{Cast, WidgetExt};
    if let Some(parent) = view.parent() {
        if let Ok(fixed) = parent.downcast::<gtk::Fixed>() {
            apply_widget_dark_bg(&fixed);
        }
    }
    LAST_BOUNDS.with(|bounds| {
        bounds.borrow_mut().remove(&label);
    });
    NATIVE_WEBVIEWS.with(|cache| {
        cache.borrow_mut().insert(label, view);
    });
}

#[cfg(target_os = "linux")]
fn remove_native_webview(label: &str) {
    NATIVE_WEBVIEWS.with(|cache| {
        cache.borrow_mut().remove(label);
    });
    LAST_BOUNDS.with(|bounds| {
        bounds.borrow_mut().remove(label);
    });
}

#[cfg(not(target_os = "linux"))]
fn remove_native_webview(_label: &str) {}

#[cfg(target_os = "linux")]
fn sync_gtk_fixed_bounds(label: &str, x: f64, y: f64, width: f64, height: f64) -> GtkSyncResult {
    if !glib::MainContext::default().is_owner() {
        return GtkSyncResult::NotFixed;
    }
    let ix = x.max(0.0).round() as i32;
    let iy = y.max(0.0).round() as i32;
    let iw = width.max(0.0).round() as i32;
    let ih = height.max(0.0).round() as i32;
    let maybe_view = NATIVE_WEBVIEWS.with(|cache| cache.borrow().get(label).cloned());
    let Some(wv) = maybe_view else {
        return GtkSyncResult::NotFixed;
    };
    use gtk::prelude::{Cast, FixedExt, WidgetExt};
    let Some(parent) = wv.parent() else {
        return GtkSyncResult::NotFixed;
    };
    let Ok(fixed) = parent.downcast::<gtk::Fixed>() else {
        return GtkSyncResult::NotFixed;
    };
    let fa = fixed.allocation();
    let target = (ix, iy, iw, ih);
    let alloc_x = fa.x() + ix;
    let alloc_y = fa.y() + iy;
    let cur = wv.allocation();
    let unchanged = LAST_BOUNDS.with(|bounds| bounds.borrow().get(label).copied() == Some(target))
        && cur.x() == alloc_x
        && cur.y() == alloc_y
        && cur.width() == iw
        && cur.height() == ih;
    if unchanged {
        return GtkSyncResult::Unchanged;
    }
    LAST_BOUNDS.with(|bounds| {
        bounds.borrow_mut().insert(label.to_string(), target);
    });
    wv.set_size_request(iw, ih);
    fixed.move_(&wv, ix, iy);
    wv.size_allocate(&gtk::Allocation::new(alloc_x, alloc_y, iw, ih));
    GtkSyncResult::Updated
}

#[cfg(target_os = "linux")]
fn attach_gtk_size_allocate(window: &Window, app: AppHandle) {
    use gtk::prelude::WidgetExt;

    let Ok(vbox) = window.default_vbox() else {
        return;
    };
    vbox.connect_size_allocate(move |_widget, alloc| {
        if IN_SIZE_ALLOCATE.with(|flag| flag.replace(true)) {
            return;
        }
        let width = alloc.width().max(0) as f64;
        let height = alloc.height().max(0) as f64;
        if width >= 1.0 && height >= 1.0 {
            let maybe_state = (|| {
                let settings_state = app.state::<SettingsState>();
                let position = settings_state.0.try_lock().ok()?.get().tab_position;
                let overlay_state = app.state::<UiOverlay>();
                let overlay = *overlay_state.0.try_lock().ok()?;
                let tabs_state = app.state::<TabsState>();
                let tabs_guard = tabs_state.0.try_lock().ok()?;
                let active_id = tabs_guard.active_id();
                let full_ui = tabs_guard
                    .active()
                    .map(|tab| is_internal_url(&tab.url) || is_blank_url(&tab.url))
                    .unwrap_or(false);
                Some((position, overlay, active_id, full_ui))
            })();
            if let Some((position, overlay, active_id, full_ui)) = maybe_state {
                let layout = compute_layout(width, height, position, overlay, full_ui);
                let _ = sync_gtk_fixed_bounds(
                    UI_LABEL,
                    0.0,
                    0.0,
                    layout.ui_width,
                    layout.ui_height,
                );
                if !full_ui {
                    let label = tabs::TabStore::webview_label(active_id);
                    let _ = sync_gtk_fixed_bounds(
                        &label,
                        layout.content_x,
                        layout.content_y,
                        layout.content_width,
                        layout.content_height,
                    );
                }
            }
        }
        IN_SIZE_ALLOCATE.with(|flag| flag.set(false));
    });
}

#[cfg(not(target_os = "linux"))]
fn attach_gtk_size_allocate(_window: &Window, _app: AppHandle) {}

fn apply_webview_bounds(webview: &Webview, label: &str, x: f64, y: f64, width: f64, height: f64) {
    let x = x.max(0.0);
    let y = y.max(0.0);
    let width = width.max(0.0);
    let height = height.max(0.0);
    #[cfg(target_os = "linux")]
    if sync_gtk_fixed_bounds(label, x, y, width, height) == GtkSyncResult::Unchanged {
        return;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = label;
    let _ = webview.set_bounds(tauri::Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(width, height).into(),
    });
}

fn normalize_scale(window: &Window) -> f64 {
    let scale = window.scale_factor().unwrap_or(1.0);
    if scale > 0.0 && scale.is_finite() {
        scale
    } else {
        1.0
    }
}

fn logical_layout(app: &AppHandle, window: &Window) -> Layout {
    let size = window
        .inner_size()
        .unwrap_or_default()
        .to_logical::<f64>(normalize_scale(window));
    compute_layout(
        size.width,
        size.height,
        tab_position(app),
        overlay_height(app),
        active_tab_is_internal(app),
    )
}

fn sync_tab_bounds(app: &AppHandle, window: &Window, webview: &Webview) {
    let layout = logical_layout(app, window);
    apply_webview_bounds(
        webview,
        webview.label(),
        layout.content_x,
        layout.content_y,
        layout.content_width,
        layout.content_height,
    );
}

fn sync_layout_for_size(app: &AppHandle, window: &Window, width: f64, height: f64) {
    let full_ui = active_tab_is_internal(app);
    let layout = compute_layout(width, height, tab_position(app), overlay_height(app), full_ui);
    if let Some(ui) = window.get_webview(UI_LABEL) {
        apply_webview_bounds(&ui, UI_LABEL, 0.0, 0.0, layout.ui_width, layout.ui_height);
    }
    if full_ui {
        hide_all_tabs(app, window);
        return;
    }
    let active_id = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.active_id());
    if let Some(id) = active_id {
        let label = tabs::TabStore::webview_label(id);
        if let Some(content) = window.get_webview(&label) {
            apply_webview_bounds(
                &content,
                &label,
                layout.content_x,
                layout.content_y,
                layout.content_width,
                layout.content_height,
            );
        }
    }
}

fn sync_layout(app: &AppHandle, window: &Window) {
    let size = window
        .inner_size()
        .unwrap_or_default()
        .to_logical::<f64>(normalize_scale(window));
    sync_layout_for_size(app, window, size.width, size.height);
}

fn emit_downloads_snapshot(app: &AppHandle) {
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

fn downloads_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Ok(dir) = app.path().download_dir() {
        return Ok(dir);
    }
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("downloads"))
}

#[cfg(target_os = "linux")]
thread_local! {
    static HOOKED_CONTEXTS: std::cell::RefCell<std::collections::HashSet<usize>> = Default::default();
    static ACTIVE_DOWNLOADS: std::cell::RefCell<HashMap<u64, webkit2gtk::Download>> = Default::default();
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
    if context.favicon_database_directory().is_none() {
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

fn emit_library_snapshot(app: &AppHandle) {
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

fn emit_tabs_snapshot(app: &AppHandle) {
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
        });
    let _ = app.emit_to(UI_LABEL, "tabs-state", snapshot);
    if let Some(nav) = active_nav {
        let _ = app.emit_to(UI_LABEL, "nav-state", nav);
    }
    persist_session(app, false);
}

fn record_finished_visit(app: &AppHandle, url: &str, title: &str) {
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

fn update_tab_nav(app: &AppHandle, tab_id: u64, url: String, loading: bool) {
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
            if let Ok(mut store) = app_handle.state::<TabsState>().0.lock() {
                if let Some(tab) = store.get_mut(tab_id) {
                    tab.url = next_url.clone();
                    tab.loading = loading;
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
                    visit_title = tab.title.clone();
                }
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
            tab.url = url.clone();
            tab.loading = loading;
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
    let changed = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| store.update_title(&current_url, &title))
        .unwrap_or(false);
    if changed {
        emit_library_snapshot(app);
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

fn is_initial_nav_released(app: &AppHandle) -> bool {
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

fn release_initial_navigation(app: &AppHandle, reason: &str) {
    let pending = app
        .state::<FilterState>()
        .0
        .lock()
        .ok()
        .and_then(|mut guard| guard.gate.release());
    let Some((tab_id, target)) = pending else {
        return;
    };
    eprintln!("adblock initial navigation released ({reason}): {target}");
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

fn default_filter_spec() -> Vec<content_blocker::FilterSpec> {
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

fn attach_to_all_tabs(
    app: &AppHandle,
    filter_dir: &Path,
    specs: &[content_blocker::FilterSpec],
    pending_manifest: HashMap<String, filter_lists::ManifestEntry>,
    release_tab_id: Option<u64>,
) {
    let ids = existing_tab_ids(app);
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
        if adblock_enabled(app) {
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

fn apply_filter_lists(app: &AppHandle, filter_dir: &Path, lists: &[filter_lists::FilterList]) {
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
                    eprintln!(
                        "adblock reusing cached {}: {} chunk(s)",
                        list.name, entry.chunk_count
                    );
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
                let total_bytes: usize = chunks.iter().map(String::len).sum();
                let chunk_count = chunks.len();
                eprintln!(
                    "adblock compiled {}: {total_rules} rules, {ignore_rules} ignore-previous-rules, {chunk_count} chunk(s) ({total_bytes} bytes)",
                    list.name
                );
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

fn start_filter_sync(app: AppHandle) {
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

fn show_only_active_tab(app: &AppHandle, window: &Window, active_id: u64) {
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
            sync_tab_bounds(app, window, &webview);
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
    }
}

fn hide_all_tabs(app: &AppHandle, window: &Window) {
    for id in existing_tab_ids(app) {
        let label = tabs::TabStore::webview_label(id);
        if let Some(webview) = window.get_webview(&label) {
            let _ = webview.hide();
        }
    }
}

fn create_tab_webview(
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

    let builder = WebviewBuilder::new(label.clone(), WebviewUrl::External(blank))
        .background_color(BG_COLOR)
        .on_navigation(move |next_url| {
            let next = next_url.as_str();
            if next == "about:blank" {
                return true;
            }
            if adblock_enabled(&nav_app) && adblock::should_block(next, next, "document", "GET") {
                eprintln!("adblock blocked: {next}");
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
            update_tab_nav(&nav_app, tab_id, next_url.to_string(), true);
            true
        })
        .on_page_load(move |_wv, payload| {
            let url_str = payload.url().to_string();
            if url_str == "about:blank" {
                return;
            }
            let loading = matches!(payload.event(), PageLoadEvent::Started);
            update_tab_nav(&load_app, tab_id, url_str, loading);
        })
        .on_document_title_changed(move |_wv, title| {
            update_tab_title(&title_app, tab_id, title);
        });

    hide_all_tabs(app, window);

    let content_webview = window
        .add_child(
            builder,
            LogicalPosition::new(layout.content_x, layout.content_y),
            LogicalSize::new(layout.content_width, layout.content_height),
        )
        .map_err(|e| e.to_string())?;

    #[cfg(target_os = "linux")]
    {
        let create_app = app.clone();
        let cache_label = label.clone();
        let _ = content_webview.with_webview(move |platform| {
            use webkit2gtk::{URIRequestExt, WebViewExt};
            let view = platform.inner();
            cache_native_webview(cache_label, view.clone());
            let app_for_create = create_app.clone();
            use gtk::prelude::WidgetExt;
            use webkit2gtk::{FaviconDatabaseExt, HitTestResultExt, WebContextExt};
            if let Some(context) = view.context() {
                hook_context_downloads(app_for_create.clone(), &context);
            }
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
                            let _ = tab_create(next_app, Some(target_uri), None);
                        });
                    }
                }
                None
            });
        });
    }

    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            tab.has_webview = true;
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
            if let Ok(cache_dir) = app.path().app_cache_dir() {
                let filter_dir = cache_dir.join("content-filters");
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
        if let Ok(cache_dir) = app.path().app_cache_dir() {
            let filter_dir = cache_dir.join("content-filters");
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

fn active_tab_id(app: &AppHandle) -> Option<u64> {
    app.state::<TabsState>()
        .0
        .lock()
        .ok()
        .map(|store| store.active_id())
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Result<settings::AppSettings, String> {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    patch: settings::SettingsPatch,
) -> Result<settings::AppSettings, String> {
    let pos_changed = patch.tab_position.is_some();
    let adblock_changed = patch.adblock_enabled.is_some();
    let next = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|mut store| store.update(patch))
        .map_err(|e| e.to_string())?;
    if pos_changed {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        let _ = app.emit_to(UI_LABEL, "tab-position", next.tab_position);
    }
    if adblock_changed {
        if let Ok((_, filter_dir)) = filter_dirs(&app) {
            let specs = app
                .state::<FilterState>()
                .0
                .lock()
                .map(|g| g.specs.clone())
                .unwrap_or_default();
            attach_to_all_tabs(&app, &filter_dir, &specs, HashMap::new(), None);
        }
    }
    let _ = app.emit_to(UI_LABEL, "settings-state", next.clone());
    Ok(next)
}

#[tauri::command]
fn set_search_engine(
    app: AppHandle,
    engine: settings::SearchEngine,
) -> Result<settings::AppSettings, String> {
    update_settings(
        app,
        settings::SettingsPatch {
            search_engine: Some(engine),
            ..Default::default()
        },
    )
}

#[tauri::command]
fn refresh_filters(app: AppHandle) -> Result<(), String> {
    if app
        .state::<FilterSyncBusy>()
        .0
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        emit_filter_status(&app, true, "Already refreshing...");
        return Ok(());
    }
    let (lists_dir, filter_dir) = match filter_dirs(&app) {
        Ok(dirs) => dirs,
        Err(err) => {
            app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
            return Err(err);
        }
    };
    emit_filter_status(&app, true, "Refreshing filter lists...");
    std::thread::spawn(move || {
        match filter_lists::refresh_cache_force(&lists_dir, true) {
            Ok(updated) => {
                let count = updated.len();
                apply_filter_lists(&app, &filter_dir, &updated);
                emit_filter_status(&app, false, format!("Updated ({count} lists)"));
            }
            Err(err) => emit_filter_status(&app, false, format!("Refresh failed: {err}")),
        }
        app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
    });
    Ok(())
}

#[tauri::command]
fn get_custom_filters(app: AppHandle) -> Result<String, String> {
    let (lists_dir, _) = filter_dirs(&app)?;
    Ok(filter_lists::read_custom_list(&lists_dir))
}

#[tauri::command]
fn get_filter_lists_info(app: AppHandle) -> Result<Vec<filter_lists::FilterListInfo>, String> {
    let (lists_dir, _) = filter_dirs(&app)?;
    Ok(filter_lists::list_cached_info(&lists_dir))
}

#[tauri::command]
fn clear_filter_cache(app: AppHandle) -> Result<(), String> {
    let (lists_dir, filter_dir) = filter_dirs(&app)?;
    let removed = filter_lists::clear_downloaded_cache(&lists_dir)?;
    let manifest = filter_dir.join(MANIFEST_FILE);
    if manifest.exists() {
        let _ = std::fs::remove_file(&manifest);
    }
    let cached = filter_lists::read_cached(&lists_dir);
    if !cached.is_empty() {
        apply_filter_lists(&app, &filter_dir, &cached);
    } else {
        let defaults = default_filter_spec();
        if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
            guard.specs = defaults.clone();
            guard.pending_manifest.clear();
        }
        attach_to_all_tabs(&app, &filter_dir, &defaults, HashMap::new(), None);
    }
    emit_filter_status(&app, false, format!("Cleared cache ({removed} lists)"));
    Ok(())
}

#[tauri::command]
fn save_custom_filters(app: AppHandle, content: String) -> Result<(), String> {
    if app
        .state::<FilterSyncBusy>()
        .0
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        emit_filter_status(&app, true, "Filter sync busy, try again...");
        return Ok(());
    }
    let (lists_dir, filter_dir) = match filter_dirs(&app) {
        Ok(dirs) => dirs,
        Err(err) => {
            app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
            return Err(err);
        }
    };
    if let Err(err) = filter_lists::write_custom_list(&lists_dir, &content) {
        app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
        return Err(err);
    }
    emit_filter_status(&app, true, "Applying custom rules...");
    std::thread::spawn(move || {
        let cached = filter_lists::read_cached(&lists_dir);
        if !cached.is_empty() {
            apply_filter_lists(&app, &filter_dir, &cached);
        } else {
            let defaults = default_filter_spec();
            if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
                guard.specs = defaults.clone();
                guard.pending_manifest.clear();
            }
            attach_to_all_tabs(&app, &filter_dir, &defaults, HashMap::new(), None);
        }
        emit_filter_status(&app, false, "Custom rules saved and applied");
        app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
    });
    Ok(())
}

#[tauri::command]
fn get_tab_position(app: AppHandle) -> Result<settings::TabPosition, String> {
    Ok(tab_position(&app))
}

#[tauri::command]
fn set_tab_position(
    app: AppHandle,
    position: settings::TabPosition,
) -> Result<settings::TabPosition, String> {
    let updated = update_settings(
        app,
        settings::SettingsPatch {
            tab_position: Some(position),
            ..Default::default()
        },
    )?;
    Ok(updated.tab_position)
}

#[tauri::command]
fn set_ui_overlay(app: AppHandle, height: f64) -> Result<(), String> {
    if let Ok(mut guard) = app.state::<UiOverlay>().0.lock() {
        *guard = height.max(0.0);
    }
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        sync_layout(&app, &window);
    }
    Ok(())
}

#[tauri::command]
fn get_downloads(app: AppHandle) -> Result<Vec<downloads::DownloadItem>, String> {
    app.state::<DownloadsState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn download_cancel(app: AppHandle, id: u64) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let _ = app.run_on_main_thread(move || {
            use webkit2gtk::DownloadExt;
            if let Some(dl) = ACTIVE_DOWNLOADS.with(|map| map.borrow().get(&id).cloned()) {
                dl.cancel();
            }
        });
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, id);
    }
    Ok(())
}

#[tauri::command]
fn downloads_open_dir(app: AppHandle) -> Result<(), String> {
    let dir = downloads_dir(&app)?;
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_library_state(app: AppHandle) -> Result<storage::LibrarySnapshot, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_suggestions(app: AppHandle, query: String) -> Result<Vec<storage::Suggestion>, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.suggest(&query, 6))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn bookmark_toggle(
    app: AppHandle,
    url: String,
    title: String,
) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.toggle_bookmark(&url, &title);
            store.snapshot()
        })
        .map_err(|e| e.to_string())?;
    let _ = app.emit_to(UI_LABEL, "library-state", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
fn bookmark_remove(app: AppHandle, url: String) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.remove_bookmark(&url);
            store.snapshot()
        })
        .map_err(|e| e.to_string())?;
    let _ = app.emit_to(UI_LABEL, "library-state", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
fn history_list(
    app: AppHandle,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<storage::HistoryEntry>, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.list_history(query.as_deref().unwrap_or(""), limit.unwrap_or(0)))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn history_delete(app: AppHandle, url: String) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.delete_history(&url);
            store.snapshot()
        })
        .map_err(|e| e.to_string())?;
    let _ = app.emit_to(UI_LABEL, "library-state", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
fn bookmark_list(app: AppHandle) -> Result<Vec<storage::BookmarkEntry>, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.list_bookmarks())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn history_clear(app: AppHandle) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.clear_history();
            store.snapshot()
        })
        .map_err(|e| e.to_string())?;
    let _ = app.emit_to(UI_LABEL, "library-state", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
fn get_tabs_state(app: AppHandle) -> Result<tabs::TabsSnapshot, String> {
    app.state::<TabsState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn tab_create(app: AppHandle, url: Option<String>, folder_id: Option<u64>) -> Result<u64, String> {
    let window = app
        .get_window(WINDOW_LABEL)
        .ok_or_else(|| "window not found".to_string())?;
    hide_all_tabs(&app, &window);

    let new_id = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.create_in_folder(String::new(), folder_id).id)
        .map_err(|e| e.to_string())?;
    let has_url = url.as_deref().map(|raw| !raw.trim().is_empty()).unwrap_or(false);
    if !has_url {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
        return Ok(new_id);
    }
    if let Some(raw) = url {
        navigate(app, raw)?;
    }
    Ok(new_id)
}

fn focus_address(app: &AppHandle) {
    if let Some(ui) = app.get_webview(UI_LABEL) {
        let _ = ui.set_focus();
    }
    let _ = app.emit_to(UI_LABEL, "focus-address", ());
}

fn focus_find(app: &AppHandle) {
    if active_tab_is_internal(app) {
        return;
    }
    if let Some(ui) = app.get_webview(UI_LABEL) {
        let _ = ui.set_focus();
    }
    let _ = app.emit_to(UI_LABEL, "focus-find", ());
}

#[tauri::command]
fn tab_select_index(app: AppHandle, index: usize) -> Result<(), String> {
    let next_id = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.select_by_index(index))
        .map_err(|e| e.to_string())?;
    let Some(id) = next_id else {
        return Ok(());
    };
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
fn zoom_adjust(app: AppHandle, delta: i8) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(move |platform| {
                use webkit2gtk::WebViewExt;
                let view = platform.inner();
                let next = if delta == 0 {
                    1.0
                } else {
                    let current = view.zoom_level();
                    (current + (delta as f64) * ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX)
                };
                view.set_zoom_level(next);
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (content, delta, ZOOM_MIN, ZOOM_MAX, ZOOM_STEP);
    }
    Ok(())
}

#[tauri::command]
fn find_in_page(app: AppHandle, query: String) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(move |platform| {
                use webkit2gtk::{FindControllerExt, FindOptions, WebViewExt};
                if let Some(controller) = platform.inner().find_controller() {
                    if query.is_empty() {
                        controller.search_finish();
                    } else {
                        let opts = FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND;
                        controller.search(&query, opts.bits(), 1000);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (content, query);
    }
    Ok(())
}

#[tauri::command]
fn find_next(app: AppHandle) -> Result<(), String> {
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::{FindControllerExt, WebViewExt};
                if let Some(controller) = platform.inner().find_controller() {
                    controller.search_next();
                }
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = content;
    }
    Ok(())
}

#[tauri::command]
fn find_previous(app: AppHandle) -> Result<(), String> {
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::{FindControllerExt, WebViewExt};
                if let Some(controller) = platform.inner().find_controller() {
                    controller.search_previous();
                }
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = content;
    }
    Ok(())
}

#[tauri::command]
fn find_finish(app: AppHandle) -> Result<(), String> {
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::{FindControllerExt, WebViewExt};
                if let Some(controller) = platform.inner().find_controller() {
                    controller.search_finish();
                }
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = content;
    }
    Ok(())
}

#[tauri::command]
fn stop_loading(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::WebViewExt;
                platform.inner().stop_loading();
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = content;
    }
    Ok(())
}

#[tauri::command]
fn tab_cycle(app: AppHandle, forward: bool) -> Result<(), String> {
    let next_id = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.cycle(forward))
        .map_err(|e| e.to_string())?;
    let Some(id) = next_id else {
        return Ok(());
    };
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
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
                if tab_create(app_handle.clone(), None, None).is_ok() {
                    focus_address(&app_handle);
                }
            }
            ShortcutAction::CloseTab => {
                if let Some(id) = active_tab_id(&app_handle) {
                    let _ = tab_close(app_handle, id);
                }
            }
            ShortcutAction::CycleTab(forward) => {
                let _ = tab_cycle(app_handle, forward);
            }
            ShortcutAction::SelectTab(index) => {
                let _ = tab_select_index(app_handle, index);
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
                let _ = tab_reopen_closed(app_handle);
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

#[tauri::command]
fn tab_switch(app: AppHandle, id: u64) -> Result<(), String> {
    let switched = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.switch(id))
        .map_err(|e| e.to_string())?;
    if !switched {
        return Ok(());
    }
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
fn folder_create(app: AppHandle, name: String) -> Result<tabs::TabFolder, String> {
    let folder = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.folder_create(name))
        .map_err(|e| e.to_string())?;
    emit_tabs_snapshot(&app);
    Ok(folder)
}

#[tauri::command]
fn folder_rename(app: AppHandle, id: u64, name: String) -> Result<(), String> {
    let changed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.folder_rename(id, name))
        .map_err(|e| e.to_string())?;
    if changed {
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
fn folder_toggle(app: AppHandle, id: u64) -> Result<(), String> {
    let changed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.folder_toggle(id).is_some())
        .map_err(|e| e.to_string())?;
    if changed {
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
fn folder_delete(app: AppHandle, id: u64) -> Result<(), String> {
    let changed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.folder_delete(id))
        .map_err(|e| e.to_string())?;
    if changed {
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
fn tab_move_to_folder(
    app: AppHandle,
    tab_id: u64,
    folder_id: Option<u64>,
) -> Result<(), String> {
    let changed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.tab_move_to_folder(tab_id, folder_id))
        .map_err(|e| e.to_string())?;
    if changed {
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
fn shortcut_add(
    app: AppHandle,
    title: String,
    url: String,
) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.add_shortcut(&title, &url)?;
            Ok::<_, String>(store.snapshot())
        })
        .map_err(|e| e.to_string())??;
    emit_library_snapshot(&app);
    Ok(snapshot)
}

#[tauri::command]
fn shortcut_remove(app: AppHandle, id: u64) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map(|mut store| {
            store.remove_shortcut(id);
            store.snapshot()
        })
        .map_err(|e| e.to_string())?;
    emit_library_snapshot(&app);
    Ok(snapshot)
}

#[tauri::command]
fn tab_toggle_pin(app: AppHandle, id: u64) -> Result<(), String> {
    app.state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.toggle_pin(id))
        .map_err(|e| e.to_string())?;
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
fn tab_duplicate(app: AppHandle, id: u64) -> Result<(), String> {
    let dup_info = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|store| store.get(id).map(|t| (t.url.clone(), t.folder_id)))
        .map_err(|e| e.to_string())?;
    let Some((url, folder_id)) = dup_info else {
        return Ok(());
    };
    let target = if url.is_empty() { None } else { Some(url) };
    let _ = tab_create(app, target, folder_id)?;
    Ok(())
}

#[tauri::command]
fn tab_reopen_closed(app: AppHandle) -> Result<(), String> {
    let reopened = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.reopen_closed())
        .map_err(|e| e.to_string())?;
    let Some(tab) = reopened else {
        return Ok(());
    };
    let url = tab.url.clone();
    if !url.is_empty() {
        navigate(app, url)?;
    } else {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
fn tab_close(app: AppHandle, id: u64) -> Result<(), String> {
    let is_pinned = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| store.get(id).map(|t| t.pinned))
        .unwrap_or(false);
    if is_pinned {
        return Ok(());
    }
    let closed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.close(id))
        .map_err(|e| e.to_string())?;
    let Some(result) = closed else {
        return Ok(());
    };

    if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
        guard.gate.clear_if_tab(id);
    }

    if result.closed_had_webview {
        let label = tabs::TabStore::webview_label(id);
        content_blocker::remove_webview(&label);
        remove_native_webview(&label);
        if let Some(webview) = app.get_webview(&label) {
            let _ = webview.close();
        }
    }

    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, result.active_tab_id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
fn navigate(app: AppHandle, url: String) -> Result<(), String> {
    let tab_id = active_tab_id(&app).ok_or_else(|| "no active tab".to_string())?;
    if is_blank_url(&url) {
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url.clear();
                tab.title.clear();
                tab.loading = false;
                tab.can_go_back = false;
                tab.can_go_forward = false;
                tab.favicon = None;
            }
        }
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            hide_all_tabs(&app, &window);
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
        return Ok(());
    }
    if let Some(internal) = normalize_internal_url(&url) {
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url = internal.to_string();
                tab.title = internal_tab_title(internal).to_string();
                tab.loading = false;
                tab.can_go_back = false;
                tab.can_go_forward = false;
            }
        }
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
        return Ok(());
    }

    let target = resolve_target_url(&url, search_engine(&app))
        .ok_or_else(|| "invalid url".to_string())?;
    let was_internal = active_tab_is_internal(&app);
    let label = tabs::TabStore::webview_label(tab_id);

    if let Some(content) = app.get_webview(&label) {
        let deferred = if !is_initial_nav_released(&app) {
            app.state::<FilterState>()
                .0
                .lock()
                .map(|mut guard| guard.gate.queue_or_update(tab_id, target.clone()))
                .unwrap_or(false)
        } else {
            false
        };
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url = target.to_string();
                if was_internal {
                    tab.title.clear();
                }
                tab.loading = true;
            }
        }
        if was_internal {
            if let Some(window) = app.get_window(WINDOW_LABEL) {
                show_only_active_tab(&app, &window, tab_id);
            }
        }
        emit_tabs_snapshot(&app);
        if deferred {
            return Ok(());
        }
        content.navigate(target).map_err(|e| e.to_string())?;
        return Ok(());
    }

    if was_internal {
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url = target.to_string();
                tab.title.clear();
                tab.loading = true;
            }
        }
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
    }
    let window = app
        .get_window(WINDOW_LABEL)
        .ok_or_else(|| "window not found".to_string())?;
    create_tab_webview(&app, &window, tab_id, target)
}

#[tauri::command]
fn go_back(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::WebViewExt;
                platform.inner().go_back();
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        content
            .eval("window.history.back()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn go_forward(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        content
            .with_webview(|platform| {
                use webkit2gtk::WebViewExt;
                platform.inner().go_forward();
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        content
            .eval("window.history.forward()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn reload(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let label = tabs::TabStore::webview_label(tab_id);
    let Some(content) = app.get_webview(&label) else {
        return Ok(());
    };
    content.reload().map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .manage(FilterState::default())
        .manage(TabsState::default())
        .manage(SettingsState::default())
        .manage(LibraryState::default())
        .manage(UiOverlay::default())
        .manage(FilterSyncBusy::default())
        .manage(SessionState::default())
        .manage(DownloadsState::default())
        .setup(|app| {
            let mut initial_nav: Option<(u64, Url)> = None;
            if let Ok(data_dir) = app.path().app_data_dir() {
                let loaded_settings = {
                    let store = settings::SettingsStore::load(data_dir.clone());
                    let s = store.get();
                    if let Ok(mut guard) = app.state::<SettingsState>().0.lock() {
                        *guard = store;
                    }
                    s
                };
                if let Ok(mut guard) = app.state::<LibraryState>().0.lock() {
                    *guard = storage::LibraryStore::load(data_dir.clone());
                }
                let folders_path = data_dir.join(FOLDERS_FILE);
                if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                    guard.load_folders(folders_path);
                }
                let session_path = data_dir.join(SESSION_FILE);
                if loaded_settings.restore_session {
                    if let Some(session) = tabs::TabStore::load_session(&session_path) {
                        if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                            guard.restore(session, is_restorable_url);
                        }
                    }
                } else if !loaded_settings.home_page.trim().is_empty() {
                    let home = loaded_settings.home_page.clone();
                    if let Some(internal) = normalize_internal_url(&home) {
                        if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                            if let Some(tab) = guard.get_mut(1) {
                                tab.url = internal.to_string();
                                tab.title = internal_tab_title(internal).to_string();
                            }
                        }
                    } else if let Some(target) = resolve_target_url(&home, loaded_settings.search_engine) {
                        if let Ok(mut guard) = app.state::<TabsState>().0.lock() {
                            if let Some(tab) = guard.get_mut(1) {
                                tab.url = target.to_string();
                            }
                        }
                    }
                }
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
            let window = WindowBuilder::new(app, WINDOW_LABEL)
                .title("Mirlum")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 420.0)
                .background_color(BG_COLOR)
                .build()?;

            let layout = logical_layout(app.handle(), &window);
            let ui_builder = WebviewBuilder::new(UI_LABEL, WebviewUrl::App("index.html".into()))
                .background_color(BG_COLOR);

            let ui_webview = window.add_child(
                ui_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(layout.ui_width, layout.ui_height),
            )?;
            #[cfg(target_os = "linux")]
            let _ = ui_webview.with_webview(|platform| {
                cache_native_webview(UI_LABEL.to_string(), platform.inner());
            });

            #[cfg(target_os = "linux")]
            apply_window_dark_bg(&window);
            attach_shortcuts(&window, app.handle().clone());
            attach_gtk_size_allocate(&window, app.handle().clone());

            let win = window.clone();
            let app_handle = app.handle().clone();
            window.on_window_event(move |event| {
                match event {
                    WindowEvent::Resized(size) => {
                        let logical = size.to_logical::<f64>(normalize_scale(&win));
                        sync_layout_for_size(&app_handle, &win, logical.width, logical.height);
                    }
                    WindowEvent::ScaleFactorChanged {
                        scale_factor,
                        new_inner_size,
                        ..
                    } => {
                        let scale = if *scale_factor > 0.0 && scale_factor.is_finite() {
                            *scale_factor
                        } else {
                            1.0
                        };
                        let logical = new_inner_size.to_logical::<f64>(scale);
                        sync_layout_for_size(&app_handle, &win, logical.width, logical.height);
                    }
                    WindowEvent::CloseRequested { .. } => {
                        persist_session(&app_handle, true);
                    }
                    _ => {}
                }
            });

            if let Some((tab_id, target)) = initial_nav {
                let _ = create_tab_webview(app.handle(), &window, tab_id, target);
            }

            start_filter_sync(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            set_search_engine,
            refresh_filters,
            get_filter_lists_info,
            clear_filter_cache,
            get_custom_filters,
            save_custom_filters,
            get_tab_position,
            set_tab_position,
            set_ui_overlay,
            get_downloads,
            download_cancel,
            downloads_open_dir,
            get_library_state,
            get_suggestions,
            bookmark_toggle,
            bookmark_remove,
            history_list,
            history_delete,
            bookmark_list,
            history_clear,
            get_tabs_state,
            tab_create,
            tab_switch,
            tab_cycle,
            tab_select_index,
            zoom_adjust,
            find_in_page,
            find_next,
            find_previous,
            find_finish,
            stop_loading,
            folder_create,
            folder_rename,
            folder_toggle,
            folder_delete,
            tab_move_to_folder,
            shortcut_add,
            shortcut_remove,
            tab_toggle_pin,
            tab_duplicate,
            tab_reopen_closed,
            tab_close,
            navigate,
            go_back,
            go_forward,
            reload
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::{
        compute_layout, is_blank_url, resolve_target_url, InitialNavGate, CHROME_TOP_HEIGHT,
        SIDEBAR_WIDTH, TOOLBAR_HEIGHT,
    };
    use crate::settings::{SearchEngine, TabPosition};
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
    fn computes_top_and_left_tab_layouts() {
        let top = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, false);
        assert_eq!(top.ui_width, 1200.0);
        assert_eq!(top.ui_height, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_x, 0.0);
        assert_eq!(top.content_y, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_width, 1200.0);
        assert_eq!(top.content_height, 800.0 - CHROME_TOP_HEIGHT);

        let left = compute_layout(1200.0, 800.0, TabPosition::Left, 200.0, false);
        assert_eq!(left.ui_width, 1200.0);
        assert_eq!(left.ui_height, 800.0);
        assert_eq!(left.content_x, SIDEBAR_WIDTH);
        assert_eq!(left.content_y, TOOLBAR_HEIGHT + 200.0);
        assert_eq!(left.content_width, 1200.0 - SIDEBAR_WIDTH);
        assert_eq!(left.content_height, 800.0 - TOOLBAR_HEIGHT - 200.0);

        let internal = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, true);
        assert_eq!(internal.ui_width, 1200.0);
        assert_eq!(internal.ui_height, 800.0);
        assert_eq!(internal.content_height, 0.0);

        let tiny = compute_layout(0.0, 0.0, TabPosition::Left, 0.0, false);
        assert!(tiny.content_x >= 0.0);
        assert!(tiny.content_y >= 0.0);
        assert!(tiny.content_width >= 0.0);
        assert!(tiny.content_height >= 0.0);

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
        assert_eq!(match_shortcut(keys::Escape, ModifierType::empty()), Some(ShortcutAction::Escape));
        assert_eq!(
            match_shortcut(keys::T, ctrl_num | ModifierType::SHIFT_MASK),
            Some(ShortcutAction::ReopenClosed)
        );
        assert_eq!(match_shortcut(keys::t, ModifierType::empty()), None);
    }
}
