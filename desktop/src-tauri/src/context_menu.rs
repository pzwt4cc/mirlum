#[cfg(target_os = "linux")]
use tauri::{AppHandle, Manager};

#[cfg(target_os = "linux")]
use crate::settings::{Language, Theme};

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
menu.mirlum-folder-menu {
    min-width: 240px;
    border-radius: 10px;
    padding: 6px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.48);
}
menu.mirlum-folder-menu separator {
    background-color: rgba(255, 255, 255, 0.08);
    min-height: 1px;
    margin: 0 6px 4px;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled {
    padding: 6px 10px 8px;
    margin: 0;
    min-height: 18px;
    background-color: transparent;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-title,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-title {
    color: #e4e4e4;
    font-size: 12px;
    font-weight: 600;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-count,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-count {
    color: #828282;
    font-size: 11px;
    font-weight: 500;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item {
    padding: 0 6px 0 10px;
    margin: 1px 0;
    min-height: 34px;
    border-radius: 6px;
    font-size: 13px;
    color: #d6d6d6;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item label {
    font-size: 13px;
    color: inherit;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item:hover {
    background-color: #262626;
    color: #f0f0f0;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active {
    background-color: #2d2d2d;
    color: #f2f2f2;
    box-shadow: inset 2px 0 0 #b8b8b8;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active:hover {
    background-color: #353535;
    color: #ffffff;
}
menu.mirlum-folder-menu .mirlum-folder-row.is-unloaded {
    opacity: 0.52;
}
menu.mirlum-folder-menu .mirlum-folder-favicon {
    border-radius: 3px;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn {
    border-radius: 6px;
    background-color: transparent;
    padding: 0;
    opacity: 0.7;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn.is-close-hover {
    background-color: rgba(255, 255, 255, 0.12);
    opacity: 1;
}
menu.mirlum-ui-context-menu {
    min-width: 196px;
    border-radius: 8px;
    padding: 6px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
}
menu.mirlum-ui-context-menu separator {
    background-color: rgba(255, 255, 255, 0.08);
    min-height: 1px;
    margin: 4px 6px;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item {
    padding: 0 10px;
    min-height: 32px;
    border-radius: 5px;
    font-size: 12px;
    color: #eaeaea;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item label {
    font-size: 12px;
    color: inherit;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:hover:not(:disabled) {
    background-color: #282828;
    color: #f4f4f4;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item.is-danger:hover:not(:disabled) {
    background-color: rgba(180, 90, 90, 0.24);
    color: #f4f4f4;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:disabled {
    opacity: 0.45;
    color: #9e9e9e;
}
window.mirlum-dialog {
    background-color: #1e1e1e;
    color: #eaeaea;
}
.mirlum-dialog-card {
    background-color: #1e1e1e;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 10px;
    padding: 18px 20px 16px;
}
.mirlum-dialog-title {
    color: #f0f0f0;
    font-size: 14px;
    font-weight: 600;
}
.mirlum-dialog-message {
    color: #a8a8a8;
    font-size: 12px;
}
button.mirlum-dialog-btn {
    background-color: #272727;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    color: #e6e6e6;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 12px;
    min-height: 28px;
    box-shadow: none;
    text-shadow: none;
}
button.mirlum-dialog-btn:hover {
    background-color: #323232;
    color: #ffffff;
}
button.mirlum-dialog-btn.is-muted {
    background-color: transparent;
    color: #b5b5b5;
}
button.mirlum-dialog-btn.is-muted:hover {
    background-color: #2a2a2a;
    color: #f0f0f0;
}
button.mirlum-dialog-btn.is-danger {
    background-color: rgba(180, 90, 90, 0.2);
    border-color: rgba(200, 100, 100, 0.36);
    color: #f4d6d6;
}
button.mirlum-dialog-btn.is-danger:hover {
    background-color: rgba(180, 90, 90, 0.34);
    color: #ffffff;
}
"#;

#[cfg(target_os = "linux")]
const MENU_CSS_CRIMSON: &[u8] = br#"
window.mirlum-context-menu,
window.mirlum-context-menu decoration {
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
}
menu.mirlum-context-menu {
    background-color: #221d1c;
    background-image: none;
    border: 1px solid rgba(235, 229, 218, 0.173);
    border-radius: 6px;
    padding: 6px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
}
.mirlum-context-menu menuitem {
    border-radius: 3px;
    padding: 5px 10px;
    margin: 0;
    font-size: 12px;
    color: #ebe5da;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-height: 18px;
}
.mirlum-context-menu menuitem:hover {
    background-color: #2f2928;
    color: #ebe5da;
}
.mirlum-context-menu menuitem:disabled,
.mirlum-context-menu menuitem:disabled label {
    color: #7d756c;
}
.mirlum-context-menu menuitem label {
    color: inherit;
    font-size: 12px;
}
.mirlum-context-menu separator {
    background-color: rgba(235, 229, 218, 0.094);
    min-height: 1px;
    margin: 4px 6px;
}
menu.mirlum-folder-menu {
    min-width: 240px;
    border-radius: 10px;
    padding: 6px;
    border: 1px solid rgba(235, 229, 218, 0.15);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.48);
}
menu.mirlum-folder-menu separator {
    background-color: rgba(235, 229, 218, 0.094);
    min-height: 1px;
    margin: 0 6px 4px;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled {
    padding: 6px 10px 8px;
    margin: 0;
    min-height: 18px;
    background-color: transparent;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-title,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-title {
    color: #ebe5da;
    font-size: 12px;
    font-weight: 600;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-count,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-count {
    color: #8f867d;
    font-size: 11px;
    font-weight: 500;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item {
    padding: 0 6px 0 10px;
    margin: 1px 0;
    min-height: 34px;
    border-radius: 6px;
    font-size: 13px;
    color: #e0d9ce;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item label {
    font-size: 13px;
    color: inherit;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item:hover {
    background-color: #2f2928;
    color: #ebe5da;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active {
    background-color: #3a2527;
    color: #ebe5da;
    box-shadow: inset 2px 0 0 #c93645;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active:hover {
    background-color: #4a2c2f;
    color: #ffffff;
}
menu.mirlum-folder-menu .mirlum-folder-row.is-unloaded {
    opacity: 0.52;
}
menu.mirlum-folder-menu .mirlum-folder-favicon {
    border-radius: 3px;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn {
    border-radius: 6px;
    background-color: transparent;
    padding: 0;
    opacity: 0.7;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn.is-close-hover {
    background-color: rgba(235, 229, 218, 0.15);
    opacity: 1;
}
menu.mirlum-ui-context-menu {
    min-width: 196px;
    border-radius: 8px;
    padding: 6px;
    border: 1px solid rgba(235, 229, 218, 0.173);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
}
menu.mirlum-ui-context-menu separator {
    background-color: rgba(235, 229, 218, 0.094);
    min-height: 1px;
    margin: 4px 6px;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item {
    padding: 0 10px;
    min-height: 32px;
    border-radius: 5px;
    font-size: 12px;
    color: #ebe5da;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item label {
    font-size: 12px;
    color: inherit;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:hover:not(:disabled) {
    background-color: #2f2928;
    color: #ebe5da;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item.is-danger:hover:not(:disabled) {
    background-color: rgba(201, 54, 69, 0.28);
    color: #ebe5da;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:disabled {
    opacity: 0.45;
    color: #8f867d;
}
window.mirlum-dialog {
    background-color: #221d1c;
    color: #ebe5da;
}
.mirlum-dialog-card {
    background-color: #221d1c;
    border: 1px solid rgba(235, 229, 218, 0.173);
    border-radius: 10px;
    padding: 18px 20px 16px;
}
.mirlum-dialog-title {
    color: #ebe5da;
    font-size: 14px;
    font-weight: 600;
}
.mirlum-dialog-message {
    color: #b4aba0;
    font-size: 12px;
}
button.mirlum-dialog-btn {
    background-color: #312a29;
    background-image: none;
    border: 1px solid rgba(235, 229, 218, 0.15);
    border-radius: 6px;
    color: #ebe5da;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 12px;
    min-height: 28px;
    box-shadow: none;
    text-shadow: none;
}
button.mirlum-dialog-btn:hover {
    background-color: #3d3533;
    color: #ffffff;
}
button.mirlum-dialog-btn.is-muted {
    background-color: transparent;
    color: #b4aba0;
}
button.mirlum-dialog-btn.is-muted:hover {
    background-color: #38312f;
    color: #ebe5da;
}
button.mirlum-dialog-btn.is-danger {
    background-color: rgba(201, 54, 69, 0.22);
    border-color: rgba(201, 54, 69, 0.5);
    color: #f4d6d6;
}
button.mirlum-dialog-btn.is-danger:hover {
    background-color: rgba(201, 54, 69, 0.42);
    color: #ffffff;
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
menu.mirlum-folder-menu {
    min-width: 240px;
    border-radius: 10px;
    padding: 6px;
    border: 1px solid rgba(0, 0, 0, 0.14);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.14);
}
menu.mirlum-folder-menu separator {
    background-color: rgba(0, 0, 0, 0.08);
    min-height: 1px;
    margin: 0 6px 4px;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled {
    padding: 6px 10px 8px;
    margin: 0;
    min-height: 18px;
    background-color: transparent;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-title,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-title {
    color: #1e1e1e;
    font-size: 12px;
    font-weight: 600;
}
menu.mirlum-folder-menu menuitem.mirlum-menu-header .mirlum-folder-header-count,
menu.mirlum-folder-menu menuitem.mirlum-menu-header:disabled .mirlum-folder-header-count {
    color: #6e6e6e;
    font-size: 11px;
    font-weight: 500;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item {
    padding: 0 6px 0 10px;
    margin: 1px 0;
    min-height: 34px;
    border-radius: 6px;
    font-size: 13px;
    color: #2c2c2c;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item label {
    font-size: 13px;
    color: inherit;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item:hover {
    background-color: #eaeae6;
    color: #141414;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active {
    background-color: #e2e2de;
    color: #141414;
    box-shadow: inset 2px 0 0 #4a4a4a;
}
menu.mirlum-folder-menu menuitem.mirlum-folder-item.is-active:hover {
    background-color: #d8d8d4;
    color: #111111;
}
menu.mirlum-folder-menu .mirlum-folder-row.is-unloaded {
    opacity: 0.52;
}
menu.mirlum-folder-menu .mirlum-folder-favicon {
    border-radius: 3px;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn {
    border-radius: 6px;
    background-color: transparent;
    padding: 0;
    opacity: 0.65;
}
menu.mirlum-folder-menu .mirlum-folder-close-btn.is-close-hover {
    background-color: rgba(0, 0, 0, 0.08);
    opacity: 1;
}
menu.mirlum-ui-context-menu {
    min-width: 196px;
    border-radius: 8px;
    padding: 6px;
    border: 1px solid rgba(0, 0, 0, 0.15);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.14);
}
menu.mirlum-ui-context-menu separator {
    background-color: rgba(0, 0, 0, 0.08);
    min-height: 1px;
    margin: 4px 6px;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item {
    padding: 0 10px;
    min-height: 32px;
    border-radius: 5px;
    font-size: 12px;
    color: #1a1a1a;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item label {
    font-size: 12px;
    color: inherit;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:hover:not(:disabled) {
    background-color: #dcdcd8;
    color: #111111;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item.is-danger:hover:not(:disabled) {
    background-color: rgba(180, 60, 60, 0.18);
    color: #111111;
}
menu.mirlum-ui-context-menu menuitem.mirlum-ctx-item:disabled {
    opacity: 0.45;
    color: #707070;
}
window.mirlum-dialog {
    background-color: #f7f7f5;
    color: #1a1a1a;
}
.mirlum-dialog-card {
    background-color: #f7f7f5;
    border: 1px solid rgba(0, 0, 0, 0.15);
    border-radius: 10px;
    padding: 18px 20px 16px;
}
.mirlum-dialog-title {
    color: #161616;
    font-size: 14px;
    font-weight: 600;
}
.mirlum-dialog-message {
    color: #5a5a5a;
    font-size: 12px;
}
button.mirlum-dialog-btn {
    background-color: #eaeae6;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.14);
    border-radius: 6px;
    color: #1a1a1a;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 12px;
    min-height: 28px;
    box-shadow: none;
    text-shadow: none;
}
button.mirlum-dialog-btn:hover {
    background-color: #dcdcd8;
    color: #111111;
}
button.mirlum-dialog-btn.is-muted {
    background-color: transparent;
    color: #555555;
}
button.mirlum-dialog-btn.is-muted:hover {
    background-color: #e4e4e0;
    color: #1a1a1a;
}
button.mirlum-dialog-btn.is-danger {
    background-color: rgba(180, 60, 60, 0.14);
    border-color: rgba(165, 55, 55, 0.34);
    color: #7c2424;
}
button.mirlum-dialog-btn.is-danger:hover {
    background-color: rgba(180, 60, 60, 0.24);
    color: #5c1616;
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
    static ACTIVE_DIALOG: std::cell::RefCell<Option<gtk::Window>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "linux")]
pub(crate) fn apply_theme(theme: Theme) {
    use gtk::prelude::CssProviderExt;
    let css = match theme {
        Theme::Dark => MENU_CSS_DARK,
        Theme::Light => MENU_CSS_LIGHT,
        Theme::Crimson => MENU_CSS_CRIMSON,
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
    crate::read_settings(app, |s| (s.language, s.theme))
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
                    let _ = crate::commands::tab_create_sync(next_app, Some(target), None);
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
#[derive(Clone)]
struct MenuOpenGuard {
    opened_at: std::time::Instant,
    saw_press: std::rc::Rc<std::cell::Cell<bool>>,
}

#[cfg(target_os = "linux")]
impl MenuOpenGuard {
    fn new() -> Self {
        Self {
            opened_at: std::time::Instant::now(),
            saw_press: std::rc::Rc::new(std::cell::Cell::new(false)),
        }
    }

    fn should_ignore_release(&self, button: u32) -> bool {
        let fresh = self.saw_press.get();
        let elapsed = self.opened_at.elapsed();
        if button == 3 && (!fresh || elapsed < std::time::Duration::from_millis(220)) {
            return true;
        }
        if button == 1 && !fresh && elapsed < std::time::Duration::from_millis(120) {
            return true;
        }
        false
    }

    fn attach_widget(&self, widget: &impl gtk::prelude::WidgetExt) {
        let p = self.saw_press.clone();
        widget.connect_button_press_event(move |_, _| {
            p.set(true);
            glib::Propagation::Proceed
        });
        let g = self.clone();
        widget.connect_button_release_event(move |_, event| {
            if g.should_ignore_release(event.button()) {
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }

    fn attach_all(&self, menu: &gtk::Menu) {
        use gtk::prelude::{Cast, ContainerExt};
        self.attach_widget(menu);
        for child in menu.children() {
            if let Ok(item) = child.downcast::<gtk::MenuItem>() {
                self.attach_widget(&item);
            }
        }
    }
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
    pub url: String,
    pub favicon: Option<String>,
    pub active: bool,
    pub unloaded: bool,
    pub close_tooltip: String,
}

#[cfg(target_os = "linux")]
static FAVICON_CACHE: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>,
> = std::sync::OnceLock::new();

#[cfg(target_os = "linux")]
fn favicon_cache() -> &'static std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>> {
    FAVICON_CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

#[cfg(target_os = "linux")]
pub(crate) fn svg_pixbuf(body: &str, color: &str, size: i32) -> Option<gdk::gdk_pixbuf::Pixbuf> {
    use gdk::gdk_pixbuf::prelude::PixbufLoaderExt;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    );
    let loader = gdk::gdk_pixbuf::PixbufLoader::new();
    loader.set_size(size, size);
    loader.write(svg.as_bytes()).ok()?;
    loader.close().ok()?;
    loader.pixbuf()
}

#[cfg(target_os = "linux")]
pub(crate) fn fallback_icon_body(url: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("mirlum://settings") {
        named_icon_body("settings").unwrap_or("")
    } else if lower.starts_with("mirlum://history") {
        named_icon_body("clock").unwrap_or("")
    } else if lower.starts_with("mirlum://bookmarks") {
        named_icon_body("star").unwrap_or("")
    } else if lower.starts_with("mirlum://downloads") {
        named_icon_body("download").unwrap_or("")
    } else if lower.starts_with("http://") || lower.starts_with("https://") {
        r#"<circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z"/>"#
    } else {
        r#"<circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-2.12 6.36-6.36 2.12 2.12-6.36Z"/>"#
    }
}

#[cfg(target_os = "linux")]
fn decode_favicon_pixbuf(bytes: &[u8], size: i32) -> Option<gdk::gdk_pixbuf::Pixbuf> {
    use gdk::gdk_pixbuf::prelude::PixbufLoaderExt;
    let loader = gdk::gdk_pixbuf::PixbufLoader::new();
    loader.set_size(size, size);
    loader.write(bytes).ok()?;
    loader.close().ok()?;
    let pb = loader.pixbuf()?;
    if pb.width() == size && pb.height() == size {
        Some(pb)
    } else {
        pb.scale_simple(size, size, gdk::gdk_pixbuf::InterpType::Bilinear)
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn load_cached_or_fetch_favicon(url: String, image: gtk::Image) {
    use gtk::prelude::ImageExt;
    if let Ok(cache) = favicon_cache().lock() {
        if let Some(bytes) = cache.get(&url) {
            if let Some(pb) = decode_favicon_pixbuf(bytes, 16) {
                image.set_from_pixbuf(Some(&pb));
            }
            return;
        }
    }
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        use std::io::Read;
        let agent = ureq::AgentBuilder::new()
            .timeout(std::time::Duration::from_secs(3))
            .build();
        let Ok(resp) = agent.get(&url).call() else {
            return;
        };
        let mut bytes = Vec::new();
        if resp.into_reader().take(262_144).read_to_end(&mut bytes).is_err() || bytes.is_empty() {
            return;
        }
        if let Ok(mut cache) = favicon_cache().lock() {
            if cache.len() > 256 {
                cache.clear();
            }
            cache.insert(url, bytes.clone());
        }
        let _ = tx.send(bytes);
    });
    let img_weak = glib::object::ObjectExt::downgrade(&image);
    glib::timeout_add_local(std::time::Duration::from_millis(40), move || {
        let Some(img) = img_weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        match rx.try_recv() {
            Ok(bytes) => {
                if let Some(pb) = decode_favicon_pixbuf(&bytes, 16) {
                    img.set_from_pixbuf(Some(&pb));
                }
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
        }
    });
}

#[cfg(target_os = "linux")]
pub(crate) fn resolve_favicon_url(favicon: Option<String>) -> Option<String> {
    favicon.filter(|fav| fav.starts_with("http://") || fav.starts_with("https://"))
}

#[cfg(target_os = "linux")]
fn attach_deactivate_cleanup<P: serde::Serialize + Clone + 'static>(
    menu: &gtk::Menu,
    app: AppHandle,
    event_name: &'static str,
    payload: P,
    suppress_when: Option<std::rc::Rc<std::cell::Cell<bool>>>,
) {
    use gtk::prelude::{GtkMenuExt, MenuShellExt, WidgetExt};
    use tauri::Emitter;
    menu.connect_deactivate(move |deactivated| {
        let target = deactivated.clone();
        let emit_app = app.clone();
        let emit_payload = payload.clone();
        let suppress = suppress_when.clone();
        glib::idle_add_local_once(move || {
            let was_active = ACTIVE_MENU.with(|slot| {
                if slot.borrow().as_ref() == Some(&target) {
                    slot.borrow_mut().take();
                    true
                } else {
                    false
                }
            });
            if let Some(win) = target.window() {
                win.set_cursor(None);
            }
            if target.attach_widget().is_some() {
                target.detach();
            }
            if was_active && !suppress.as_ref().is_some_and(|flag| flag.get()) {
                let _ = emit_app.emit_to(crate::UI_LABEL, event_name, emit_payload);
            }
        });
    });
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
        BoxExt, ContainerExt, GtkMenuExt, GtkMenuItemExt, ImageExt, LabelExt, MenuShellExt,
        StyleContextExt, WidgetExt, WidgetExtManual,
    };
    let Some(ui) = app.get_webview(crate::UI_LABEL) else {
        return false;
    };
    let app_for_menu = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        let (_, theme) = current_lang_theme(&app_for_menu);
        apply_theme(theme);
        close_active_menu();

        let (muted_color, close_color) = match theme {
            Theme::Dark => ("#9a9a9a", "#8f8f8f"),
            Theme::Light => ("#666666", "#6a6a6a"),
            Theme::Crimson => ("#b4aba0", "#9e948a"),
        };

        let pointer_cursor = gdk::Cursor::from_name(&ui_view.display(), "pointer");

        let menu = build_menu(&ui_view);
        menu.style_context().add_class("mirlum-folder-menu");
        menu.set_reserve_toggle_size(false);
        menu.set_size_request(248, -1);

        let header = gtk::MenuItem::new();
        header.set_sensitive(false);
        header.style_context().add_class("mirlum-menu-header");
        let header_box = gtk::Box::new(gtk::Orientation::Horizontal, 7);
        let folder_icon = gtk::Image::new();
        if let Some(pb) = named_icon_body("folder").and_then(|b| svg_pixbuf(b, muted_color, 14)) {
            folder_icon.set_from_pixbuf(Some(&pb));
        }
        let header_title = gtk::Label::new(Some(&folder_name));
        header_title.style_context().add_class("mirlum-folder-header-title");
        header_title.set_xalign(0.0);
        header_title.set_hexpand(true);
        header_title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        header_title.set_max_width_chars(26);
        let count_text = items.len().to_string();
        let header_count = gtk::Label::new(Some(&count_text));
        header_count.style_context().add_class("mirlum-folder-header-count");
        header_box.pack_start(&folder_icon, false, false, 0);
        header_box.pack_start(&header_title, true, true, 0);
        header_box.pack_end(&header_count, false, false, 0);
        header.add(&header_box);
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

            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            row.style_context().add_class("mirlum-folder-row");
            if entry.unloaded {
                row.style_context().add_class("is-unloaded");
            }

            let icon = gtk::Image::new();
            icon.style_context().add_class("mirlum-folder-favicon");
            icon.set_size_request(16, 16);
            if let Some(pb) = svg_pixbuf(fallback_icon_body(&entry.url), muted_color, 16) {
                icon.set_from_pixbuf(Some(&pb));
            }
            if let Some(fav_url) = resolve_favicon_url(entry.favicon) {
                load_cached_or_fetch_favicon(fav_url, icon.clone());
            }

            let label = gtk::Label::new(Some(&entry.label));
            label.set_xalign(0.0);
            label.set_hexpand(true);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_max_width_chars(28);

            let close_btn = if !entry.unloaded {
                let btn = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                btn.style_context().add_class("mirlum-folder-close-btn");
                btn.set_size_request(26, 26);
                btn.set_valign(gtk::Align::Center);
                let close_icon = gtk::Image::new();
                if let Some(pb) = named_icon_body("close").and_then(|b| svg_pixbuf(b, close_color, 13)) {
                    close_icon.set_from_pixbuf(Some(&pb));
                }
                btn.set_center_widget(Some(&close_icon));
                btn.set_tooltip_text(Some(&entry.close_tooltip));
                Some(btn)
            } else {
                None
            };

            row.pack_start(&icon, false, false, 0);
            row.pack_start(&label, true, true, 0);
            if let Some(ref btn) = close_btn {
                row.pack_end(btn, false, false, 0);
            }
            item.add(&row);
            item.add_events(gdk::EventMask::POINTER_MOTION_MASK);

            let hit_test_close = |widget: &gtk::MenuItem, btn: &gtk::Box, pos: (f64, f64)| -> bool {
                if let Some((cx, cy)) = btn.translate_coordinates(widget, 0, 0) {
                    let bw = btn.allocated_width().max(26) as f64;
                    let bh = btn.allocated_height().max(26) as f64;
                    let cx = cx as f64;
                    let cy = cy as f64;
                    pos.0 >= cx && pos.0 <= cx + bw && pos.1 >= cy && pos.1 <= cy + bh
                } else {
                    pos.0 >= widget.allocation().width() as f64 - 32.0
                }
            };

            let cursor_select = pointer_cursor.clone();
            item.connect_select(move |widget| {
                if let Some(win) = widget.window() {
                    win.set_cursor(cursor_select.as_ref());
                }
            });

            let close_hover = close_btn.clone();
            let cursor_motion = pointer_cursor.clone();
            item.connect_motion_notify_event(move |widget, event| {
                if let Some(win) = widget.window() {
                    win.set_cursor(cursor_motion.as_ref());
                }
                if let Some(ref btn) = close_hover {
                    let on_close = hit_test_close(widget, btn, event.position());
                    let ctx = btn.style_context();
                    if on_close {
                        ctx.add_class("is-close-hover");
                    } else {
                        ctx.remove_class("is-close-hover");
                    }
                }
                glib::Propagation::Proceed
            });

            let close_deselect = close_btn.clone();
            item.connect_deselect(move |widget| {
                if let Some(ref btn) = close_deselect {
                    btn.style_context().remove_class("is-close-hover");
                }
                if let Some(win) = widget.window() {
                    win.set_cursor(None);
                }
            });

            let tab_id = entry.id;
            let app_switch = app_for_menu.clone();
            item.connect_activate(move |_| {
                let next_app = app_switch.clone();
                glib::idle_add_local_once(move || {
                    let _ = crate::commands::tab_switch(next_app, tab_id);
                });
            });

            if let Some(close_hit) = close_btn {
                let app_close = app_for_menu.clone();
                let menu_close = menu.clone();
                item.connect_button_release_event(move |widget, event| {
                    let btn = event.button();
                    let on_close = btn == 1 && hit_test_close(widget, &close_hit, event.position());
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
            }

            menu.append(&item);
        }

        attach_deactivate_cleanup(&menu, app_for_menu.clone(), "folder-menu-closed", folder_id, None);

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

#[derive(serde::Deserialize)]
pub(crate) struct ContextMenuEntry {
    pub kind: String,
    pub label: Option<String>,
    pub icon: Option<String>,
    pub disabled: Option<bool>,
    pub checked: Option<bool>,
    pub danger: Option<bool>,
    pub action_id: Option<u32>,
}

#[cfg(target_os = "linux")]
pub(crate) fn named_icon_body(name: &str) -> Option<&'static str> {
    Some(match name {
        "plus" => r#"<path d="M12 5v14"/><path d="M5 12h14"/>"#,
        "close" => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
        "winMinimize" => r#"<path d="M5 12h14"/>"#,
        "reload" => r#"<path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/>"#,
        "folder" => r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
        "folderPlus" => r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M12 10v6"/><path d="M9 13h6"/>"#,
        "pencil" => r#"<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>"#,
        "trash" => r#"<path d="M3 6h18"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#,
        "arrowRight" => r#"<path d="M5 12h14"/><path d="m13 6 6 6-6 6"/>"#,
        "check" => r#"<path d="m5 12 5 5L20 7"/>"#,
        "copy" => r#"<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#,
        "pin" => r#"<path d="M12 17v5"/><path d="M8 4h8"/><path d="M9 4l-.5 6L6 13v2h12v-2l-2.5-3L15 4"/>"#,
        "settings" => r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51h.01a1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#,
        "download" => r#"<path d="M12 4v12"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "star" => r#"<path d="M12 3.5l2.6 5.27 5.82.85-4.21 4.1.99 5.79L12 16.77l-5.2 2.74.99-5.79-4.21-4.1 5.82-.85z"/>"#,
        "shield" => r#"<path d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z"/>"#,
        "sidebar" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>"#,
        "external" => r#"<path d="M14 4h6v6"/><path d="M10 14L20 4"/><path d="M20 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h5"/>"#,
        "incognito" => r#"<path d="M3 11h18"/><path d="M6 11l1.5-5h9L18 11"/><circle cx="8" cy="16.5" r="2.5"/><circle cx="16" cy="16.5" r="2.5"/><path d="M10.5 16.5h3"/>"#,
        _ => return None,
    })
}

#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
pub(crate) fn popup_overflow_bookmark_menu(
    ui_view: &webkit2gtk::WebView,
    theme: Theme,
    ev: &gdk::EventButton,
    entries: &[(&str, &str, bool, &str)],
    on_pick: impl Fn(&'static str) + Clone + 'static,
) {
    use gtk::prelude::{
        BoxExt, ContainerExt, GtkMenuExt, GtkMenuItemExt, ImageExt, LabelExt, MenuShellExt,
        StyleContextExt, WidgetExt,
    };

    apply_theme(theme);
    close_active_menu();

    let muted_color = match theme {
        Theme::Dark => "#949494",
        Theme::Light => "#666666",
        Theme::Crimson => "#b4aba0",
    };
    let pointer_cursor = gdk::Cursor::from_name(&ui_view.display(), "pointer");
    let menu = build_menu(ui_view);
    menu.style_context().add_class("mirlum-ui-context-menu");
    menu.set_reserve_toggle_size(false);

    for &(action_key, label, danger, icon_name) in entries {
        if action_key == "separator" {
            add_separator(&menu);
            continue;
        }
        let item = gtk::MenuItem::new();
        item.style_context().add_class("mirlum-ctx-item");
        if danger {
            item.style_context().add_class("is-danger");
        }
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let icon_slot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        icon_slot.set_size_request(16, 16);
        icon_slot.set_valign(gtk::Align::Center);
        if let Some(body) = named_icon_body(icon_name) {
            if let Some(pb) = svg_pixbuf(body, muted_color, 14) {
                let img = gtk::Image::new();
                img.set_from_pixbuf(Some(&pb));
                icon_slot.set_center_widget(Some(&img));
            }
        }
        row.pack_start(&icon_slot, false, false, 0);
        let title = gtk::Label::new(Some(label));
        title.set_xalign(0.0);
        title.set_hexpand(true);
        row.pack_start(&title, true, true, 0);
        item.add(&row);

        let cursor_sel = pointer_cursor.clone();
        item.connect_select(move |widget| {
            if let Some(win) = widget.window() {
                win.set_cursor(cursor_sel.as_ref());
            }
        });
        item.connect_deselect(|widget| {
            if let Some(win) = widget.window() {
                win.set_cursor(None);
            }
        });

        let action_static: &'static str = match action_key {
            "open" => "open",
            "open_new_tab" => "open_new_tab",
            "rename" => "rename",
            "remove" => "remove",
            _ => continue,
        };
        let pick_cb = on_pick.clone();
        item.connect_activate(move |_| {
            pick_cb(action_static);
        });
        menu.append(&item);
    }

    menu.connect_deactivate(|deactivated| {
        deactivated.popdown();
        ACTIVE_MENU.with(|slot| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                if guard.as_ref() == Some(deactivated) {
                    *guard = None;
                }
            }
        });
    });

    menu.show_all();
    menu.popup_at_pointer(Some(ev));
    ACTIVE_MENU.with(|slot| {
        *slot.borrow_mut() = Some(menu);
    });
}

#[cfg(target_os = "linux")]
pub(crate) fn show_context_menu(
    app: &AppHandle,
    items: Vec<ContextMenuEntry>,
    x: f64,
    y: f64,
) -> bool {
    use gtk::prelude::{
        BoxExt, ContainerExt, GtkMenuExt, GtkMenuItemExt, ImageExt, LabelExt, MenuShellExt,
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

        let (muted_color, text_color) = match theme {
            Theme::Dark => ("#949494", "#eaeaea"),
            Theme::Light => ("#666666", "#1a1a1a"),
            Theme::Crimson => ("#b4aba0", "#ebe5da"),
        };
        let pointer_cursor = gdk::Cursor::from_name(&ui_view.display(), "pointer");
        let has_checks = items.iter().any(|e| e.checked.is_some());
        let has_icons = items.iter().any(|e| e.icon.is_some());

        let menu = build_menu(&ui_view);
        let action_taken = std::rc::Rc::new(std::cell::Cell::new(false));
        menu.style_context().add_class("mirlum-ui-context-menu");
        menu.set_reserve_toggle_size(false);

        for entry in items {
            match entry.kind.as_str() {
                "separator" => add_separator(&menu),
                _ => {
                    let item = gtk::MenuItem::new();
                    item.style_context().add_class("mirlum-ctx-item");
                    if entry.danger.unwrap_or(false) {
                        item.style_context().add_class("is-danger");
                    }
                    let disabled = entry.disabled.unwrap_or(false);
                    item.set_sensitive(!disabled);

                    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                    let icon_name = if let Some(checked) = entry.checked {
                        if checked { Some("check") } else { None }
                    } else {
                        entry.icon.as_deref()
                    };
                    if has_checks || has_icons {
                        let icon_slot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                        icon_slot.set_size_request(16, 16);
                        icon_slot.set_valign(gtk::Align::Center);
                        if let Some(name) = icon_name {
                            if let Some(body) = named_icon_body(name) {
                                let col = if entry.checked == Some(true) {
                                    text_color
                                } else {
                                    muted_color
                                };
                                if let Some(pb) = svg_pixbuf(body, col, 14) {
                                    let img = gtk::Image::new();
                                    img.set_from_pixbuf(Some(&pb));
                                    icon_slot.set_center_widget(Some(&img));
                                }
                            }
                        }
                        row.pack_start(&icon_slot, false, false, 0);
                    }

                    let title = gtk::Label::new(Some(entry.label.as_deref().unwrap_or("")));
                    title.set_xalign(0.0);
                    title.set_hexpand(true);
                    row.pack_start(&title, true, true, 0);
                    item.add(&row);

                    if !disabled {
                        let cursor_sel = pointer_cursor.clone();
                        item.connect_select(move |widget| {
                            if let Some(win) = widget.window() {
                                win.set_cursor(cursor_sel.as_ref());
                            }
                        });
                        item.connect_deselect(|widget| {
                            if let Some(win) = widget.window() {
                                win.set_cursor(None);
                            }
                        });
                        if let Some(action_id) = entry.action_id {
                            let app_act = app_for_menu.clone();
                            let activated = action_taken.clone();
                            item.connect_activate(move |_| {
                                activated.set(true);
                                let emit_app = app_act.clone();
                                glib::idle_add_local_once(move || {
                                    let _ = emit_app.emit_to(
                                        crate::UI_LABEL,
                                        "context-menu-action",
                                        action_id,
                                    );
                                });
                            });
                        }
                    }

                    menu.append(&item);
                }
            }
        }

        attach_deactivate_cleanup(
            &menu,
            app_for_menu.clone(),
            "context-menu-closed",
            (),
            Some(action_taken),
        );

        let guard = MenuOpenGuard::new();
        guard.attach_all(&menu);
        menu.show_all();
        if let Some(gdk_win) = ui_view.window() {
            let rect = gdk::Rectangle::new(x.round() as i32 + 2, y.round() as i32 + 2, 1, 1);
            menu.popup_at_rect(
                &gdk_win,
                &rect,
                gdk::Gravity::SouthWest,
                gdk::Gravity::NorthWest,
                None,
            );
        }
        ACTIVE_MENU.with(|slot| {
            *slot.borrow_mut() = Some(menu);
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_context_menu(
    _app: &tauri::AppHandle,
    _items: Vec<ContextMenuEntry>,
    _x: f64,
    _y: f64,
) -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn close_active_menu() {}

#[cfg(target_os = "linux")]
pub(crate) fn show_folder_delete_dialog<F>(
    app: &AppHandle,
    title: String,
    message: String,
    cancel_label: String,
    keep_tabs_label: String,
    delete_tabs_label: String,
    on_choice: F,
) -> bool
where
    F: FnOnce(Option<bool>) + Send + 'static,
{
    use gtk::prelude::{
        BoxExt, ButtonExt, ContainerExt, GtkWindowExt, LabelExt, StyleContextExt, WidgetExt,
    };

    let app_clone = app.clone();
    let res = app.run_on_main_thread(move || {
        let (_, theme) = current_lang_theme(&app_clone);
        apply_theme(theme);
        close_active_menu();

        let prev = ACTIVE_DIALOG.with(|slot| slot.borrow_mut().take());
        if let Some(prev) = prev {
            prev.close();
        }

        let dialog = gtk::Window::new(gtk::WindowType::Toplevel);
        dialog.set_decorated(false);
        dialog.set_resizable(false);
        dialog.set_modal(true);
        dialog.set_keep_above(true);
        dialog.set_skip_taskbar_hint(true);
        dialog.set_skip_pager_hint(true);
        dialog.set_type_hint(gdk::WindowTypeHint::Dialog);
        dialog.set_default_size(360, -1);
        dialog.style_context().add_class("mirlum-dialog");

        if let Some(parent) = app_clone.get_window(crate::WINDOW_LABEL) {
            if let Ok(gtk_parent) = parent.gtk_window() {
                dialog.set_transient_for(Some(&gtk_parent));
                dialog.set_position(gtk::WindowPosition::CenterOnParent);
            }
        }

        let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
        card.style_context().add_class("mirlum-dialog-card");

        let title_label = gtk::Label::new(Some(&title));
        title_label.set_xalign(0.0);
        title_label.style_context().add_class("mirlum-dialog-title");
        card.pack_start(&title_label, false, false, 0);

        let message_label = gtk::Label::new(Some(&message));
        message_label.set_xalign(0.0);
        message_label.set_line_wrap(true);
        message_label.set_max_width_chars(46);
        message_label.style_context().add_class("mirlum-dialog-message");
        card.pack_start(&message_label, false, false, 0);

        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.set_halign(gtk::Align::End);
        actions.set_margin_top(6);

        let cancel_btn = gtk::Button::with_label(&cancel_label);
        cancel_btn.set_can_default(true);
        cancel_btn.style_context().add_class("mirlum-dialog-btn");
        cancel_btn.style_context().add_class("is-muted");

        let keep_btn = gtk::Button::with_label(&keep_tabs_label);
        keep_btn.style_context().add_class("mirlum-dialog-btn");

        let delete_btn = gtk::Button::with_label(&delete_tabs_label);
        delete_btn.style_context().add_class("mirlum-dialog-btn");
        delete_btn.style_context().add_class("is-danger");

        actions.pack_start(&cancel_btn, false, false, 0);
        actions.pack_start(&keep_btn, false, false, 0);
        actions.pack_start(&delete_btn, false, false, 0);
        card.pack_start(&actions, false, false, 0);
        dialog.add(&card);

        let callback = std::rc::Rc::new(std::cell::RefCell::new(Some(Box::new(on_choice) as Box<dyn FnOnce(Option<bool>)>)));
        let take_cb = {
            let dialog = dialog.clone();
            let callback = callback.clone();
            move || {
                let cb = callback.borrow_mut().take();
                if cb.is_some() {
                    ACTIVE_DIALOG.with(|slot| {
                        let mut guard = slot.borrow_mut();
                        if guard.as_ref().is_some_and(|w| w == &dialog) {
                            guard.take();
                        }
                    });
                }
                cb
            }
        };
        let finish = {
            let dialog = dialog.clone();
            let take_cb = take_cb.clone();
            move |choice: Option<bool>| {
                if let Some(cb) = take_cb() {
                    dialog.close();
                    cb(choice);
                }
            }
        };

        let finish_cancel = finish.clone();
        cancel_btn.connect_clicked(move |_| finish_cancel(None));
        let finish_keep = finish.clone();
        keep_btn.connect_clicked(move |_| finish_keep(Some(false)));
        let finish_delete = finish.clone();
        delete_btn.connect_clicked(move |_| finish_delete(Some(true)));

        let finish_key = finish.clone();
        dialog.connect_key_press_event(move |_, event| {
            if event.keyval() == gdk::keys::constants::Escape {
                finish_key(None);
                return gtk::glib::Propagation::Stop;
            }
            gtk::glib::Propagation::Proceed
        });

        dialog.connect_delete_event(move |_, _| {
            if let Some(cb) = take_cb() {
                cb(None);
            }
            gtk::glib::Propagation::Proceed
        });

        ACTIVE_DIALOG.with(|slot| {
            *slot.borrow_mut() = Some(dialog.clone());
        });
        dialog.show_all();
        cancel_btn.grab_focus();
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_folder_delete_dialog<F>(
    _app: &tauri::AppHandle,
    _title: String,
    _message: String,
    _cancel_label: String,
    _keep_tabs_label: String,
    _delete_tabs_label: String,
    _on_choice: F,
) -> bool
where
    F: FnOnce(Option<bool>) + Send + 'static,
{
    false
}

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
                    let _ = crate::commands::tab_create_sync(next_app, Some(target), None);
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
                    let _ = crate::commands::tab_create_sync(next_app, Some(target), None);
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
        let guard = MenuOpenGuard::new();
        guard.attach_all(&menu);
        menu.show_all();
        menu.popup_at_pointer(Some(event));
        ACTIVE_MENU.with(|slot| {
            *slot.borrow_mut() = Some(menu);
        });
        true
    });
}
