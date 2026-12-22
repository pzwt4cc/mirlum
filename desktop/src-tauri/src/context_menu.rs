#[cfg(target_os = "linux")]
use tauri::AppHandle;

#[cfg(target_os = "linux")]
const MENU_CSS: &[u8] = br#"
window.mirlum-context-menu,
window.mirlum-context-menu decoration {
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
}
menu.mirlum-context-menu {
    background-color: #141414;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 8px;
    padding: 5px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
}
.mirlum-context-menu menuitem {
    border-radius: 5px;
    padding: 6px 12px;
    margin: 1px 0;
    font-size: 13px;
    color: #e6e6e6;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-height: 0;
}
.mirlum-context-menu menuitem:hover {
    background-color: rgba(255, 255, 255, 0.08);
    color: #ffffff;
}
.mirlum-context-menu menuitem:disabled,
.mirlum-context-menu menuitem:disabled label {
    color: #6f6f6f;
}
.mirlum-context-menu menuitem label {
    color: inherit;
    font-size: 13px;
}
.mirlum-context-menu separator {
    background-color: rgba(255, 255, 255, 0.08);
    min-height: 1px;
    margin: 4px 8px;
}
"#;

#[cfg(target_os = "linux")]
thread_local! {
    static MENU_CSS_LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ACTIVE_MENU: std::cell::RefCell<Option<gtk::Menu>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "linux")]
fn ensure_menu_css() {
    MENU_CSS_LOADED.with(|loaded| {
        if loaded.get() {
            return;
        }
        use gtk::prelude::CssProviderExt;
        let Some(screen) = gdk::Screen::default() else {
            return;
        };
        let provider = gtk::CssProvider::new();
        let _ = provider.load_from_data(MENU_CSS);
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        loaded.set(true);
    });
}

#[cfg(target_os = "linux")]
fn stock_action_state(
    context_menu: &webkit2gtk::ContextMenu,
    target: webkit2gtk::ContextMenuAction,
) -> Option<(bool, Option<gtk::gio::Action>)> {
    use gtk::prelude::ActionExt;
    use webkit2gtk::{ContextMenuExt, ContextMenuItemExt};
    for item in context_menu.items() {
        if item.stock_action() == target {
            let action = item.gaction();
            let enabled = action.as_ref().map(|a| a.is_enabled()).unwrap_or(true);
            return Some((enabled, action));
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn add_item<F>(menu: &gtk::Menu, label: &str, sensitive: bool, on_activate: F)
where
    F: Fn() + 'static,
{
    use gtk::prelude::{GtkMenuItemExt, MenuShellExt, WidgetExt};
    let item = gtk::MenuItem::with_label(label);
    item.set_sensitive(sensitive);
    item.connect_activate(move |_| on_activate());
    menu.append(&item);
}

#[cfg(target_os = "linux")]
fn add_separator(menu: &gtk::Menu) {
    use gtk::prelude::MenuShellExt;
    let sep = gtk::SeparatorMenuItem::new();
    menu.append(&sep);
}

#[cfg(target_os = "linux")]
fn copy_to_clipboard(text: &str) {
    let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
    clipboard.set_text(text);
    clipboard.store();
}

#[cfg(target_os = "linux")]
fn search_selection(view: &webkit2gtk::WebView, app: &AppHandle) {
    use webkit2gtk::WebViewExt;
    let app_clone = app.clone();
    view.evaluate_javascript(
        "window.getSelection().toString()",
        None,
        None,
        None::<&gtk::gio::Cancellable>,
        move |res| {
            let Ok(value) = res else {
                return;
            };
            let query = value.to_string();
            let trimmed = query.trim();
            if trimmed.is_empty() {
                return;
            }
            let engine = crate::search_engine(&app_clone);
            if let Some(url) = crate::resolve_target_url(trimmed, engine) {
                let target = url.to_string();
                let next_app = app_clone.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_create(next_app, Some(target), None);
                });
            }
        },
    );
}

#[cfg(target_os = "linux")]
fn trigger_action_or_download(
    view: &webkit2gtk::WebView,
    action: Option<gtk::gio::Action>,
    uri: &str,
) {
    use gtk::prelude::ActionExt;
    use webkit2gtk::WebViewExt;
    if let Some(act) = action {
        act.activate(None);
    } else {
        let _ = view.download_uri(uri);
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn attach(view: &webkit2gtk::WebView, app: AppHandle) {
    use gtk::prelude::{GtkMenuExt, StyleContextExt, WidgetExt};
    use webkit2gtk::{ContextMenuAction, HitTestResultExt, SettingsExt, WebInspectorExt, WebViewExt};

    ensure_menu_css();
    view.connect_context_menu(move |wv, context_menu, event, hit| {
        use gtk::prelude::MenuShellExt;
        let menu = gtk::Menu::builder().attach_widget(wv).build();
        menu.style_context().add_class("mirlum-context-menu");
        if let Some(toplevel) = menu.toplevel() {
            toplevel.style_context().add_class("mirlum-context-menu");
            if let Some(visual) = toplevel.screen().and_then(|s| {
                if s.is_composited() {
                    s.rgba_visual()
                } else {
                    None
                }
            }) {
                toplevel.set_visual(Some(&visual));
                toplevel.set_app_paintable(true);
            }
        }

        let link_uri = if hit.context_is_link() {
            hit.link_uri().map(|g| g.to_string())
        } else {
            None
        };
        let image_uri = if hit.context_is_image() {
            hit.image_uri().map(|g| g.to_string())
        } else {
            None
        };
        let is_editable = hit.context_is_editable();
        let is_selection = hit.context_is_selection();

        let mut has_section = false;

        if let Some(uri) = link_uri {
            let app_new = app.clone();
            let uri_new = uri.clone();
            add_item(&menu, "Open Link in New Tab", true, move || {
                let next_app = app_new.clone();
                let target = uri_new.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_create(next_app, Some(target), None);
                });
            });
            let wv_open = wv.clone();
            let uri_open = uri.clone();
            add_item(&menu, "Open Link", true, move || {
                wv_open.load_uri(&uri_open);
            });
            let uri_copy = uri.clone();
            add_item(&menu, "Copy Link Address", true, move || {
                copy_to_clipboard(&uri_copy);
            });
            let dl_action = stock_action_state(context_menu, ContextMenuAction::DownloadLinkToDisk)
                .and_then(|(enabled, act)| if enabled { act } else { None });
            let wv_dl = wv.clone();
            add_item(&menu, "Save Link As", true, move || {
                trigger_action_or_download(&wv_dl, dl_action.clone(), &uri);
            });
            has_section = true;
        }

        if let Some(uri) = image_uri {
            if has_section {
                add_separator(&menu);
            }
            let app_img = app.clone();
            let uri_new = uri.clone();
            add_item(&menu, "Open Image in New Tab", true, move || {
                let next_app = app_img.clone();
                let target = uri_new.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_create(next_app, Some(target), None);
                });
            });
            let uri_copy = uri.clone();
            add_item(&menu, "Copy Image Address", true, move || {
                copy_to_clipboard(&uri_copy);
            });
            let dl_action = stock_action_state(context_menu, ContextMenuAction::DownloadImageToDisk)
                .and_then(|(enabled, act)| if enabled { act } else { None });
            let wv_dl = wv.clone();
            add_item(&menu, "Save Image", true, move || {
                trigger_action_or_download(&wv_dl, dl_action.clone(), &uri);
            });
            has_section = true;
        }

        if is_editable {
            if has_section {
                add_separator(&menu);
            }
            let can_cut = stock_action_state(context_menu, ContextMenuAction::Cut)
                .map(|(enabled, _)| enabled)
                .unwrap_or(is_selection);
            let can_copy = stock_action_state(context_menu, ContextMenuAction::Copy)
                .map(|(enabled, _)| enabled)
                .unwrap_or(is_selection);
            let can_paste = stock_action_state(context_menu, ContextMenuAction::Paste)
                .map(|(enabled, _)| enabled)
                .unwrap_or(true);
            let wv_cut = wv.clone();
            add_item(&menu, "Cut", can_cut, move || {
                wv_cut.execute_editing_command("Cut");
            });
            let wv_copy = wv.clone();
            add_item(&menu, "Copy", can_copy, move || {
                wv_copy.execute_editing_command("Copy");
            });
            let wv_paste = wv.clone();
            add_item(&menu, "Paste", can_paste, move || {
                wv_paste.execute_editing_command("Paste");
            });
            let wv_all = wv.clone();
            add_item(&menu, "Select All", true, move || {
                wv_all.execute_editing_command("SelectAll");
            });
            has_section = true;
        } else if is_selection {
            if has_section {
                add_separator(&menu);
            }
            let wv_copy = wv.clone();
            add_item(&menu, "Copy", true, move || {
                wv_copy.execute_editing_command("Copy");
            });
            let wv_search = wv.clone();
            let app_search = app.clone();
            add_item(&menu, "Search Selection", true, move || {
                search_selection(&wv_search, &app_search);
            });
            has_section = true;
        }

        if !has_section {
            let wv_back = wv.clone();
            add_item(&menu, "Back", wv.can_go_back(), move || {
                wv_back.go_back();
            });
            let wv_fwd = wv.clone();
            add_item(&menu, "Forward", wv.can_go_forward(), move || {
                wv_fwd.go_forward();
            });
            let wv_reload = wv.clone();
            add_item(&menu, "Reload", true, move || {
                wv_reload.reload();
            });
            let app_find = app.clone();
            add_item(&menu, "Find in Page", true, move || {
                crate::focus_find(&app_find);
            });
        }

        add_separator(&menu);
        let wv_inspect = wv.clone();
        add_item(&menu, "Inspect Element", true, move || {
            if let Some(settings) = WebViewExt::settings(&wv_inspect) {
                if !settings.enables_developer_extras() {
                    settings.set_enable_developer_extras(true);
                }
            }
            if let Some(inspector) = wv_inspect.inspector() {
                inspector.show();
            }
        });

        menu.connect_deactivate(|deactivated| {
            let target = deactivated.clone();
            glib::idle_add_local_once(move || {
                ACTIVE_MENU.with(|slot| {
                    if slot.borrow().as_ref() == Some(&target) {
                        slot.borrow_mut().take();
                    }
                });
            });
        });
        menu.show_all();
        menu.popup_at_pointer(Some(event));
        ACTIVE_MENU.with(|slot| {
            *slot.borrow_mut() = Some(menu);
        });
        true
    });
}
