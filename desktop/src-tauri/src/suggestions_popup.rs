use serde::Deserialize;
use tauri::AppHandle;

#[cfg(target_os = "linux")]
use serde::Serialize;
#[cfg(target_os = "linux")]
use tauri::{Emitter, Manager};

#[cfg(target_os = "linux")]
use crate::settings::Theme;
#[cfg(target_os = "linux")]
use crate::{SettingsState, UI_LABEL};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct SuggestionPopupItem {
    pub(crate) title: String,
    pub(crate) url: String,
    pub(crate) kind: String,
    #[serde(default)]
    pub(crate) is_bookmark: bool,
    #[serde(default)]
    pub(crate) badge: Option<String>,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct SuggestionPickPayload {
    index: usize,
    new_tab: bool,
}

const MAX_POPUP_ITEMS: usize = 10;
const MIN_POPUP_WIDTH: i32 = 160;
const POPOVER_CHROME_X: i32 = 14;
const POPOVER_TAIL_OFFSET: i32 = 10;
const POPUP_MAX_HEIGHT: i32 = 268;

fn clamp_selected_index(selected_index: Option<i32>, len: usize) -> Option<usize> {
    let idx = selected_index?;
    if idx < 0 {
        return None;
    }
    let idx = idx as usize;
    (idx < len).then_some(idx)
}

fn compute_popover_rect(x: f64, y: f64, width: f64) -> (i32, i32, i32) {
    let ix = if x.is_finite() { x.round() as i32 } else { 0 };
    let iy = if y.is_finite() {
        (y.round() as i32 - POPOVER_TAIL_OFFSET - 1).max(0)
    } else {
        0
    };
    let iw = if width.is_finite() {
        (width.round() as i32).max(MIN_POPUP_WIDTH)
    } else {
        MIN_POPUP_WIDTH
    };
    (ix, iy, iw)
}

#[cfg(target_os = "linux")]
const POPUP_CSS_DARK: &[u8] = br#"
popover.mirlum-suggestions-popover,
popover.background.mirlum-suggestions-popover,
popover.mirlum-suggestions-popover:backdrop,
popover.background.mirlum-suggestions-popover:backdrop {
    background: none;
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 0;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover arrow,
popover.mirlum-suggestions-popover > arrow {
    min-width: 0;
    min-height: 0;
    background: none;
    background-color: transparent;
    border: none;
    box-shadow: none;
}
popover.mirlum-suggestions-popover .mirlum-suggestions-card {
    background-color: #1e1e1e;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 10px;
    padding: 6px;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover scrolledwindow,
popover.mirlum-suggestions-popover list,
popover.mirlum-suggestions-popover viewport {
    background-color: transparent;
    background-image: none;
    border: none;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover row.mirlum-suggestion-row {
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    border-radius: 5px;
    padding: 0 10px;
    margin: 1px 0;
    min-height: 36px;
    color: #eaeaea;
    box-shadow: none;
}
popover.mirlum-suggestions-popover row.mirlum-suggestion-row.is-hover,
popover.mirlum-suggestions-popover row.mirlum-suggestion-row.is-selected {
    background-color: #2a2a2a;
    border-color: rgba(255, 255, 255, 0.07);
}
popover.mirlum-suggestions-popover .mirlum-suggestion-icon {
    color: #6e6e6e;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-title {
    color: #eaeaea;
    font-size: 13px;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-url {
    color: #6e6e6e;
    font-size: 12px;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-badge {
    color: #6e6e6e;
    font-size: 11px;
}
popover.mirlum-suggestions-popover scrollbar slider {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 4px;
    min-width: 6px;
}
"#;

#[cfg(target_os = "linux")]
const POPUP_CSS_LIGHT: &[u8] = br#"
popover.mirlum-suggestions-popover,
popover.background.mirlum-suggestions-popover,
popover.mirlum-suggestions-popover:backdrop,
popover.background.mirlum-suggestions-popover:backdrop {
    background: none;
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 0;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover arrow,
popover.mirlum-suggestions-popover > arrow {
    min-width: 0;
    min-height: 0;
    background: none;
    background-color: transparent;
    border: none;
    box-shadow: none;
}
popover.mirlum-suggestions-popover .mirlum-suggestions-card {
    background-color: #f7f7f5;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.16);
    border-radius: 10px;
    padding: 6px;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover scrolledwindow,
popover.mirlum-suggestions-popover list,
popover.mirlum-suggestions-popover viewport {
    background-color: transparent;
    background-image: none;
    border: none;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-suggestions-popover row.mirlum-suggestion-row {
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    border-radius: 5px;
    padding: 0 10px;
    margin: 1px 0;
    min-height: 36px;
    color: #1a1a1a;
    box-shadow: none;
}
popover.mirlum-suggestions-popover row.mirlum-suggestion-row.is-hover,
popover.mirlum-suggestions-popover row.mirlum-suggestion-row.is-selected {
    background-color: #d3d3ce;
    border-color: rgba(0, 0, 0, 0.08);
}
popover.mirlum-suggestions-popover .mirlum-suggestion-icon {
    color: #7a7a7a;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-title {
    color: #1a1a1a;
    font-size: 13px;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-url {
    color: #7a7a7a;
    font-size: 12px;
}
popover.mirlum-suggestions-popover .mirlum-suggestion-badge {
    color: #7a7a7a;
    font-size: 11px;
}
popover.mirlum-suggestions-popover scrollbar slider {
    background-color: rgba(0, 0, 0, 0.18);
    border-radius: 4px;
    min-width: 6px;
}
"#;

#[cfg(target_os = "linux")]
struct PopupState {
    popover: gtk::Popover,
    card: gtk::Box,
    scrolled: gtk::ScrolledWindow,
    listbox: gtk::ListBox,
    rows: Vec<gtk::ListBoxRow>,
    items: Vec<SuggestionPopupItem>,
    selected: Option<usize>,
    last_rect: (i32, i32, i32),
}

#[cfg(target_os = "linux")]
thread_local! {
    static CSS_PROVIDER: std::cell::RefCell<Option<gtk::CssProvider>> = const { std::cell::RefCell::new(None) };
    static CSS_THEME: std::cell::Cell<Option<Theme>> = const { std::cell::Cell::new(None) };
    static POPUP_STATE: std::cell::RefCell<Option<PopupState>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "linux")]
fn apply_theme(theme: Theme) {
    use gtk::prelude::CssProviderExt;
    CSS_PROVIDER.with(|slot| {
        let mut guard = slot.borrow_mut();
        let is_new = guard.is_none();
        let provider = guard.get_or_insert_with(gtk::CssProvider::new);
        if is_new {
            if let Some(screen) = gdk::Screen::default() {
                gtk::StyleContext::add_provider_for_screen(
                    &screen,
                    provider,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }
        }
        CSS_THEME.with(|cur| {
            if cur.get() != Some(theme) {
                let css = match theme {
                    Theme::Dark => POPUP_CSS_DARK,
                    Theme::Light => POPUP_CSS_LIGHT,
                };
                let _ = provider.load_from_data(css);
                cur.set(Some(theme));
            }
        });
    });
}

#[cfg(target_os = "linux")]
fn resolve_theme(app: &AppHandle, theme: Option<&str>) -> Theme {
    match theme {
        Some("light") => Theme::Light,
        Some("dark") => Theme::Dark,
        _ => app
            .state::<SettingsState>()
            .0
            .lock()
            .map(|store| store.get().theme)
            .unwrap_or(Theme::Dark),
    }
}

#[cfg(target_os = "linux")]
fn icon_name_for(item: &SuggestionPopupItem) -> &'static str {
    if item.kind == "tab" {
        "document-open-symbolic"
    } else if item.is_bookmark {
        "starred-symbolic"
    } else if item.kind == "search" {
        "system-search-symbolic"
    } else {
        "web-browser-symbolic"
    }
}

#[cfg(target_os = "linux")]
fn hide_popup_on_main() {
    use gtk::prelude::{PopoverExt, WidgetExt};
    POPUP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            if state.popover.is_visible() {
                state.popover.popdown();
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn build_row(app: &AppHandle, index: usize, item: &SuggestionPopupItem) -> gtk::ListBoxRow {
    use gtk::prelude::{BoxExt, ContainerExt, EventBoxExt, ImageExt, LabelExt, ListBoxRowExt, StyleContextExt, WidgetExt, WidgetExtManual};

    let row = gtk::ListBoxRow::new();
    row.set_can_focus(false);
    row.set_selectable(false);
    row.set_activatable(false);
    row.style_context().add_class("mirlum-suggestion-row");

    let event_box = gtk::EventBox::new();
    event_box.set_visible_window(false);
    event_box.set_can_focus(false);
    event_box.set_above_child(true);
    event_box.add_events(
        gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::ENTER_NOTIFY_MASK
            | gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    hbox.set_can_focus(false);
    hbox.set_height_request(36);

    let icon = gtk::Image::from_icon_name(Some(icon_name_for(item)), gtk::IconSize::Menu);
    icon.set_pixel_size(14);
    icon.style_context().add_class("mirlum-suggestion-icon");
    hbox.pack_start(&icon, false, false, 0);

    let text_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    text_box.set_can_focus(false);
    text_box.set_hexpand(true);

    let title_text = if !item.title.is_empty() {
        item.title.as_str()
    } else {
        item.url.as_str()
    };
    let title = gtk::Label::new(Some(title_text));
    title.set_xalign(0.0);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_single_line_mode(true);
    title.style_context().add_class("mirlum-suggestion-title");
    text_box.pack_start(&title, false, false, 0);

    if !item.url.is_empty() {
        let url = gtk::Label::new(Some(item.url.as_str()));
        url.set_xalign(0.0);
        url.set_ellipsize(gtk::pango::EllipsizeMode::End);
        url.set_single_line_mode(true);
        url.set_hexpand(true);
        url.style_context().add_class("mirlum-suggestion-url");
        text_box.pack_start(&url, true, true, 0);
    }

    hbox.pack_start(&text_box, true, true, 0);

    if let Some(badge_text) = item.badge.as_deref().filter(|b| !b.is_empty()) {
        let badge = gtk::Label::new(Some(badge_text));
        badge.set_xalign(1.0);
        badge.set_single_line_mode(true);
        badge.style_context().add_class("mirlum-suggestion-badge");
        hbox.pack_end(&badge, false, false, 0);
    }

    event_box.add(&hbox);
    row.add(&event_box);

    let row_for_enter = row.clone();
    event_box.connect_enter_notify_event(move |eb, _| {
        row_for_enter.style_context().add_class("is-hover");
        if let Some(win) = eb.window() {
            let cursor = gdk::Cursor::from_name(&eb.display(), "pointer");
            win.set_cursor(cursor.as_ref());
        }
        glib::Propagation::Proceed
    });

    let row_for_leave = row.clone();
    event_box.connect_leave_notify_event(move |eb, _| {
        row_for_leave.style_context().remove_class("is-hover");
        if let Some(win) = eb.window() {
            win.set_cursor(None);
        }
        glib::Propagation::Proceed
    });

    let emit_app = app.clone();
    event_box.connect_button_press_event(move |_, ev| {
        if ev.event_type() != gdk::EventType::ButtonPress || ev.button() != 1 {
            return glib::Propagation::Proceed;
        }
        let mods = ev.state();
        let new_tab = mods.contains(gdk::ModifierType::CONTROL_MASK)
            || mods.contains(gdk::ModifierType::META_MASK);
        let next_app = emit_app.clone();
        hide_popup_on_main();
        glib::idle_add_local_once(move || {
            let _ = next_app.emit_to(
                UI_LABEL,
                "suggestions-popup-pick",
                SuggestionPickPayload { index, new_tab },
            );
        });
        glib::Propagation::Stop
    });

    row
}

#[cfg(target_os = "linux")]
fn ensure_popup_state(ui_view: &webkit2gtk::WebView) {
    use gtk::prelude::{Cast, ContainerExt, ListBoxExt, PopoverExt, ScrolledWindowExt, StyleContextExt, WidgetExt};

    POPUP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>()) {
                state.popover.set_relative_to(Some(ui_view));
            }
            return;
        }

        let popover = gtk::Popover::new(Some(ui_view));
        popover.set_modal(false);
        popover.set_can_focus(false);
        popover.set_position(gtk::PositionType::Bottom);
        popover.set_constrain_to(gtk::PopoverConstraint::Window);
        popover
            .style_context()
            .add_class("mirlum-suggestions-popover");

        let scrolled = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
        scrolled.set_can_focus(false);
        scrolled.set_shadow_type(gtk::ShadowType::None);
        scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scrolled.set_propagate_natural_height(true);
        scrolled.set_max_content_height(POPUP_MAX_HEIGHT);

        let listbox = gtk::ListBox::new();
        listbox.set_can_focus(false);
        listbox.set_selection_mode(gtk::SelectionMode::None);
        listbox.set_activate_on_single_click(false);

        let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
        card.set_can_focus(false);
        card.style_context().add_class("mirlum-suggestions-card");

        scrolled.add(&listbox);
        card.add(&scrolled);
        popover.add(&card);

        *slot.borrow_mut() = Some(PopupState {
            popover,
            card,
            scrolled,
            listbox,
            rows: Vec::new(),
            items: Vec::new(),
            selected: None,
            last_rect: (0, 0, 0),
        });
    });
}

#[cfg(target_os = "linux")]
pub(crate) fn show_suggestions_popup(
    app: &AppHandle,
    mut items: Vec<SuggestionPopupItem>,
    selected_index: Option<i32>,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
) -> bool {
    use gtk::prelude::{ContainerExt, PopoverExt, ScrolledWindowExt, StyleContextExt, WidgetExt};

    items.truncate(MAX_POPUP_ITEMS);
    let Some(ui) = app.get_webview(UI_LABEL) else {
        return false;
    };
    let resolved_theme = resolve_theme(app, theme.as_deref());
    let app_for_rows = app.clone();
    let res = ui.with_webview(move |platform| {
        if items.is_empty() {
            hide_popup_on_main();
            return;
        }
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        ensure_popup_state(&ui_view);

        let next_selected = clamp_selected_index(selected_index, items.len());
        let rect_tuple = compute_popover_rect(x, y, width);
        let (rx, ry, rw) = rect_tuple;
        let inner_w = (rw - POPOVER_CHROME_X).max(120);

        POPUP_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(state) = guard.as_mut() else {
                return;
            };

            let items_changed = state.items != items;
            if items_changed {
                for row in state.rows.drain(..) {
                    state.listbox.remove(&row);
                }
                for (idx, item) in items.iter().enumerate() {
                    let row = build_row(&app_for_rows, idx, item);
                    if next_selected == Some(idx) {
                        row.style_context().add_class("is-selected");
                    }
                    state.listbox.add(&row);
                    state.rows.push(row);
                }
                state.items = items;
                state.selected = next_selected;
                state.listbox.show_all();
            } else if state.selected != next_selected {
                if let Some(prev) = state.selected.and_then(|i| state.rows.get(i)) {
                    prev.style_context().remove_class("is-selected");
                }
                if let Some(next) = next_selected.and_then(|i| state.rows.get(i)) {
                    next.style_context().add_class("is-selected");
                }
                state.selected = next_selected;
            }

            if state.last_rect != rect_tuple {
                state.scrolled.set_min_content_width(inner_w);
                state.listbox.set_size_request(inner_w, -1);
                let rect = gdk::Rectangle::new(rx, ry, rw, 1);
                state.popover.set_pointing_to(&rect);
                state.last_rect = rect_tuple;
            }

            if !state.popover.is_visible() {
                state.card.show();
                state.scrolled.show();
                state.listbox.show();
                state.popover.popup();
            }
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_suggestions_popup(
    _app: &AppHandle,
    _items: Vec<SuggestionPopupItem>,
    _selected_index: Option<i32>,
    _x: f64,
    _y: f64,
    _width: f64,
    _theme: Option<String>,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn hide_suggestions_popup(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        hide_popup_on_main();
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_suggestions_popup(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::{clamp_selected_index, compute_popover_rect, MIN_POPUP_WIDTH};

    #[test]
    fn clamps_selected_index_safely() {
        assert_eq!(clamp_selected_index(None, 4), None);
        assert_eq!(clamp_selected_index(Some(-1), 4), None);
        assert_eq!(clamp_selected_index(Some(0), 4), Some(0));
        assert_eq!(clamp_selected_index(Some(3), 4), Some(3));
        assert_eq!(clamp_selected_index(Some(4), 4), None);
        assert_eq!(clamp_selected_index(Some(0), 0), None);
    }

    #[test]
    fn computes_valid_popover_rect() {
        assert_eq!(compute_popover_rect(120.4, 74.6, 540.2), (120, 64, 540));
        assert_eq!(compute_popover_rect(10.0, 5.0, 300.0), (10, 0, 300));
        assert_eq!(
            compute_popover_rect(0.0, 0.0, 20.0),
            (0, 0, MIN_POPUP_WIDTH)
        );
        assert_eq!(
            compute_popover_rect(f64::NAN, f64::INFINITY, f64::NEG_INFINITY),
            (0, 0, MIN_POPUP_WIDTH)
        );
    }
}
