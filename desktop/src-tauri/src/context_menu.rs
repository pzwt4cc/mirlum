#[cfg(target_os = "linux")]
use tauri::{AppHandle, Manager};

#[cfg(target_os = "linux")]
use crate::settings::{Language, Theme};
#[cfg(target_os = "linux")]
use crate::SettingsState;

#[cfg(target_os = "linux")]
const MENU_CSS_DARK: &[u8] = br#"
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
const MENU_CSS_LIGHT: &[u8] = br#"
window.mirlum-context-menu,
window.mirlum-context-menu decoration {
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
}
menu.mirlum-context-menu {
    background-color: #f4f4f2;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.11);
    border-radius: 8px;
    padding: 5px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.14);
}
.mirlum-context-menu menuitem {
    border-radius: 5px;
    padding: 6px 12px;
    margin: 1px 0;
    font-size: 13px;
    color: #1e1e1e;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-height: 0;
}
.mirlum-context-menu menuitem:hover {
    background-color: rgba(0, 0, 0, 0.06);
    color: #111111;
}
.mirlum-context-menu menuitem:disabled,
.mirlum-context-menu menuitem:disabled label {
    color: #929292;
}
.mirlum-context-menu menuitem label {
    color: inherit;
    font-size: 13px;
}
.mirlum-context-menu separator {
    background-color: rgba(0, 0, 0, 0.08);
    min-height: 1px;
    margin: 4px 8px;
}
"#;

#[cfg(target_os = "linux")]
struct MenuLabels {
    open_link_new_tab: &'static str,
    open_link: &'static str,
    copy_link_address: &'static str,
    save_link_as: &'static str,
    open_image_new_tab: &'static str,
    copy_image_address: &'static str,
    save_image: &'static str,
    cut: &'static str,
    copy: &'static str,
    paste: &'static str,
    select_all: &'static str,
    search_selection: &'static str,
    back: &'static str,
    forward: &'static str,
    reload: &'static str,
    find_in_page: &'static str,
    inspect_element: &'static str,
}

#[cfg(target_os = "linux")]
fn labels_for(lang: Language) -> MenuLabels {
    match lang {
        Language::En => MenuLabels {
            open_link_new_tab: "Open Link in New Tab",
            open_link: "Open Link",
            copy_link_address: "Copy Link Address",
            save_link_as: "Save Link As",
            open_image_new_tab: "Open Image in New Tab",
            copy_image_address: "Copy Image Address",
            save_image: "Save Image",
            cut: "Cut",
            copy: "Copy",
            paste: "Paste",
            select_all: "Select All",
            search_selection: "Search Selection",
            back: "Back",
            forward: "Forward",
            reload: "Reload",
            find_in_page: "Find in Page",
            inspect_element: "Inspect Element",
        },
        Language::Ru => MenuLabels {
            open_link_new_tab: "Открыть ссылку в новой вкладке",
            open_link: "Открыть ссылку",
            copy_link_address: "Копировать адрес ссылки",
            save_link_as: "Сохранить ссылку как",
            open_image_new_tab: "Открыть изображение в новой вкладке",
            copy_image_address: "Копировать адрес изображения",
            save_image: "Сохранить изображение",
            cut: "Вырезать",
            copy: "Копировать",
            paste: "Вставить",
            select_all: "Выделить всё",
            search_selection: "Найти выделенное",
            back: "Назад",
            forward: "Вперёд",
            reload: "Обновить",
            find_in_page: "Найти на странице",
            inspect_element: "Исследовать элемент",
        },
        Language::Uk => MenuLabels {
            open_link_new_tab: "Відкрити посилання у новій вкладці",
            open_link: "Відкрити посилання",
            copy_link_address: "Копіювати адресу посилання",
            save_link_as: "Зберегти посилання як",
            open_image_new_tab: "Відкрити зображення у новій вкладці",
            copy_image_address: "Копіювати адресу зображення",
            save_image: "Зберегти зображення",
            cut: "Вирізати",
            copy: "Копіювати",
            paste: "Вставити",
            select_all: "Виділити все",
            search_selection: "Знайти виділене",
            back: "Назад",
            forward: "Вперед",
            reload: "Оновити",
            find_in_page: "Знайти на сторінці",
            inspect_element: "Дослідити елемент",
        },
    }
}

#[cfg(target_os = "linux")]
thread_local! {
    static MENU_CSS_PROVIDER: std::cell::RefCell<Option<gtk::CssProvider>> = const { std::cell::RefCell::new(None) };
    static MENU_THEME: std::cell::Cell<Option<Theme>> = const { std::cell::Cell::new(None) };
    static ACTIVE_MENU: std::cell::RefCell<Option<gtk::Menu>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "linux")]
pub(crate) fn apply_theme(theme: Theme) {
    use gtk::prelude::CssProviderExt;
    let css = match theme {
        Theme::Dark => MENU_CSS_DARK,
        Theme::Light => MENU_CSS_LIGHT,
    };
    MENU_CSS_PROVIDER.with(|slot| {
        let mut guard = slot.borrow_mut();
        let created = guard.is_none();
        let provider = guard.get_or_insert_with(gtk::CssProvider::new);
        MENU_THEME.with(|cur| {
            if cur.get() != Some(theme) {
                let _ = provider.load_from_data(css);
                cur.set(Some(theme));
            }
        });
        if created {
            if let Some(screen) = gdk::Screen::default() {
                gtk::StyleContext::add_provider_for_screen(
                    &screen,
                    provider,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn current_lang_theme(app: &AppHandle) -> (Language, Theme) {
    app.state::<SettingsState>()
        .0
        .lock()
        .map(|store| {
            let s = store.get();
            (s.language, s.theme)
        })
        .unwrap_or((Language::En, Theme::Dark))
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
    use gtk::prelude::{GtkMenuExt, MenuShellExt, StyleContextExt, WidgetExt};
    use webkit2gtk::{ContextMenuAction, HitTestResultExt, SettingsExt, WebInspectorExt, WebViewExt};

    let (_, initial_theme) = current_lang_theme(&app);
    apply_theme(initial_theme);

    view.connect_context_menu(move |wv, context_menu, event, hit| {
        let (lang, theme) = current_lang_theme(&app);
        apply_theme(theme);
        let labels = labels_for(lang);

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
            add_item(&menu, labels.open_link_new_tab, true, move || {
                let next_app = app_new.clone();
                let target = uri_new.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_create(next_app, Some(target), None);
                });
            });
            let wv_open = wv.clone();
            let uri_open = uri.clone();
            add_item(&menu, labels.open_link, true, move || {
                wv_open.load_uri(&uri_open);
            });
            let uri_copy = uri.clone();
            add_item(&menu, labels.copy_link_address, true, move || {
                copy_to_clipboard(&uri_copy);
            });
            let dl_action = stock_action_state(context_menu, ContextMenuAction::DownloadLinkToDisk)
                .and_then(|(enabled, act)| if enabled { act } else { None });
            let wv_dl = wv.clone();
            add_item(&menu, labels.save_link_as, true, move || {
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
            add_item(&menu, labels.open_image_new_tab, true, move || {
                let next_app = app_img.clone();
                let target = uri_new.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_create(next_app, Some(target), None);
                });
            });
            let uri_copy = uri.clone();
            add_item(&menu, labels.copy_image_address, true, move || {
                copy_to_clipboard(&uri_copy);
            });
            let dl_action = stock_action_state(context_menu, ContextMenuAction::DownloadImageToDisk)
                .and_then(|(enabled, act)| if enabled { act } else { None });
            let wv_dl = wv.clone();
            add_item(&menu, labels.save_image, true, move || {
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
            add_item(&menu, labels.cut, can_cut, move || {
                wv_cut.execute_editing_command("Cut");
            });
            let wv_copy = wv.clone();
            add_item(&menu, labels.copy, can_copy, move || {
                wv_copy.execute_editing_command("Copy");
            });
            let wv_paste = wv.clone();
            add_item(&menu, labels.paste, can_paste, move || {
                wv_paste.execute_editing_command("Paste");
            });
            let wv_all = wv.clone();
            add_item(&menu, labels.select_all, true, move || {
                wv_all.execute_editing_command("SelectAll");
            });
            has_section = true;
        } else if is_selection {
            if has_section {
                add_separator(&menu);
            }
            let wv_copy = wv.clone();
            add_item(&menu, labels.copy, true, move || {
                wv_copy.execute_editing_command("Copy");
            });
            let wv_search = wv.clone();
            let app_search = app.clone();
            add_item(&menu, labels.search_selection, true, move || {
                search_selection(&wv_search, &app_search);
            });
            has_section = true;
        }

        if !has_section {
            let wv_back = wv.clone();
            add_item(&menu, labels.back, wv.can_go_back(), move || {
                wv_back.go_back();
            });
            let wv_fwd = wv.clone();
            add_item(&menu, labels.forward, wv.can_go_forward(), move || {
                wv_fwd.go_forward();
            });
            let wv_reload = wv.clone();
            add_item(&menu, labels.reload, true, move || {
                wv_reload.reload();
            });
            let app_find = app.clone();
            add_item(&menu, labels.find_in_page, true, move || {
                crate::focus_find(&app_find);
            });
        }

        add_separator(&menu);
        let wv_inspect = wv.clone();
        add_item(&menu, labels.inspect_element, true, move || {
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
