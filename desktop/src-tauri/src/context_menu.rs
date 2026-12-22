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
    background-color: #1e1e1e;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 6px;
    padding: 6px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
}
.mirlum-context-menu menuitem {
    border-radius: 3px;
    padding: 5px 10px;
    margin: 0;
    font-size: 12px;
    color: #eaeaea;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-height: 18px;
}
.mirlum-context-menu menuitem:hover {
    background-color: #242424;
    color: #eaeaea;
}
.mirlum-context-menu menuitem:disabled,
.mirlum-context-menu menuitem:disabled label {
    color: #6e6e6e;
}
.mirlum-context-menu menuitem label {
    color: inherit;
    font-size: 12px;
}
.mirlum-context-menu separator {
    background-color: rgba(255, 255, 255, 0.07);
    min-height: 1px;
    margin: 4px 6px;
}
.mirlum-context-menu menuitem.mirlum-menu-header,
.mirlum-context-menu menuitem.mirlum-menu-header:disabled,
.mirlum-context-menu menuitem.mirlum-menu-header label,
.mirlum-context-menu menuitem.mirlum-menu-header:disabled label {
    color: #9a9a9a;
    font-size: 11px;
    font-weight: 500;
    padding: 4px 10px 4px;
    min-height: 16px;
}
.mirlum-context-menu menuitem.mirlum-folder-item {
    padding: 5px 8px 5px 10px;
    min-height: 22px;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-active {
    background-color: #2c2c2c;
    color: #f0f0f0;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-active:hover {
    background-color: #343434;
    color: #f0f0f0;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-unloaded label {
    color: #8a8a8a;
}
.mirlum-context-menu .mirlum-folder-dot {
    color: #b8b8b8;
    font-size: 11px;
    min-width: 10px;
}
.mirlum-context-menu .mirlum-folder-close {
    color: #7d7d7d;
    font-size: 13px;
    padding: 0 2px;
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
    background-color: #f7f7f5;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.16);
    border-radius: 6px;
    padding: 6px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.14);
}
.mirlum-context-menu menuitem {
    border-radius: 3px;
    padding: 5px 10px;
    margin: 0;
    font-size: 12px;
    color: #1a1a1a;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-height: 18px;
}
.mirlum-context-menu menuitem:hover {
    background-color: #dcdcd8;
    color: #1a1a1a;
}
.mirlum-context-menu menuitem:disabled,
.mirlum-context-menu menuitem:disabled label {
    color: #7a7a7a;
}
.mirlum-context-menu menuitem label {
    color: inherit;
    font-size: 12px;
}
.mirlum-context-menu separator {
    background-color: rgba(0, 0, 0, 0.08);
    min-height: 1px;
    margin: 4px 6px;
}
.mirlum-context-menu menuitem.mirlum-menu-header,
.mirlum-context-menu menuitem.mirlum-menu-header:disabled,
.mirlum-context-menu menuitem.mirlum-menu-header label,
.mirlum-context-menu menuitem.mirlum-menu-header:disabled label {
    color: #666666;
    font-size: 11px;
    font-weight: 500;
    padding: 4px 10px 4px;
    min-height: 16px;
}
.mirlum-context-menu menuitem.mirlum-folder-item {
    padding: 5px 8px 5px 10px;
    min-height: 22px;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-active {
    background-color: #e0e0dc;
    color: #141414;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-active:hover {
    background-color: #d6d6d2;
    color: #141414;
}
.mirlum-context-menu menuitem.mirlum-folder-item.is-unloaded label {
    color: #7a7a7a;
}
.mirlum-context-menu .mirlum-folder-dot {
    color: #4a4a4a;
    font-size: 11px;
    min-width: 10px;
}
.mirlum-context-menu .mirlum-folder-close {
    color: #7a7a7a;
    font-size: 13px;
    padding: 0 2px;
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
fn build_menu(attach_widget: &impl gtk::prelude::IsA<gtk::Widget>) -> gtk::Menu {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    let menu = gtk::Menu::builder().attach_widget(attach_widget).build();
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
    menu
}

#[cfg(target_os = "linux")]
pub(crate) fn close_active_menu() {
    use gtk::prelude::GtkMenuExt;
    ACTIVE_MENU.with(|slot| {
        if let Some(menu) = slot.borrow_mut().take() {
            menu.popdown();
        }
    });
}

#[derive(serde::Deserialize)]
pub(crate) struct FolderPopupItem {
    pub id: u64,
    pub label: String,
    pub active: bool,
    pub unloaded: bool,
    pub close_tooltip: String,
}

#[cfg(target_os = "linux")]
pub(crate) fn show_folder_popup(
    app: &AppHandle,
    folder_id: u64,
    folder_name: String,
    items: Vec<FolderPopupItem>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> bool {
    use gtk::prelude::{
        BoxExt, ContainerExt, GtkMenuExt, GtkMenuItemExt, LabelExt, MenuShellExt,
        StyleContextExt, WidgetExt,
    };
    use tauri::Emitter;

    let Some(ui) = app.get_webview(crate::UI_LABEL) else {
        return false;
    };
    let app_for_menu = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        let (_, theme) = current_lang_theme(&app_for_menu);
        apply_theme(theme);
        close_active_menu();

        let menu = build_menu(&ui_view);

        let header = gtk::MenuItem::with_label(&folder_name);
        header.set_sensitive(false);
        header.style_context().add_class("mirlum-menu-header");
        menu.append(&header);

        if !items.is_empty() {
            add_separator(&menu);
        }

        for entry in items {
            let item = gtk::MenuItem::new();
            item.style_context().add_class("mirlum-folder-item");
            if entry.active {
                item.style_context().add_class("is-active");
            }
            if entry.unloaded {
                item.style_context().add_class("is-unloaded");
            }
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let dot = gtk::Label::new(Some(if entry.active { "•" } else { "" }));
            dot.style_context().add_class("mirlum-folder-dot");
            dot.set_width_chars(1);
            let label = gtk::Label::new(Some(&entry.label));
            label.set_xalign(0.0);
            label.set_hexpand(true);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_max_width_chars(30);
            let close = gtk::Label::new(Some("×"));
            close.style_context().add_class("mirlum-folder-close");
            row.pack_start(&dot, false, false, 0);
            row.pack_start(&label, true, true, 0);
            row.pack_end(&close, false, false, 0);
            item.add(&row);
            item.set_tooltip_text(Some(&entry.close_tooltip));

            let tab_id = entry.id;
            let app_switch = app_for_menu.clone();
            item.connect_activate(move |_| {
                let next_app = app_switch.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_switch(next_app, tab_id);
                });
            });

            let app_close = app_for_menu.clone();
            let menu_close = menu.clone();
            item.connect_button_release_event(move |widget, event| {
                let btn = event.button();
                let alloc = widget.allocation();
                let on_close = btn == 1 && event.position().0 >= alloc.width() as f64 - 28.0;
                if btn == 2 || on_close {
                    let next_app = app_close.clone();
                    glib::idle_add_local_once(move || {
                        let _ = crate::commands::tab_close(next_app, tab_id);
                    });
                    menu_close.popdown();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });

            menu.append(&item);
        }

        let app_deactivate = app_for_menu.clone();
        menu.connect_deactivate(move |deactivated| {
            let target = deactivated.clone();
            let emit_app = app_deactivate.clone();
            glib::idle_add_local_once(move || {
                let was_active = ACTIVE_MENU.with(|slot| {
                    if slot.borrow().as_ref() == Some(&target) {
                        slot.borrow_mut().take();
                        true
                    } else {
                        false
                    }
                });
                if target.attach_widget().is_some() {
                    target.detach();
                }
                if was_active {
                    let _ = emit_app.emit_to(crate::UI_LABEL, "folder-menu-closed", folder_id);
                }
            });
        });

        menu.show_all();
        if let Some(gdk_win) = ui_view.window() {
            let rect = gdk::Rectangle::new(
                x.round() as i32,
                y.round() as i32,
                width.round().max(1.0) as i32,
                height.round().max(1.0) as i32,
            );
            let trigger = gtk::current_event();
            menu.popup_at_rect(
                &gdk_win,
                &rect,
                gdk::Gravity::SouthWest,
                gdk::Gravity::NorthWest,
                trigger.as_ref(),
            );
        }
        ACTIVE_MENU.with(|slot| {
            *slot.borrow_mut() = Some(menu);
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn close_active_menu() {}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_folder_popup(
    _app: &tauri::AppHandle,
    _folder_id: u64,
    _folder_name: String,
    _items: Vec<FolderPopupItem>,
    _x: f64,
    _y: f64,
    _width: f64,
    _height: f64,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn attach(view: &webkit2gtk::WebView, app: AppHandle) {
    use gtk::prelude::{GtkMenuExt, MenuShellExt, WidgetExt};
    use webkit2gtk::{ContextMenuAction, HitTestResultExt, SettingsExt, WebInspectorExt, WebViewExt};

    let (_, initial_theme) = current_lang_theme(&app);
    apply_theme(initial_theme);

    view.connect_context_menu(move |wv, context_menu, event, hit| {
        let (lang, theme) = current_lang_theme(&app);
        apply_theme(theme);
        let labels = labels_for(lang);

        let menu = build_menu(wv);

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
