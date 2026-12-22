use serde::Deserialize;
use tauri::AppHandle;

#[cfg(target_os = "linux")]
use serde::Serialize;
#[cfg(target_os = "linux")]
use tauri::{Emitter, Manager};

#[cfg(target_os = "linux")]
use crate::native_popup::{
    apply_theme, bind_pointer_hover, create_popover, resolve_theme, set_popover_anchor,
    POPOVER_CHROME_X,
};
#[cfg(target_os = "linux")]
use crate::UI_LABEL;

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
const POPUP_MAX_HEIGHT: i32 = 268;

fn clamp_selected_index(selected_index: Option<i32>, len: usize) -> Option<usize> {
    let idx = selected_index?;
    if idx < 0 {
        return None;
    }
    let idx = idx as usize;
    (idx < len).then_some(idx)
}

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
    static POPUP_STATE: std::cell::RefCell<Option<PopupState>> = const { std::cell::RefCell::new(None) };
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
pub(crate) fn hide_on_main() {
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
    use gtk::prelude::{
        BoxExt, ContainerExt, EventBoxExt, ImageExt, LabelExt, ListBoxRowExt, StyleContextExt,
        WidgetExt, WidgetExtManual,
    };

    let row = gtk::ListBoxRow::new();
    row.set_can_focus(false);
    row.set_selectable(false);
    row.set_activatable(false);
    row.style_context().add_class("mirlum-popup-row");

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
    hbox.set_height_request(34);

    let icon = gtk::Image::from_icon_name(Some(icon_name_for(item)), gtk::IconSize::Menu);
    icon.set_pixel_size(14);
    icon.style_context().add_class("mirlum-popup-icon");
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
    title.style_context().add_class("mirlum-popup-row-title");
    text_box.pack_start(&title, false, false, 0);

    if !item.url.is_empty() {
        let url = gtk::Label::new(Some(item.url.as_str()));
        url.set_xalign(0.0);
        url.set_ellipsize(gtk::pango::EllipsizeMode::End);
        url.set_single_line_mode(true);
        url.set_hexpand(true);
        url.style_context().add_class("mirlum-popup-row-url");
        text_box.pack_start(&url, true, true, 0);
    }

    hbox.pack_start(&text_box, true, true, 0);

    if let Some(badge_text) = item.badge.as_deref().filter(|b| !b.is_empty()) {
        let badge = gtk::Label::new(Some(badge_text));
        badge.set_xalign(1.0);
        badge.set_single_line_mode(true);
        badge.style_context().add_class("mirlum-popup-badge");
        hbox.pack_end(&badge, false, false, 0);
    }

    event_box.add(&hbox);
    row.add(&event_box);
    bind_pointer_hover(&event_box, Some(row.clone()));

    let emit_app = app.clone();
    event_box.connect_button_press_event(move |_, ev| {
        if ev.event_type() != gdk::EventType::ButtonPress || ev.button() != 1 {
            return glib::Propagation::Proceed;
        }
        let mods = ev.state();
        let new_tab = mods.contains(gdk::ModifierType::CONTROL_MASK)
            || mods.contains(gdk::ModifierType::META_MASK);
        let next_app = emit_app.clone();
        hide_on_main();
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
    use gtk::prelude::{Cast, ContainerExt, ListBoxExt, PopoverExt, ScrolledWindowExt, WidgetExt};

    POPUP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>()) {
                state.popover.set_relative_to(Some(ui_view));
            }
            return;
        }

        let (popover, card) = create_popover(ui_view, false, false);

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

        scrolled.add(&listbox);
        card.add(&scrolled);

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
            hide_on_main();
            return;
        }
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        crate::native_popup::hide_all_toolbar_popups_on_main();
        ensure_popup_state(&ui_view);

        let next_selected = clamp_selected_index(selected_index, items.len());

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

            let rect_tuple =
                set_popover_anchor(&state.popover, &ui_view, x, y, width, MIN_POPUP_WIDTH);
            if state.last_rect != rect_tuple {
                let inner_w = (rect_tuple.2 - POPOVER_CHROME_X).max(120);
                state.scrolled.set_min_content_width(inner_w);
                state.listbox.set_size_request(inner_w, -1);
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
        hide_on_main();
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_suggestions_popup(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::clamp_selected_index;

    #[test]
    fn clamps_selected_index_safely() {
        assert_eq!(clamp_selected_index(None, 4), None);
        assert_eq!(clamp_selected_index(Some(-1), 4), None);
        assert_eq!(clamp_selected_index(Some(0), 4), Some(0));
        assert_eq!(clamp_selected_index(Some(3), 4), Some(3));
        assert_eq!(clamp_selected_index(Some(4), 4), None);
        assert_eq!(clamp_selected_index(Some(0), 0), None);
    }
}
