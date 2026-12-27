use std::collections::HashMap;
use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, Manager};

#[cfg(target_os = "linux")]
use crate::ACTIVE_DOWNLOADS;
use crate::layout::{apply_webview_zoom, apply_window_bg, remove_native_webview, sync_layout};
use crate::{
    active_tab_id, active_tab_is_internal, apply_filter_lists, apply_smooth_scrolling, attach_to_all_tabs, clamp_zoom,
    content_blocker, create_tab_webview, default_filter_spec, downloads, downloads_dir,
    emit_filter_status, emit_tabs_snapshot,
    filter_dirs, filter_lists, hide_all_tabs, internal_tab_title, is_blank_url,
    is_initial_nav_released, normalize_internal_url, persist_zoom, resolve_target_url, saved_zoom,
    search_engine, set_tab_loading, settings,
    show_only_active_tab, step_zoom, storage, tab_position, tabs, DownloadsState,
    FilterState, FilterSyncBusy, LibraryState, SettingsState, TabsState, UiOverlay, MANIFEST_FILE,
    UI_LABEL, WINDOW_LABEL,
};

const WM_SOCKET_VARS: &[&str] = &[
    "HYPRLAND_INSTANCE_SIGNATURE",
    "SWAYSOCK",
    "I3SOCK",
    "NIRI_SOCKET",
    "BSPWM_SOCKET",
    "RIVER_SOCKET",
    "UMBRIEL_SOCKET",
];
const WM_SESSION_VARS: &[&str] = &[
    "XDG_CURRENT_DESKTOP",
    "XDG_SESSION_DESKTOP",
    "DESKTOP_SESSION",
    "WINDOW_MANAGER",
];
const TILING_WMS: &[&str] = &[
    "hyprland", "sway", "i3", "bspwm", "awesome", "dwm", "river", "niri", "umbriel",
];
// On Windows, sync #[tauri::command] handlers run inside WebView2's WebMessageReceived
// callback where Window::add_child (CreateCoreWebView2Controller + nested message pump) deadlocks.
async fn run_tab_cmd<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(f)
            .await
            .map_err(|e| e.to_string())?
    }
    #[cfg(not(target_os = "windows"))]
    {
        f()
    }
}

fn detect_window_controls_mode(is_windows: bool, envs: &[(&str, &str)]) -> &'static str {
    if is_windows {
        return "full";
    }
    for (k, v) in envs {
        if WM_SOCKET_VARS.contains(k) && !v.trim().is_empty() {
            return "close-only";
        }
    }
    for (k, v) in envs {
        if !WM_SESSION_VARS.contains(k) {
            continue;
        }
        let lower = v.to_ascii_lowercase();
        if TILING_WMS.iter().any(|wm| lower.contains(*wm)) {
            return "close-only";
        }
    }
    "full"
}

#[tauri::command]
pub(crate) fn get_incognito_mode(app: AppHandle) -> bool {
    crate::is_incognito(&app)
}

#[tauri::command]
pub(crate) fn open_incognito_window() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe)
        .arg("--incognito")
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn get_window_controls_mode() -> &'static str {
    let is_windows = cfg!(target_os = "windows");
    let owned: Vec<(&str, String)> = WM_SOCKET_VARS
        .iter()
        .chain(WM_SESSION_VARS.iter())
        .filter_map(|&k| std::env::var(k).ok().map(|v| (k, v)))
        .collect();
    let refs: Vec<(&str, &str)> = owned.iter().map(|(k, v)| (*k, v.as_str())).collect();
    detect_window_controls_mode(is_windows, &refs)
}

#[tauri::command]
pub(crate) fn get_settings(app: AppHandle) -> Result<settings::AppSettings, String> {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| store.get())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn update_settings(
    app: AppHandle,
    patch: settings::SettingsPatch,
) -> Result<settings::AppSettings, String> {
    let pos_changed = patch.tab_position.is_some();
    let sidebar_collapsed_changed = patch.sidebar_collapsed.is_some();
    let find_pos_changed = patch.find_bar_position.is_some();
    let bookmarks_bar_changed = patch.bookmarks_bar_mode.is_some();
    let layout_changed = patch.toolbar_layout.is_some() || patch.tab_bar_layout.is_some() || patch.tab_bar_right_layout.is_some();
    let adblock_changed = patch.adblock_enabled.is_some();
    let theme_changed = patch.theme.is_some();
    let smooth_changed = patch.smooth_scrolling.is_some();
    let next = app
        .state::<SettingsState>()
        .0
        .lock()
        .map(|mut store| store.update(patch))
        .map_err(|e| e.to_string())?;
    if theme_changed {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            apply_window_bg(&window, next.theme);
        }
        #[cfg(target_os = "linux")]
        crate::context_menu::apply_theme(next.theme);
    }
    if smooth_changed {
        apply_smooth_scrolling(&app, next.smooth_scrolling);
    }
    if pos_changed || sidebar_collapsed_changed || layout_changed || find_pos_changed || bookmarks_bar_changed {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
    }
    if pos_changed {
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
pub(crate) fn refresh_filters(app: AppHandle) -> Result<(), String> {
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
pub(crate) fn get_custom_filters(app: AppHandle) -> Result<String, String> {
    let (lists_dir, _) = filter_dirs(&app)?;
    Ok(filter_lists::read_custom_list(&lists_dir))
}

#[tauri::command]
pub(crate) fn get_filter_lists_info(app: AppHandle) -> Result<Vec<filter_lists::FilterListInfo>, String> {
    let (lists_dir, _) = filter_dirs(&app)?;
    Ok(filter_lists::list_cached_info(&lists_dir))
}

fn apply_cached_or_default_filters(app: &AppHandle, lists_dir: &std::path::Path, filter_dir: &std::path::Path) {
    let cached = filter_lists::read_cached(lists_dir);
    if !cached.is_empty() {
        apply_filter_lists(app, filter_dir, &cached);
    } else {
        let defaults = default_filter_spec();
        if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
            guard.specs = defaults.clone();
            guard.pending_manifest.clear();
        }
        attach_to_all_tabs(app, filter_dir, &defaults, HashMap::new(), None);
    }
}

#[tauri::command]
pub(crate) fn clear_filter_cache(app: AppHandle) -> Result<(), String> {
    let (lists_dir, filter_dir) = filter_dirs(&app)?;
    let removed = filter_lists::clear_downloaded_cache(&lists_dir)?;
    let manifest = filter_dir.join(MANIFEST_FILE);
    if manifest.exists() {
        let _ = std::fs::remove_file(&manifest);
    }
    apply_cached_or_default_filters(&app, &lists_dir, &filter_dir);
    emit_filter_status(&app, false, format!("Cleared cache ({removed} lists)"));
    Ok(())
}

#[tauri::command]
pub(crate) fn save_custom_filters(app: AppHandle, content: String) -> Result<(), String> {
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
        apply_cached_or_default_filters(&app, &lists_dir, &filter_dir);
        emit_filter_status(&app, false, "Custom rules saved and applied");
        app.state::<FilterSyncBusy>().0.store(false, Ordering::Release);
    });
    Ok(())
}

#[tauri::command]
pub(crate) fn get_tab_position(app: AppHandle) -> Result<settings::TabPosition, String> {
    Ok(tab_position(&app))
}

#[tauri::command]
pub(crate) fn set_ui_overlay(
    app: AppHandle,
    height: f64,
    bottom_height: Option<f64>,
) -> Result<(), String> {
    let mut changed = false;
    if let Ok(mut guard) = app.state::<UiOverlay>().0.lock() {
        let next_top = height.max(0.0);
        let next_bottom = bottom_height.map(|b| b.max(0.0)).unwrap_or(guard.1);
        if (guard.0 - next_top).abs() >= 0.01 || (guard.1 - next_bottom).abs() >= 0.01 {
            guard.0 = next_top;
            guard.1 = next_bottom;
            changed = true;
        }
    }
    if changed {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn set_customizing_toolbar(app: AppHandle, active: bool) -> Result<(), String> {
    let prev = app
        .state::<crate::ToolbarCustomizing>()
        .0
        .swap(active, Ordering::AcqRel);
    if prev != active {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn get_downloads(app: AppHandle) -> Result<Vec<downloads::DownloadItem>, String> {
    app.state::<DownloadsState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn download_cancel(app: AppHandle, id: u64) -> Result<(), String> {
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

fn open_path_with_os(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = path;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn download_open(app: AppHandle, id: u64) -> Result<(), String> {
    let item = app
        .state::<DownloadsState>()
        .0
        .lock()
        .map(|store| store.get(id))
        .map_err(|e| e.to_string())?;
    let Some(item) = item else {
        return Ok(());
    };
    let path = std::path::PathBuf::from(&item.path);
    if !path.exists() {
        return Err("file not found".to_string());
    }
    open_path_with_os(&path)
}

#[tauri::command]
pub(crate) fn download_reveal(app: AppHandle, id: u64) -> Result<(), String> {
    let item = app
        .state::<DownloadsState>()
        .0
        .lock()
        .map(|store| store.get(id))
        .map_err(|e| e.to_string())?;
    let Some(item) = item else {
        return Ok(());
    };
    let path = std::path::PathBuf::from(&item.path);
    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    let dir = path
        .parent()
        .filter(|p| p.exists())
        .map(std::path::PathBuf::from)
        .map_or_else(|| downloads_dir(&app), Ok)?;
    let _ = std::fs::create_dir_all(&dir);
    open_path_with_os(&dir)
}

#[tauri::command]
pub(crate) fn downloads_clear_finished(app: AppHandle) -> Result<(), String> {
    let changed = app
        .state::<DownloadsState>()
        .0
        .lock()
        .map(|mut store| store.clear_finished())
        .map_err(|e| e.to_string())?;
    if changed {
        crate::emit_downloads_snapshot(&app);
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn downloads_open_dir(app: AppHandle) -> Result<(), String> {
    let dir = downloads_dir(&app)?;
    let _ = std::fs::create_dir_all(&dir);
    open_path_with_os(&dir)
}

#[tauri::command]
pub(crate) fn get_library_state(app: AppHandle) -> Result<storage::LibrarySnapshot, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn get_suggestions(app: AppHandle, query: String) -> Result<Vec<storage::Suggestion>, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.suggest(&query, 6))
        .map_err(|e| e.to_string())
}

fn mutate_library(
    app: &AppHandle,
    f: impl FnOnce(&mut storage::LibraryStore) -> Result<(), String>,
) -> Result<storage::LibrarySnapshot, String> {
    let snapshot = app
        .state::<LibraryState>()
        .0
        .lock()
        .map_err(|e| e.to_string())
        .and_then(|mut store| {
            f(&mut store)?;
            Ok(store.snapshot())
        })?;
    let _ = app.emit_to(UI_LABEL, "library-state", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
pub(crate) fn bookmark_toggle(
    app: AppHandle,
    url: String,
    title: String,
) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.toggle_bookmark(&url, &title);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn bookmark_remove(app: AppHandle, url: String) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.remove_bookmark(&url);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn bookmark_rename(
    app: AppHandle,
    url: String,
    title: String,
) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.rename_bookmark(&url, &title);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn bookmark_reorder(
    app: AppHandle,
    url: String,
    to_index: usize,
) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.reorder_bookmark(&url, to_index);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn history_list(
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
pub(crate) fn history_delete(app: AppHandle, url: String) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.delete_history(&url);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn bookmark_list(app: AppHandle) -> Result<Vec<storage::BookmarkEntry>, String> {
    app.state::<LibraryState>()
        .0
        .lock()
        .map(|store| store.list_bookmarks())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn history_clear(app: AppHandle) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.clear_history();
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn history_clear_today(app: AppHandle) -> Result<storage::LibrarySnapshot, String> {
    let since = storage::now_secs().saturating_sub(24 * 60 * 60);
    mutate_library(&app, |store| {
        store.clear_history_since(since);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn get_tabs_state(app: AppHandle) -> Result<tabs::TabsSnapshot, String> {
    app.state::<TabsState>()
        .0
        .lock()
        .map(|store| store.snapshot())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) async fn tab_create(app: AppHandle, url: Option<String>, folder_id: Option<u64>) -> Result<u64, String> {
    run_tab_cmd(move || tab_create_sync(app, url, folder_id)).await
}

pub(crate) fn tab_create_sync(app: AppHandle, url: Option<String>, folder_id: Option<u64>) -> Result<u64, String> {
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
        let next_zoom = saved_zoom(&app, "");
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(new_id) {
                tab.zoom = next_zoom;
            }
        }
        sync_layout(&app, &window);
        emit_tabs_snapshot(&app);
        crate::focus_address(&app);
        return Ok(new_id);
    }
    if let Some(raw) = url {
        navigate_sync(app, raw)?;
    }
    Ok(new_id)
}


#[tauri::command]
pub(crate) async fn tab_select_index(app: AppHandle, index: usize) -> Result<(), String> {
    run_tab_cmd(move || tab_select_index_sync(app, index)).await
}

pub(crate) fn tab_select_index_sync(app: AppHandle, index: usize) -> Result<(), String> {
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
pub(crate) fn tab_set_zoom(app: AppHandle, tab_id: u64, factor: f64) -> Result<f64, String> {
    let clamped = clamp_zoom(factor);
    let tab_url = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.zoom = clamped;
                Some(tab.url.clone())
            } else {
                None
            }
        })
        .map_err(|e| e.to_string())?;
    let Some(tab_url) = tab_url else {
        return Err("tab not found".to_string());
    };
    persist_zoom(&app, &tab_url, clamped);
    let label = tabs::TabStore::webview_label(tab_id);
    if let Some(content) = app.get_webview(&label) {
        apply_webview_zoom(&content, clamped);
    }
    emit_tabs_snapshot(&app);
    Ok(clamped)
}

#[tauri::command]
pub(crate) fn tab_reset_zoom(app: AppHandle, tab_id: u64) -> Result<f64, String> {
    tab_set_zoom(app, tab_id, 1.0)
}

#[tauri::command]
pub(crate) fn zoom_adjust(app: AppHandle, delta: i8) -> Result<(), String> {
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let current = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| store.get(tab_id).map(|t| t.zoom))
        .unwrap_or(1.0);
    let next = step_zoom(current, delta);
    let _ = tab_set_zoom(app, tab_id, next)?;
    Ok(())
}

#[tauri::command]
pub(crate) fn toggle_devtools(app: AppHandle) -> Result<(), String> {
    let target = if active_tab_is_internal(&app) {
        app.get_webview(UI_LABEL)
    } else {
        active_tab_webview(&app).or_else(|| app.get_webview(UI_LABEL))
    };
    let Some(webview) = target else {
        return Ok(());
    };
    #[cfg(target_os = "linux")]
    {
        webview
            .with_webview(|platform| {
                use webkit2gtk::{SettingsExt, WebInspectorExt, WebViewExt};
                let view = platform.inner();
                if let Some(settings) = view.settings() {
                    if !settings.enables_developer_extras() {
                        settings.set_enable_developer_extras(true);
                    }
                }
                if let Some(inspector) = view.inspector() {
                    if inspector.web_view().is_some() {
                        inspector.close();
                    } else {
                        inspector.show();
                    }
                }
            })
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = webview;
    }
    Ok(())
}

fn active_tab_webview(app: &AppHandle) -> Option<tauri::Webview> {
    let tab_id = active_tab_id(app)?;
    app.get_webview(&tabs::TabStore::webview_label(tab_id))
}

#[tauri::command]
pub(crate) fn find_in_page(app: AppHandle, query: String) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(content) = active_tab_webview(&app) else {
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
                        let opts = (FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND).bits();
                        controller.search(&query, opts, 1000);
                        controller.count_matches(&query, opts, 1000);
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

#[cfg(target_os = "linux")]
fn with_active_find_controller(
    app: &AppHandle,
    f: impl FnOnce(&webkit2gtk::FindController) + Send + 'static,
) -> Result<(), String> {
    let Some(content) = active_tab_webview(app) else {
        return Ok(());
    };
    content
        .with_webview(move |platform| {
            use webkit2gtk::WebViewExt;
            if let Some(controller) = platform.inner().find_controller() {
                f(&controller);
            }
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn find_next(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use webkit2gtk::FindControllerExt;
        return with_active_find_controller(&app, |c| c.search_next());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn find_previous(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use webkit2gtk::FindControllerExt;
        return with_active_find_controller(&app, |c| c.search_previous());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn find_finish(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use webkit2gtk::FindControllerExt;
        return with_active_find_controller(&app, |c| c.search_finish());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn stop_loading(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(tab_id) = active_tab_id(&app) else {
        return Ok(());
    };
    let Some(content) = active_tab_webview(&app) else {
        set_tab_loading(&app, tab_id, false);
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
        let _ = content.eval("window.stop()");
    }
    set_tab_loading(&app, tab_id, false);
    Ok(())
}

#[tauri::command]
pub(crate) async fn tab_cycle(app: AppHandle, forward: bool) -> Result<(), String> {
    run_tab_cmd(move || tab_cycle_sync(app, forward)).await
}

pub(crate) fn tab_cycle_sync(app: AppHandle, forward: bool) -> Result<(), String> {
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


#[tauri::command]
pub(crate) async fn tab_switch(app: AppHandle, id: u64) -> Result<(), String> {
    run_tab_cmd(move || tab_switch_sync(app, id)).await
}

pub(crate) fn tab_switch_sync(app: AppHandle, id: u64) -> Result<(), String> {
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
pub(crate) fn folder_create(app: AppHandle, name: String) -> Result<tabs::TabFolder, String> {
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
pub(crate) fn folder_rename(app: AppHandle, id: u64, name: String) -> Result<(), String> {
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
pub(crate) fn folder_toggle(app: AppHandle, id: u64) -> Result<(), String> {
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
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_folder_popup(
    app: AppHandle,
    folder_id: u64,
    folder_name: String,
    items: Vec<crate::context_menu::FolderPopupItem>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> bool {
    crate::context_menu::show_folder_popup(
        &app,
        folder_id,
        folder_name,
        items,
        x,
        y,
        width,
        height,
    )
}

#[tauri::command]
pub(crate) fn show_context_menu(
    app: AppHandle,
    items: Vec<crate::context_menu::ContextMenuEntry>,
    x: f64,
    y: f64,
) -> bool {
    crate::context_menu::show_context_menu(&app, items, x, y)
}

#[tauri::command]
pub(crate) fn close_folder_popup() {
    crate::context_menu::close_active_menu();
}

#[tauri::command]
pub(crate) fn show_suggestions_popup(
    app: AppHandle,
    items: Vec<crate::suggestions_popup::SuggestionPopupItem>,
    selected_index: Option<i32>,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
) -> bool {
    crate::suggestions_popup::show_suggestions_popup(
        &app,
        items,
        selected_index,
        x,
        y,
        width,
        theme,
    )
}

#[tauri::command]
pub(crate) fn hide_suggestions_popup(app: AppHandle) {
    crate::suggestions_popup::hide_suggestions_popup(&app);
}

#[tauri::command]
pub(crate) fn show_downloads_popup(
    app: AppHandle,
    items: Vec<crate::native_popup::DownloadsPopupItem>,
    labels: crate::native_popup::DownloadsPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: Option<u64>,
) -> bool {
    crate::native_popup::show_downloads_popup(
        &app,
        items,
        labels,
        x,
        y,
        width,
        theme,
        popup_gen.unwrap_or(0),
    )
}

#[tauri::command]
pub(crate) fn hide_downloads_popup(app: AppHandle) {
    crate::native_popup::hide_downloads_popup(&app);
}

#[tauri::command]
pub(crate) fn show_history_popup(
    app: AppHandle,
    items: Vec<crate::native_popup::HistoryPopupItem>,
    labels: crate::native_popup::HistoryPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: Option<u64>,
) -> bool {
    crate::native_popup::show_history_popup(
        &app,
        items,
        labels,
        x,
        y,
        width,
        theme,
        popup_gen.unwrap_or(0),
    )
}

#[tauri::command]
pub(crate) fn hide_history_popup(app: AppHandle) {
    crate::native_popup::hide_history_popup(&app);
}

#[tauri::command]
pub(crate) fn show_zoom_popup(
    app: AppHandle,
    zoom_percent: u32,
    labels: crate::native_popup::ZoomPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: Option<u64>,
) -> bool {
    crate::native_popup::show_zoom_popup(
        &app,
        zoom_percent,
        labels,
        x,
        y,
        width,
        theme,
        popup_gen.unwrap_or(0),
    )
}

#[tauri::command]
pub(crate) fn hide_zoom_popup(app: AppHandle) {
    crate::native_popup::hide_zoom_popup(&app);
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_bookmarks_overflow_popup(
    app: AppHandle,
    items: Vec<crate::native_popup::BookmarksOverflowItem>,
    labels: crate::native_popup::BookmarksOverflowLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: Option<u64>,
    drop_mode: Option<bool>,
) -> bool {
    crate::native_popup::show_bookmarks_overflow_popup(
        &app,
        items,
        labels,
        x,
        y,
        width,
        theme,
        popup_gen.unwrap_or(0),
        drop_mode.unwrap_or(false),
    )
}

#[tauri::command]
pub(crate) fn hide_bookmarks_overflow_popup(app: AppHandle) {
    crate::native_popup::hide_bookmarks_overflow_popup(&app);
}

#[tauri::command]
pub(crate) fn set_bookmarks_overflow_drop_hint(app: AppHandle, active: bool, x: f64, y: f64) {
    crate::native_popup::set_bookmarks_overflow_drop_hint(&app, active, x, y);
}

#[tauri::command]
pub(crate) async fn folder_delete(app: AppHandle, id: u64, delete_tabs: Option<bool>) -> Result<(), String> {
    run_tab_cmd(move || folder_delete_sync(app, id, delete_tabs)).await
}

pub(crate) fn folder_delete_sync(app: AppHandle, id: u64, delete_tabs: Option<bool>) -> Result<(), String> {
    let deleted = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.folder_delete(id, delete_tabs.unwrap_or(false)))
        .map_err(|e| e.to_string())?;
    let Some(result) = deleted else {
        return Ok(());
    };
    let removed_any = !result.removed_tabs.is_empty();
    for (tab_id, had_webview) in result.removed_tabs {
        destroy_tab_webview(&app, tab_id, had_webview);
    }
    if removed_any {
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            show_only_active_tab(&app, &window, result.active_tab_id);
        }
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn folder_delete_dialog(
    app: AppHandle,
    id: u64,
    title: String,
    message: String,
    cancel_label: String,
    keep_tabs_label: String,
    delete_tabs_label: String,
) -> bool {
    let app_for_cb = app.clone();
    crate::context_menu::show_folder_delete_dialog(
        &app,
        title,
        message,
        cancel_label,
        keep_tabs_label,
        delete_tabs_label,
        move |choice| {
            if let Some(delete_tabs) = choice {
                let _ = folder_delete_sync(app_for_cb, id, Some(delete_tabs));
            }
        },
    )
}

#[tauri::command]
pub(crate) fn tab_move_to_folder(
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
pub(crate) fn shortcut_add(
    app: AppHandle,
    title: String,
    url: String,
) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| store.add_shortcut(&title, &url).map(|_| ()))
}

#[tauri::command]
pub(crate) fn shortcut_update(
    app: AppHandle,
    id: u64,
    title: String,
    url: String,
) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| store.update_shortcut(id, &title, &url).map(|_| ()))
}

#[tauri::command]
pub(crate) fn shortcut_remove(app: AppHandle, id: u64) -> Result<storage::LibrarySnapshot, String> {
    mutate_library(&app, |store| {
        store.remove_shortcut(id);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn tab_toggle_pin(app: AppHandle, id: u64) -> Result<(), String> {
    app.state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.toggle_pin(id))
        .map_err(|e| e.to_string())?;
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
pub(crate) async fn tab_duplicate(app: AppHandle, id: u64) -> Result<(), String> {
    run_tab_cmd(move || tab_duplicate_sync(app, id)).await
}

pub(crate) fn tab_duplicate_sync(app: AppHandle, id: u64) -> Result<(), String> {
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
    let _ = tab_create_sync(app, target, folder_id)?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn tab_reopen_closed(app: AppHandle) -> Result<(), String> {
    run_tab_cmd(move || tab_reopen_closed_sync(app)).await
}

pub(crate) fn tab_reopen_closed_sync(app: AppHandle) -> Result<(), String> {
    let reopened = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.reopen_closed())
        .map_err(|e| e.to_string())?;
    let Some(tab) = reopened else {
        return Ok(());
    };
    if !tab.url.is_empty() {
        navigate_sync(app, tab.url)?;
    } else {
        let next_zoom = saved_zoom(&app, "");
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(t) = store.get_mut(tab.id) {
                t.zoom = next_zoom;
            }
        }
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
    }
    Ok(())
}

fn destroy_tab_webview(app: &AppHandle, id: u64, had_webview: bool) {
    if let Ok(mut guard) = app.state::<FilterState>().0.lock() {
        guard.gate.clear_if_tab(id);
    }
    let label = tabs::TabStore::webview_label(id);
    let webview = app.get_webview(&label);
    if had_webview || webview.is_some() {
        content_blocker::remove_webview(&label);
        remove_native_webview(&label);
        if let Some(webview) = webview {
            let _ = webview.close();
        }
    }
}

fn force_close_tab(app: AppHandle, id: u64) -> Result<(), String> {
    let closed = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.close(id))
        .map_err(|e| e.to_string())?;
    let Some(result) = closed else {
        return Ok(());
    };
    destroy_tab_webview(&app, id, result.closed_had_webview);
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, result.active_tab_id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
pub(crate) async fn tab_unload(app: AppHandle, id: u64) -> Result<(), String> {
    run_tab_cmd(move || tab_unload_sync(app, id)).await
}

pub(crate) fn tab_unload_sync(app: AppHandle, id: u64) -> Result<(), String> {
    let unloaded = app
        .state::<TabsState>()
        .0
        .lock()
        .map(|mut store| store.unload(id))
        .map_err(|e| e.to_string())?;
    let Some(result) = unloaded else {
        return Ok(());
    };
    destroy_tab_webview(&app, id, result.closed_had_webview);
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        show_only_active_tab(&app, &window, result.active_tab_id);
    }
    emit_tabs_snapshot(&app);
    Ok(())
}

#[tauri::command]
pub(crate) async fn tab_remove(app: AppHandle, id: u64) -> Result<(), String> {
    run_tab_cmd(move || tab_remove_sync(app, id)).await
}

pub(crate) fn tab_remove_sync(app: AppHandle, id: u64) -> Result<(), String> {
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
    force_close_tab(app, id)
}

#[tauri::command]
pub(crate) async fn tab_close(app: AppHandle, id: u64) -> Result<(), String> {
    run_tab_cmd(move || tab_close_sync(app, id)).await
}

pub(crate) fn tab_close_sync(app: AppHandle, id: u64) -> Result<(), String> {
    let meta = app
        .state::<TabsState>()
        .0
        .lock()
        .ok()
        .and_then(|store| {
            store
                .get(id)
                .map(|t| (t.pinned, t.folder_id.is_some(), !t.url.trim().is_empty()))
        });
    let Some((is_pinned, in_folder, has_url)) = meta else {
        return Ok(());
    };
    if is_pinned {
        return Ok(());
    }
    if in_folder && has_url {
        return tab_unload_sync(app, id);
    }
    force_close_tab(app, id)
}

#[tauri::command]
pub(crate) async fn navigate(app: AppHandle, url: String) -> Result<(), String> {
    run_tab_cmd(move || navigate_sync(app, url)).await
}

pub(crate) fn navigate_sync(app: AppHandle, url: String) -> Result<(), String> {
    let tab_id = active_tab_id(&app).ok_or_else(|| "no active tab".to_string())?;
    if is_blank_url(&url) {
        let next_zoom = saved_zoom(&app, "");
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url.clear();
                tab.title.clear();
                tab.loading = false;
                tab.can_go_back = false;
                tab.can_go_forward = false;
                tab.unloaded = false;
                tab.favicon = None;
                tab.zoom = next_zoom;
            }
        }
        if let Some(window) = app.get_window(WINDOW_LABEL) {
            sync_layout(&app, &window);
        }
        emit_tabs_snapshot(&app);
        return Ok(());
    }
    if let Some(internal) = normalize_internal_url(&url) {
        let next_zoom = saved_zoom(&app, internal);
        if let Ok(mut store) = app.state::<TabsState>().0.lock() {
            if let Some(tab) = store.get_mut(tab_id) {
                tab.url = internal.to_string();
                tab.title = internal_tab_title(internal).to_string();
                tab.loading = false;
                tab.can_go_back = false;
                tab.can_go_forward = false;
                tab.unloaded = false;
                tab.zoom = next_zoom;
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
    let next_zoom = saved_zoom(&app, target.as_str());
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
                tab.zoom = next_zoom;
            }
        }
        apply_webview_zoom(&content, next_zoom);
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

    if let Ok(mut store) = app.state::<TabsState>().0.lock() {
        if let Some(tab) = store.get_mut(tab_id) {
            tab.zoom = next_zoom;
            if was_internal {
                tab.url = target.to_string();
                tab.title.clear();
                tab.loading = true;
            }
        }
    }
    let window = app
        .get_window(WINDOW_LABEL)
        .ok_or_else(|| "window not found".to_string())?;
    if was_internal {
        sync_layout(&app, &window);
    }
    create_tab_webview(&app, &window, tab_id, target)
}

#[tauri::command]
pub(crate) fn go_back(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(content) = active_tab_webview(&app) else {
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
pub(crate) fn go_forward(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(content) = active_tab_webview(&app) else {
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
pub(crate) fn reload(app: AppHandle) -> Result<(), String> {
    if active_tab_is_internal(&app) {
        return Ok(());
    }
    let Some(content) = active_tab_webview(&app) else {
        return Ok(());
    };
    content.reload().map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub(crate) async fn clipboard_read_text(app: AppHandle) -> Result<String, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
        cb.request_text(move |_, text| {
            let _ = tx.send(text.map(|s| s.to_string()).unwrap_or_default());
        });
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(2)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub(crate) async fn clipboard_read_text(_app: AppHandle) -> Result<String, String> {
    Err("unsupported".to_string())
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub(crate) async fn clipboard_write_text(app: AppHandle, text: String) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
        cb.set_text(&text);
        cb.store();
        let _ = tx.send(());
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(2)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
pub(crate) async fn clipboard_write_text(_app: AppHandle, _text: String) -> Result<(), String> {
    Err("unsupported".to_string())
}

#[tauri::command]
pub(crate) async fn import_detect_browsers(
) -> Result<Vec<crate::import_export::DetectedBrowserProfile>, String> {
    tauri::async_runtime::spawn_blocking(crate::import_export::detect_browser_profiles)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) async fn import_bookmarks_from_file(
    app: AppHandle,
    path: Option<String>,
) -> Result<crate::import_export::BookmarkImportResult, String> {
    let target_path = match path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let app_pick = app.clone();
            let picked = tauri::async_runtime::spawn_blocking(move || {
                crate::import_export::pick_file_dialog(
                    &app_pick,
                    "Import Bookmarks".to_string(),
                    "Bookmarks (HTML, JSON)".to_string(),
                    vec!["*.html".to_string(), "*.htm".to_string(), "*.json".to_string()],
                    None,
                )
            })
            .await
            .map_err(|e| e.to_string())??;
            match picked {
                Some(p) => p,
                None => {
                    return Ok(crate::import_export::BookmarkImportResult {
                        added: 0,
                        skipped: 0,
                        canceled: true,
                    });
                }
            }
        }
    };

    let items = tauri::async_runtime::spawn_blocking(move || {
        let raw = crate::import_export::read_import_file(&target_path)?;
        crate::import_export::parse_bookmarks_auto(&raw)
    })
    .await
    .map_err(|e| e.to_string())??;

    let (added, skipped) = app
        .state::<LibraryState>()
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .import_bookmarks(items.into_iter().map(|b| (b.url, b.title)));

    if added > 0 {
        crate::emit_library_snapshot(&app);
    }
    Ok(crate::import_export::BookmarkImportResult {
        added,
        skipped,
        canceled: false,
    })
}

#[tauri::command]
pub(crate) async fn import_bookmarks_from_browser(
    app: AppHandle,
    profile_id: String,
) -> Result<crate::import_export::BookmarkImportResult, String> {
    let items = tauri::async_runtime::spawn_blocking(move || {
        crate::import_export::load_browser_bookmarks(&profile_id)
    })
    .await
    .map_err(|e| e.to_string())??;

    let (added, skipped) = app
        .state::<LibraryState>()
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .import_bookmarks(items.into_iter().map(|b| (b.url, b.title)));

    if added > 0 {
        crate::emit_library_snapshot(&app);
    }
    Ok(crate::import_export::BookmarkImportResult {
        added,
        skipped,
        canceled: false,
    })
}

#[tauri::command]
pub(crate) async fn export_bookmarks_html(
    app: AppHandle,
    path: Option<String>,
) -> Result<crate::import_export::BookmarkExportResult, String> {
    let bookmarks = app
        .state::<LibraryState>()
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .list_bookmarks();

    let target_path = match path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let app_pick = app.clone();
            let picked = tauri::async_runtime::spawn_blocking(move || {
                crate::import_export::pick_file_dialog(
                    &app_pick,
                    "Export Bookmarks".to_string(),
                    "HTML Bookmarks".to_string(),
                    vec!["*.html".to_string(), "*.htm".to_string()],
                    Some("mirlum-bookmarks.html".to_string()),
                )
            })
            .await
            .map_err(|e| e.to_string())??;
            match picked {
                Some(p) => p,
                None => {
                    return Ok(crate::import_export::BookmarkExportResult {
                        exported: 0,
                        path: String::new(),
                        canceled: true,
                    });
                }
            }
        }
    };

    let exported = bookmarks.len();
    let path_display = target_path.to_string_lossy().to_string();
    let html = crate::import_export::export_bookmarks_to_html(&bookmarks);
    tauri::async_runtime::spawn_blocking(move || std::fs::write(&target_path, html))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;

    Ok(crate::import_export::BookmarkExportResult {
        exported,
        path: path_display,
        canceled: false,
    })
}

#[tauri::command]
pub(crate) async fn import_cookies_from_file(
    app: AppHandle,
    path: Option<String>,
) -> Result<crate::import_export::CookieImportResult, String> {
    if crate::is_incognito(&app) {
        return Err("Cookie import is disabled in incognito mode".to_string());
    }
    let target_path = match path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let app_pick = app.clone();
            let picked = tauri::async_runtime::spawn_blocking(move || {
                crate::import_export::pick_file_dialog(
                    &app_pick,
                    "Import Cookies".to_string(),
                    "Cookies (TXT, JSON)".to_string(),
                    vec!["*.txt".to_string(), "*.json".to_string()],
                    None,
                )
            })
            .await
            .map_err(|e| e.to_string())??;
            match picked {
                Some(p) => p,
                None => {
                    return Ok(crate::import_export::CookieImportResult {
                        imported: 0,
                        skipped: 0,
                        failed: 0,
                        canceled: true,
                    });
                }
            }
        }
    };

    let now = crate::import_export::now_unix_i64();
    let (cookies, skipped) = tauri::async_runtime::spawn_blocking(move || {
        let raw = crate::import_export::read_import_file(&target_path)?;
        crate::import_export::parse_cookies_auto(&raw, now)
    })
    .await
    .map_err(|e| e.to_string())??;

    let app_apply = app.clone();
    let (imported, failed) = tauri::async_runtime::spawn_blocking(move || {
        crate::import_export::apply_cookies_webkit(&app_apply, cookies)
    })
    .await
    .map_err(|e| e.to_string())??;

    Ok(crate::import_export::CookieImportResult {
        imported,
        skipped,
        failed,
        canceled: false,
    })
}

#[cfg(test)]
mod tests {
    use super::detect_window_controls_mode;

    #[test]
    fn detects_window_controls_mode_across_platforms_and_wms() {
        assert_eq!(
            detect_window_controls_mode(true, &[("HYPRLAND_INSTANCE_SIGNATURE", "abc")]),
            "full"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("HYPRLAND_INSTANCE_SIGNATURE", "abc")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("SWAYSOCK", "/run/sway.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("I3SOCK", "/run/i3.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("NIRI_SOCKET", "/run/niri.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("BSPWM_SOCKET", "/tmp/bspwm.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("RIVER_SOCKET", "/run/river.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("UMBRIEL_SOCKET", "/run/umbriel.sock")]),
            "close-only"
        );
        assert_eq!(
            detect_window_controls_mode(false, &[("SWAYSOCK", "   ")]),
            "full"
        );

        for wm in [
            "Hyprland",
            "Hyprland:wlroots",
            "HYPRLAND-GIT",
            "sway",
            "sway:wlroots",
            "i3",
            "ubuntu:i3-wm",
            "bspwm",
            "awesome",
            "dwm",
            "river",
            "niri",
            "umbriel",
        ] {
            for key in [
                "XDG_CURRENT_DESKTOP",
                "XDG_SESSION_DESKTOP",
                "DESKTOP_SESSION",
                "WINDOW_MANAGER",
            ] {
                assert_eq!(
                    detect_window_controls_mode(false, &[(key, wm)]),
                    "close-only",
                    "expected close-only for {key}={wm}"
                );
            }
        }

        assert_eq!(
            detect_window_controls_mode(
                false,
                &[("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"), ("WINDOW_MANAGER", "i3")]
            ),
            "close-only"
        );

        for de in ["ubuntu:GNOME", "KDE", "plasma", "XFCE", "X-Cinnamon", "MATE", "Budgie:GNOME", "LXQt", "COSMIC"] {
            assert_eq!(
                detect_window_controls_mode(false, &[("XDG_CURRENT_DESKTOP", de)]),
                "full",
                "expected full for XDG_CURRENT_DESKTOP={de}"
            );
        }

        assert_eq!(detect_window_controls_mode(false, &[]), "full");
        assert_eq!(detect_window_controls_mode(false, &[("XDG_CURRENT_DESKTOP", "unknown")]), "full");
    }
}
