#[cfg(target_os = "linux")]
use std::collections::HashMap;

use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Webview, Window};

#[cfg(target_os = "linux")]
use crate::{is_blank_url, is_internal_url, tabs};
use crate::{
    active_tab_is_internal, clamp_ui_scale, clamp_zoom, hide_all_tabs, overlay_height, settings,
    tab_position, ui_scale, SettingsState, TabsState, UiOverlay, UI_LABEL,
};

pub const TAB_BAR_HEIGHT: f64 = 36.0;
pub const TOOLBAR_HEIGHT: f64 = 44.0;
pub const CHROME_TOP_HEIGHT: f64 = TAB_BAR_HEIGHT + TOOLBAR_HEIGHT;
pub const SIDEBAR_WIDTH: f64 = 228.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub ui_width: f64,
    pub ui_height: f64,
    pub content_x: f64,
    pub content_y: f64,
    pub content_width: f64,
    pub content_height: f64,
}

pub fn compute_layout(
    width: f64,
    height: f64,
    position: settings::TabPosition,
    overlay: f64,
    full_ui: bool,
    scale: f64,
) -> Layout {
    let scale = clamp_ui_scale(scale);
    let tab_bar_h = (TAB_BAR_HEIGHT * scale).round();
    let toolbar_h = (TOOLBAR_HEIGHT * scale).round();
    let chrome_top_h = tab_bar_h + toolbar_h;
    let sidebar_w = (SIDEBAR_WIDTH * scale).round();
    let scaled_overlay = (overlay.max(0.0) * scale).round();
    let width = width.max(1.0);
    if full_ui {
        let height = height.max(toolbar_h);
        return Layout {
            ui_width: width,
            ui_height: height,
            content_x: 0.0,
            content_y: height,
            content_width: 0.0,
            content_height: 0.0,
        };
    }
    match position {
        settings::TabPosition::Top => {
            let height = height.max(chrome_top_h);
            let ui_height = (chrome_top_h + scaled_overlay).min(height);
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
            let height = height.max(toolbar_h);
            let sidebar = sidebar_w.min(width);
            let content_y = (toolbar_h + scaled_overlay).min(height);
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

pub fn apply_webview_zoom(webview: &Webview, factor: f64) {
    let clamped = clamp_zoom(factor);
    #[cfg(target_os = "linux")]
    {
        let _ = webview.with_webview(move |platform| {
            use webkit2gtk::WebViewExt;
            platform.inner().set_zoom_level(clamped);
        });
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (webview, clamped);
    }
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

#[cfg(not(target_os = "linux"))]
pub fn apply_window_dark_bg(_window: &Window) {}

#[cfg(target_os = "linux")]
pub fn apply_window_dark_bg(window: &Window) {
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
pub fn cache_native_webview(label: String, view: webkit2gtk::WebView) {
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
pub fn remove_native_webview(label: &str) {
    NATIVE_WEBVIEWS.with(|cache| {
        cache.borrow_mut().remove(label);
    });
    LAST_BOUNDS.with(|bounds| {
        bounds.borrow_mut().remove(label);
    });
}

#[cfg(not(target_os = "linux"))]
pub fn remove_native_webview(_label: &str) {}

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
pub fn attach_gtk_size_allocate(window: &Window, app: AppHandle) {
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
                let cfg = settings_state.0.try_lock().ok()?.get();
                let overlay_state = app.state::<UiOverlay>();
                let overlay = *overlay_state.0.try_lock().ok()?;
                let tabs_state = app.state::<TabsState>();
                let tabs_guard = tabs_state.0.try_lock().ok()?;
                let active_id = tabs_guard.active_id();
                let full_ui = tabs_guard
                    .active()
                    .map(|tab| is_internal_url(&tab.url) || is_blank_url(&tab.url))
                    .unwrap_or(false);
                Some((cfg.tab_position, cfg.ui_scale, overlay, active_id, full_ui))
            })();
            if let Some((position, scale, overlay, active_id, full_ui)) = maybe_state {
                let layout = compute_layout(width, height, position, overlay, full_ui, scale);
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
pub fn attach_gtk_size_allocate(_window: &Window, _app: AppHandle) {}

pub fn apply_webview_bounds(webview: &Webview, label: &str, x: f64, y: f64, width: f64, height: f64) {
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

pub fn normalize_scale(window: &Window) -> f64 {
    let scale = window.scale_factor().unwrap_or(1.0);
    if scale > 0.0 && scale.is_finite() {
        scale
    } else {
        1.0
    }
}

pub fn logical_layout(app: &AppHandle, window: &Window) -> Layout {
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
        ui_scale(app),
    )
}

pub fn sync_tab_bounds(app: &AppHandle, window: &Window, webview: &Webview) {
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

pub fn sync_layout_for_size(app: &AppHandle, window: &Window, width: f64, height: f64) {
    let full_ui = active_tab_is_internal(app);
    let layout = compute_layout(
        width,
        height,
        tab_position(app),
        overlay_height(app),
        full_ui,
        ui_scale(app),
    );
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
        let label = crate::tabs::TabStore::webview_label(id);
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

pub fn sync_layout(app: &AppHandle, window: &Window) {
    let size = window
        .inner_size()
        .unwrap_or_default()
        .to_logical::<f64>(normalize_scale(window));
    sync_layout_for_size(app, window, size.width, size.height);
}

#[cfg(test)]
mod tests {
    use super::{compute_layout, CHROME_TOP_HEIGHT, SIDEBAR_WIDTH, TOOLBAR_HEIGHT};
    use crate::settings::TabPosition;

    #[test]
    fn computes_top_and_left_tab_layouts() {
        let top = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, false, 1.0);
        assert_eq!(top.ui_width, 1200.0);
        assert_eq!(top.ui_height, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_x, 0.0);
        assert_eq!(top.content_y, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_width, 1200.0);
        assert_eq!(top.content_height, 800.0 - CHROME_TOP_HEIGHT);

        let top_scaled = compute_layout(1200.0, 800.0, TabPosition::Top, 40.0, false, 1.25);
        assert_eq!(top_scaled.ui_height, 150.0);
        assert_eq!(top_scaled.content_y, 150.0);
        assert_eq!(top_scaled.content_height, 650.0);

        let left = compute_layout(1200.0, 800.0, TabPosition::Left, 200.0, false, 1.0);
        assert_eq!(left.ui_width, 1200.0);
        assert_eq!(left.ui_height, 800.0);
        assert_eq!(left.content_x, SIDEBAR_WIDTH);
        assert_eq!(left.content_y, TOOLBAR_HEIGHT + 200.0);
        assert_eq!(left.content_width, 1200.0 - SIDEBAR_WIDTH);
        assert_eq!(left.content_height, 800.0 - TOOLBAR_HEIGHT - 200.0);

        let left_scaled = compute_layout(1200.0, 800.0, TabPosition::Left, 0.0, false, 1.1);
        assert_eq!(left_scaled.content_x, (SIDEBAR_WIDTH * 1.1_f64).round());
        assert_eq!(left_scaled.content_y, (TOOLBAR_HEIGHT * 1.1_f64).round());

        let internal = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, true, 1.0);
        assert_eq!(internal.ui_width, 1200.0);
        assert_eq!(internal.ui_height, 800.0);
        assert_eq!(internal.content_height, 0.0);

        let tiny = compute_layout(0.0, 0.0, TabPosition::Left, 0.0, false, 1.0);
        assert!(tiny.content_x >= 0.0);
        assert!(tiny.content_y >= 0.0);
        assert!(tiny.content_width >= 0.0);
        assert!(tiny.content_height >= 0.0);
    }
}
