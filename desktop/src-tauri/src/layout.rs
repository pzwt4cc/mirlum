#[cfg(target_os = "linux")]
use std::collections::HashMap;

use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Webview, Window};

use crate::{
    active_tab_is_internal, bookmarks_bar_visible, clamp_zoom, hide_all_tabs, overlay_heights,
    overlay_popup_open, settings, tab_position, toolbar_collapsed, SettingsState, TabsState,
    ToolbarCustomizing, UiOverlay, UI_LABEL,
};
#[cfg(target_os = "linux")]
use crate::{is_blank_url, is_internal_url, tabs};

pub const TAB_BAR_HEIGHT: f64 = 36.0;
pub const TOOLBAR_HEIGHT: f64 = 44.0;
pub const BOOKMARKS_BAR_HEIGHT: f64 = 32.0;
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

fn snap_nonneg(value: f64, min: f64) -> f64 {
    if !value.is_finite() {
        return min;
    }
    value.round().max(min)
}

pub fn compute_layout(
    width: f64,
    height: f64,
    position: settings::TabPosition,
    overlay: f64,
    bottom_overlay: f64,
    full_ui: bool,
    collapsed_toolbar: bool,
    bookmarks_bar: bool,
) -> Layout {
    let width = snap_nonneg(width, 1.0);
    let bookmarks_extra = if bookmarks_bar { BOOKMARKS_BAR_HEIGHT } else { 0.0 };
    if full_ui {
        let height = snap_nonneg(height, TOOLBAR_HEIGHT);
        return Layout {
            ui_width: width,
            ui_height: height,
            content_x: 0.0,
            content_y: height,
            content_width: 0.0,
            content_height: 0.0,
        };
    }
    let overlay = snap_nonneg(overlay, 0.0);
    let bottom_overlay = snap_nonneg(bottom_overlay, 0.0);
    match position {
        settings::TabPosition::Top => {
            let base = if collapsed_toolbar {
                TAB_BAR_HEIGHT
            } else {
                CHROME_TOP_HEIGHT
            } + bookmarks_extra;
            let height = snap_nonneg(height, base);
            let content_y = (base + overlay).min(height);
            let ui_height = if bottom_overlay > 0.0 {
                height
            } else {
                content_y
            };
            Layout {
                ui_width: width,
                ui_height,
                content_x: 0.0,
                content_y,
                content_width: width,
                content_height: (height - content_y - bottom_overlay).max(0.0),
            }
        }
        settings::TabPosition::Left => {
            let base = TOOLBAR_HEIGHT + bookmarks_extra;
            let height = snap_nonneg(height, base);
            let sidebar = SIDEBAR_WIDTH.min(width);
            let content_y = (base + overlay).min(height);
            Layout {
                ui_width: width,
                ui_height: height,
                content_x: sidebar,
                content_y,
                content_width: (width - sidebar).max(0.0),
                content_height: (height - content_y - bottom_overlay).max(0.0),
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
fn theme_bg_css(theme: settings::Theme) -> &'static [u8] {
    match theme {
        settings::Theme::Dark => b"* { background-color: #0f0f0f; background-image: none; }",
        settings::Theme::Light => b"* { background-color: #eeeeec; background-image: none; }",
    }
}

#[cfg(target_os = "linux")]
#[derive(Clone)]
struct GtkOverlayState {
    overlay: gtk::Overlay,
    base: gtk::EventBox,
    content_fixed: gtk::Fixed,
    ui_view: webkit2gtk::WebView,
    ui_on_top: std::rc::Rc<std::cell::Cell<bool>>,
    content_rect: std::rc::Rc<std::cell::Cell<(i32, i32, i32, i32)>>,
}

#[cfg(target_os = "linux")]
thread_local! {
    static NATIVE_WEBVIEWS: std::cell::RefCell<HashMap<String, webkit2gtk::WebView>> = Default::default();
    static LAST_BOUNDS: std::cell::RefCell<HashMap<String, (i32, i32, i32, i32)>> = Default::default();
    static IN_SIZE_ALLOCATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BG_PROVIDER: std::cell::RefCell<Option<gtk::CssProvider>> = const { std::cell::RefCell::new(None) };
    static BG_THEME: std::cell::Cell<Option<settings::Theme>> = const { std::cell::Cell::new(None) };
    static OVERLAY_STATE: std::cell::RefCell<Option<GtkOverlayState>> = const { std::cell::RefCell::new(None) };
}

pub fn overlay_active() -> bool {
    #[cfg(target_os = "linux")]
    {
        return OVERLAY_STATE.with(|slot| slot.borrow().is_some());
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

#[cfg(target_os = "linux")]
fn with_bg_provider(theme: settings::Theme, f: impl FnOnce(&gtk::CssProvider)) {
    use gtk::prelude::CssProviderExt;
    BG_PROVIDER.with(|slot| {
        let mut guard = slot.borrow_mut();
        let provider = guard.get_or_insert_with(gtk::CssProvider::new);
        BG_THEME.with(|cur| {
            if cur.get() != Some(theme) {
                let _ = provider.load_from_data(theme_bg_css(theme));
                cur.set(Some(theme));
            }
        });
        f(provider);
    });
}

#[cfg(target_os = "linux")]
fn apply_provider(widget: &impl gtk::prelude::IsA<gtk::Widget>, provider: &gtk::CssProvider) {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    widget
        .style_context()
        .add_provider(provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}

#[cfg(not(target_os = "linux"))]
pub fn apply_window_bg(_window: &Window, _theme: settings::Theme) {}

#[cfg(target_os = "linux")]
pub fn apply_window_bg(window: &Window, theme: settings::Theme) {
    use gtk::prelude::{Cast, ContainerExt};
    with_bg_provider(theme, |provider| {
        if let Ok(gtk_win) = window.gtk_window() {
            apply_provider(&gtk_win, provider);
        }
        if let Ok(vbox) = window.default_vbox() {
            apply_provider(&vbox, provider);
            let applied_base = OVERLAY_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    apply_provider(&state.base, provider);
                    true
                } else {
                    false
                }
            });
            if !applied_base {
                for child in vbox.children() {
                    if let Ok(fixed) = child.downcast::<gtk::Fixed>() {
                        apply_provider(&fixed, provider);
                    }
                }
            }
        }
    });
}

#[cfg(target_os = "linux")]
pub fn cache_native_webview(label: String, view: webkit2gtk::WebView) {
    use gtk::prelude::{Cast, WidgetExt};
    let theme = BG_THEME.with(|cur| cur.get().unwrap_or(settings::Theme::Dark));
    if !overlay_active() {
        if let Some(parent) = view.parent() {
            if let Ok(fixed) = parent.downcast::<gtk::Fixed>() {
                with_bg_provider(theme, |provider| apply_provider(&fixed, provider));
            }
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
fn gtk_fixed_size() -> Option<(f64, f64)> {
    if !glib::MainContext::default().is_owner() {
        return None;
    }
    use gtk::prelude::{Cast, WidgetExt};
    if let Some(size) = OVERLAY_STATE.with(|slot| {
        let state = slot.borrow();
        let alloc = state.as_ref()?.overlay.allocation();
        if alloc.width() >= 1 && alloc.height() >= 1 {
            Some((alloc.width() as f64, alloc.height() as f64))
        } else {
            None
        }
    }) {
        return Some(size);
    }
    let ui_view = NATIVE_WEBVIEWS.with(|cache| cache.borrow().get(UI_LABEL).cloned())?;
    let fixed = ui_view.parent()?.downcast::<gtk::Fixed>().ok()?;
    let alloc = fixed.allocation();
    if alloc.width() >= 1 && alloc.height() >= 1 {
        Some((alloc.width() as f64, alloc.height() as f64))
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn sync_gtk_fixed_bounds(
    label: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    fixed_origin: Option<(i32, i32)>,
) -> GtkSyncResult {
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
    let (fa_x, fa_y) = fixed_origin.unwrap_or_else(|| {
        let fa = fixed.allocation();
        (fa.x(), fa.y())
    });
    let target = (ix, iy, iw, ih);
    let alloc_x = fa_x + ix;
    let alloc_y = fa_y + iy;
    let prev = LAST_BOUNDS.with(|bounds| bounds.borrow().get(label).copied());
    let cur = wv.allocation();
    let alloc_matches =
        cur.x() == alloc_x && cur.y() == alloc_y && cur.width() == iw && cur.height() == ih;
    if prev == Some(target) && alloc_matches {
        return GtkSyncResult::Unchanged;
    }
    LAST_BOUNDS.with(|bounds| {
        bounds.borrow_mut().insert(label.to_string(), target);
    });
    let pos_changed = prev
        .map(|(px, py, _, _)| px != ix || py != iy)
        .unwrap_or(true);
    let size_changed = prev
        .map(|(_, _, pw, ph)| pw != iw || ph != ih)
        .unwrap_or(true);
    if size_changed {
        wv.set_size_request(iw, ih);
    }
    if pos_changed {
        fixed.move_(&wv, ix, iy);
    }
    if !alloc_matches || pos_changed || size_changed {
        wv.size_allocate(&gtk::Allocation::new(alloc_x, alloc_y, iw, ih));
    }
    GtkSyncResult::Updated
}

#[cfg(target_os = "linux")]
fn apply_gtk_overlay_layout(
    layout: &Layout,
    full_ui: bool,
    popup_open: bool,
    overlay_bounds: Option<(i32, i32, i32, i32)>,
) -> Option<(i32, i32)> {
    if !glib::MainContext::default().is_owner() {
        return None;
    }
    use gtk::prelude::{OverlayExt, WidgetExt};
    let state = OVERLAY_STATE.with(|slot| slot.borrow().clone())?;
    let target_ui_on_top = full_ui || popup_open;
    if state.ui_on_top.replace(target_ui_on_top) != target_ui_on_top {
        state
            .overlay
            .reorder_overlay(&state.ui_view, if target_ui_on_top { -1 } else { 0 });
        let top_win = if target_ui_on_top {
            state.ui_view.window()
        } else {
            state.content_fixed.window()
        };
        if let Some(win) = top_win {
            win.raise();
        }
        state.overlay.queue_draw();
    }
    let ov_alloc = state.overlay.allocation();
    let (ox, oy, ow, oh) = overlay_bounds.unwrap_or((
        ov_alloc.x(),
        ov_alloc.y(),
        ov_alloc.width().max(layout.ui_width.round() as i32).max(1),
        ov_alloc.height().max(layout.ui_height.round() as i32).max(1),
    ));
    let ui_alloc = state.ui_view.allocation();
    if ui_alloc.x() != ox || ui_alloc.y() != oy || ui_alloc.width() != ow || ui_alloc.height() != oh {
        state.ui_view.size_allocate(&gtk::Allocation::new(ox, oy, ow, oh));
    }
    let (cx, cy, cw, ch) = if full_ui {
        (0, oh, 0, 0)
    } else {
        (
            layout.content_x.max(0.0).round() as i32,
            layout.content_y.max(0.0).round() as i32,
            layout.content_width.max(0.0).round() as i32,
            layout.content_height.max(0.0).round() as i32,
        )
    };
    let target_content = (cx, cy, cw, ch);
    let prev_content = state.content_rect.replace(target_content);
    let content_alloc = state.content_fixed.allocation();
    let target_ax = ox + cx;
    let target_ay = oy + cy;
    let content_alloc_matches = content_alloc.x() == target_ax
        && content_alloc.y() == target_ay
        && content_alloc.width() == cw
        && content_alloc.height() == ch;
    if prev_content != target_content || !content_alloc_matches {
        state
            .content_fixed
            .size_allocate(&gtk::Allocation::new(target_ax, target_ay, cw, ch));
        state.overlay.queue_draw();
    }
    Some((target_ax, target_ay))
}

#[cfg(target_os = "linux")]
pub fn attach_gtk_size_allocate(window: &Window, app: AppHandle) {
    use gtk::prelude::{BoxExt, Cast, ContainerExt, OverlayExt, WidgetExt};
    use gtk::OverlaySignals;

    let Ok(vbox) = window.default_vbox() else {
        return;
    };
    let maybe_fixed = vbox
        .children()
        .into_iter()
        .find_map(|child| child.downcast::<gtk::Fixed>().ok());
    let maybe_ui = NATIVE_WEBVIEWS.with(|cache| cache.borrow().get(UI_LABEL).cloned());

    let target_widget: gtk::Widget = if let (Some(content_fixed), Some(ui_view)) = (maybe_fixed.clone(), maybe_ui) {
        if ui_view.parent().as_ref() == Some(content_fixed.upcast_ref::<gtk::Widget>()) {
            let ui_widget = ui_view.clone().upcast::<gtk::Widget>();
            let fixed_widget = content_fixed.clone().upcast::<gtk::Widget>();
            content_fixed.remove(&ui_widget);
            vbox.remove(&fixed_widget);

            let overlay = gtk::Overlay::new();
            overlay.set_hexpand(true);
            overlay.set_vexpand(true);

            let base = gtk::EventBox::new();
            base.set_hexpand(true);
            base.set_vexpand(true);
            let theme = BG_THEME.with(|cur| cur.get().unwrap_or(settings::Theme::Dark));
            with_bg_provider(theme, |provider| apply_provider(&base, provider));

            ui_view.set_size_request(0, 0);
            ui_view.set_hexpand(true);
            ui_view.set_vexpand(true);
            content_fixed.set_hexpand(false);
            content_fixed.set_vexpand(false);

            overlay.add(&base);
            overlay.add_overlay(&ui_view);
            overlay.add_overlay(&content_fixed);
            overlay.reorder_overlay(&ui_view, 0);
            vbox.pack_start(&overlay, true, true, 0);

            base.show();
            ui_view.show();
            content_fixed.show();
            overlay.show();

            let ui_on_top = std::rc::Rc::new(std::cell::Cell::new(false));
            let content_rect = std::rc::Rc::new(std::cell::Cell::new((0, 0, 0, 0)));
            let ui_for_pos = ui_widget.clone();
            let fixed_for_pos = fixed_widget.clone();
            let rect_for_pos = content_rect.clone();
            overlay.connect_get_child_position(move |ov, child| {
                if child == &ui_for_pos {
                    let a = ov.allocation();
                    return Some(gtk::Rectangle::new(0, 0, a.width().max(1), a.height().max(1)));
                }
                if child == &fixed_for_pos {
                    let (cx, cy, cw, ch) = rect_for_pos.get();
                    return Some(gtk::Rectangle::new(cx, cy, cw.max(0), ch.max(0)));
                }
                None
            });

            let overlay_upcast = overlay.clone().upcast::<gtk::Widget>();
            OVERLAY_STATE.with(|slot| {
                *slot.borrow_mut() = Some(GtkOverlayState {
                    overlay,
                    base,
                    content_fixed,
                    ui_view,
                    ui_on_top,
                    content_rect,
                });
            });
            overlay_upcast
        } else {
            content_fixed.upcast()
        }
    } else if let Some(fixed) = maybe_fixed {
        fixed.upcast()
    } else {
        vbox.upcast()
    };

    target_widget.connect_size_allocate(move |_widget, alloc| {
        if IN_SIZE_ALLOCATE.with(|flag| flag.replace(true)) {
            return;
        }
        let width = alloc.width().max(0) as f64;
        let height = alloc.height().max(0) as f64;
        if width >= 1.0 && height >= 1.0 {
            let maybe_state = (|| {
                let settings_state = app.state::<SettingsState>();
                let current_settings = settings_state.0.try_lock().ok()?.get();
                let position = current_settings.tab_position;
                let customizing = app
                    .state::<ToolbarCustomizing>()
                    .0
                    .load(std::sync::atomic::Ordering::Acquire);
                let collapsed_toolbar = position == settings::TabPosition::Top
                    && !customizing
                    && current_settings.toolbar_layout.is_empty();
                let overlay_state = app.state::<UiOverlay>();
                let (overlay, bottom_overlay, popup_open) = *overlay_state.0.try_lock().ok()?;
                let tabs_state = app.state::<TabsState>();
                let tabs_guard = tabs_state.0.try_lock().ok()?;
                let active_id = tabs_guard.active_id();
                let active_blank = tabs_guard
                    .active()
                    .map(|tab| is_blank_url(&tab.url))
                    .unwrap_or(false);
                let full_ui = tabs_guard
                    .active()
                    .map(|tab| is_internal_url(&tab.url) || is_blank_url(&tab.url))
                    .unwrap_or(false);
                let bookmarks_bar = match current_settings.bookmarks_bar_mode {
                    settings::BookmarksBarMode::Always => true,
                    settings::BookmarksBarMode::NewTab => active_blank,
                    settings::BookmarksBarMode::Hidden => false,
                };
                Some((position, overlay, bottom_overlay, popup_open, active_id, full_ui, collapsed_toolbar, bookmarks_bar))
            })();
            if let Some((position, overlay, bottom_overlay, popup_open, active_id, full_ui, collapsed_toolbar, bookmarks_bar)) = maybe_state {
                let origin = Some((alloc.x(), alloc.y()));
                let layout = compute_layout(
                    width,
                    height,
                    position,
                    overlay,
                    bottom_overlay,
                    full_ui,
                    collapsed_toolbar,
                    bookmarks_bar,
                );
                let ov_bounds = Some((alloc.x(), alloc.y(), alloc.width().max(1), alloc.height().max(1)));
                if let Some(content_origin) = apply_gtk_overlay_layout(&layout, full_ui, popup_open, ov_bounds) {
                    if !full_ui {
                        let label = tabs::TabStore::webview_label(active_id);
                        let _ = sync_gtk_fixed_bounds(
                            &label,
                            0.0,
                            0.0,
                            layout.content_width,
                            layout.content_height,
                            Some(content_origin),
                        );
                    }
                } else {
                    let _ = sync_gtk_fixed_bounds(
                        UI_LABEL,
                        0.0,
                        0.0,
                        layout.ui_width,
                        layout.ui_height,
                        origin,
                    );
                    if !full_ui {
                        let label = tabs::TabStore::webview_label(active_id);
                        let _ = sync_gtk_fixed_bounds(
                            &label,
                            layout.content_x,
                            layout.content_y,
                            layout.content_width,
                            layout.content_height,
                            origin,
                        );
                    }
                }
            }
        }
        IN_SIZE_ALLOCATE.with(|flag| flag.set(false));
    });
}

#[cfg(not(target_os = "linux"))]
pub fn attach_gtk_size_allocate(_window: &Window, _app: AppHandle) {}

pub fn apply_webview_bounds(
    webview: &Webview,
    label: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    let x = x.max(0.0);
    let y = y.max(0.0);
    let width = width.max(0.0);
    let height = height.max(0.0);
    #[cfg(target_os = "linux")]
    if sync_gtk_fixed_bounds(label, x, y, width, height, None) != GtkSyncResult::NotFixed {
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

fn current_container_size(window: &Window) -> (f64, f64) {
    #[cfg(target_os = "linux")]
    if let Some(size) = gtk_fixed_size() {
        return size;
    }
    let size = window
        .inner_size()
        .unwrap_or_default()
        .to_logical::<f64>(normalize_scale(window));
    (size.width, size.height)
}

pub fn logical_layout(app: &AppHandle, window: &Window) -> Layout {
    let (width, height) = current_container_size(window);
    let (top_overlay, bottom_overlay) = overlay_heights(app);
    compute_layout(
        width,
        height,
        tab_position(app),
        top_overlay,
        bottom_overlay,
        active_tab_is_internal(app),
        toolbar_collapsed(app),
        bookmarks_bar_visible(app),
    )
}

pub fn sync_layout_for_size(app: &AppHandle, window: &Window, width: f64, height: f64) {
    let full_ui = active_tab_is_internal(app);
    let (top_overlay, bottom_overlay) = overlay_heights(app);
    let popup_open = overlay_popup_open(app);
    let layout = compute_layout(
        width,
        height,
        tab_position(app),
        top_overlay,
        bottom_overlay,
        full_ui,
        toolbar_collapsed(app),
        bookmarks_bar_visible(app),
    );
    #[cfg(target_os = "linux")]
    let content_origin = apply_gtk_overlay_layout(&layout, full_ui, popup_open, None);
    #[cfg(not(target_os = "linux"))]
    let _ = popup_open;
    #[cfg(target_os = "linux")]
    let used_overlay = content_origin.is_some();
    #[cfg(not(target_os = "linux"))]
    let used_overlay = false;
    if !used_overlay {
        if let Some(ui) = window.get_webview(UI_LABEL) {
            apply_webview_bounds(&ui, UI_LABEL, 0.0, 0.0, layout.ui_width, layout.ui_height);
        }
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
            #[cfg(target_os = "linux")]
            if let Some(origin) = content_origin {
                if sync_gtk_fixed_bounds(
                    &label,
                    0.0,
                    0.0,
                    layout.content_width,
                    layout.content_height,
                    Some(origin),
                ) != GtkSyncResult::NotFixed
                {
                    return;
                }
            }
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
    let (width, height) = current_container_size(window);
    sync_layout_for_size(app, window, width, height);
}

#[cfg(test)]
mod tests {
    use super::{
        compute_layout, BOOKMARKS_BAR_HEIGHT, CHROME_TOP_HEIGHT, SIDEBAR_WIDTH, TAB_BAR_HEIGHT,
        TOOLBAR_HEIGHT,
    };
    use crate::settings::TabPosition;

    #[test]
    fn computes_top_and_left_tab_layouts() {
        let top = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 0.0, false, false, false);
        assert_eq!(top.ui_width, 1200.0);
        assert_eq!(top.ui_height, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_x, 0.0);
        assert_eq!(top.content_y, CHROME_TOP_HEIGHT);
        assert_eq!(top.content_width, 1200.0);
        assert_eq!(top.content_height, 800.0 - CHROME_TOP_HEIGHT);
        assert_eq!(top.content_x + top.content_width, top.ui_width);
        assert_eq!(top.content_y + top.content_height, 800.0);

        let top_bm = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 0.0, false, false, true);
        assert_eq!(top_bm.ui_height, CHROME_TOP_HEIGHT + BOOKMARKS_BAR_HEIGHT);
        assert_eq!(top_bm.content_y, CHROME_TOP_HEIGHT + BOOKMARKS_BAR_HEIGHT);
        assert_eq!(top_bm.content_height, 800.0 - CHROME_TOP_HEIGHT - BOOKMARKS_BAR_HEIGHT);

        let left = compute_layout(1200.0, 800.0, TabPosition::Left, 200.0, 0.0, false, false, false);
        assert_eq!(left.ui_width, 1200.0);
        assert_eq!(left.ui_height, 800.0);
        assert_eq!(left.content_x, SIDEBAR_WIDTH);
        assert_eq!(left.content_y, TOOLBAR_HEIGHT + 200.0);
        assert_eq!(left.content_width, 1200.0 - SIDEBAR_WIDTH);
        assert_eq!(left.content_height, 800.0 - TOOLBAR_HEIGHT - 200.0);
        assert_eq!(left.content_x + left.content_width, left.ui_width);
        assert_eq!(left.content_y + left.content_height, left.ui_height);

        let left_bm = compute_layout(1200.0, 800.0, TabPosition::Left, 0.0, 0.0, false, false, true);
        assert_eq!(left_bm.content_x, SIDEBAR_WIDTH);
        assert_eq!(left_bm.content_y, TOOLBAR_HEIGHT + BOOKMARKS_BAR_HEIGHT);
        assert_eq!(left_bm.content_height, 800.0 - TOOLBAR_HEIGHT - BOOKMARKS_BAR_HEIGHT);

        let collapsed = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 0.0, false, true, false);
        assert_eq!(collapsed.ui_height, TAB_BAR_HEIGHT);
        assert_eq!(collapsed.content_y, TAB_BAR_HEIGHT);
        assert_eq!(collapsed.content_height, 800.0 - TAB_BAR_HEIGHT);

        let collapsed_bm = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 0.0, false, true, true);
        assert_eq!(collapsed_bm.ui_height, TAB_BAR_HEIGHT + BOOKMARKS_BAR_HEIGHT);
        assert_eq!(collapsed_bm.content_y, TAB_BAR_HEIGHT + BOOKMARKS_BAR_HEIGHT);

        let left_collapsed = compute_layout(1200.0, 800.0, TabPosition::Left, 0.0, 0.0, false, true, false);
        assert_eq!(left_collapsed.content_y, TOOLBAR_HEIGHT);

        let internal = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 0.0, true, false, true);
        assert_eq!(internal.ui_width, 1200.0);
        assert_eq!(internal.ui_height, 800.0);
        assert_eq!(internal.content_height, 0.0);

        let top_bottom = compute_layout(1200.0, 800.0, TabPosition::Top, 0.0, 44.0, false, false, false);
        assert_eq!(top_bottom.ui_height, 800.0);
        assert_eq!(top_bottom.content_y, CHROME_TOP_HEIGHT);
        assert_eq!(top_bottom.content_height, 800.0 - CHROME_TOP_HEIGHT - 44.0);

        let left_bottom = compute_layout(1200.0, 800.0, TabPosition::Left, 0.0, 44.0, false, false, false);
        assert_eq!(left_bottom.ui_height, 800.0);
        assert_eq!(left_bottom.content_y, TOOLBAR_HEIGHT);
        assert_eq!(left_bottom.content_height, 800.0 - TOOLBAR_HEIGHT - 44.0);
    }

    #[test]
    fn keeps_content_y_at_base_when_no_docked_overlay() {
        for (pos, collapsed, bookmarks, expected_y) in [
            (TabPosition::Top, false, false, CHROME_TOP_HEIGHT),
            (TabPosition::Top, false, true, CHROME_TOP_HEIGHT + BOOKMARKS_BAR_HEIGHT),
            (TabPosition::Top, true, false, TAB_BAR_HEIGHT),
            (TabPosition::Left, false, false, TOOLBAR_HEIGHT),
            (TabPosition::Left, false, true, TOOLBAR_HEIGHT + BOOKMARKS_BAR_HEIGHT),
        ] {
            let lay = compute_layout(1200.0, 800.0, pos, 0.0, 0.0, false, collapsed, bookmarks);
            assert_eq!(lay.content_y, expected_y);
            assert_eq!(lay.content_height, 800.0 - expected_y);
        }
    }

    #[test]
    fn snaps_fractional_sizes_without_gaps_or_overlap() {
        for (w, h, overlay) in [
            (1199.4_f64, 799.6_f64, 0.0_f64),
            (1200.6, 800.4, 45.7),
            (933.333, 622.666, 12.4),
            (1024.5, 768.5, 210.5),
        ] {
            let rw = w.round();
            let rh = h.round();

            let top = compute_layout(w, h, TabPosition::Top, overlay, 0.0, false, false, false);
            assert_eq!(top.ui_width.fract(), 0.0);
            assert_eq!(top.ui_height.fract(), 0.0);
            assert_eq!(top.content_x.fract(), 0.0);
            assert_eq!(top.content_y.fract(), 0.0);
            assert_eq!(top.content_width.fract(), 0.0);
            assert_eq!(top.content_height.fract(), 0.0);
            assert_eq!(top.content_x + top.content_width, rw);
            assert_eq!(top.content_y + top.content_height, rh);

            let left = compute_layout(w, h, TabPosition::Left, overlay, 0.0, false, false, false);
            assert_eq!(left.content_x.fract(), 0.0);
            assert_eq!(left.content_y.fract(), 0.0);
            assert_eq!(left.content_width.fract(), 0.0);
            assert_eq!(left.content_height.fract(), 0.0);
            assert_eq!(left.content_x + left.content_width, rw);
            assert_eq!(left.content_y + left.content_height, rh);
        }
    }

    #[test]
    fn handles_tiny_negative_and_non_finite_dimensions() {
        for (w, h, ov) in [
            (0.0, 0.0, 0.0),
            (-10.0, -5.0, -3.0),
            (f64::NAN, f64::NAN, f64::NAN),
            (100.0, 50.0, 500.0),
        ] {
            for pos in [TabPosition::Top, TabPosition::Left] {
                let lay = compute_layout(w, h, pos, ov, 0.0, false, false, false);
                assert!(lay.ui_width >= 1.0);
                assert!(lay.content_x >= 0.0);
                assert!(lay.content_y >= 0.0);
                assert!(lay.content_width >= 0.0);
                assert!(lay.content_height >= 0.0);
                assert_eq!(lay.content_x + lay.content_width, lay.ui_width);
            }
        }
    }
}
