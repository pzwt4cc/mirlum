use serde::Deserialize;
use tauri::AppHandle;

#[cfg(target_os = "linux")]
use serde::Serialize;
#[cfg(target_os = "linux")]
use tauri::{Emitter, Manager};

#[cfg(target_os = "linux")]
use crate::settings::Theme;
#[cfg(target_os = "linux")]
use crate::UI_LABEL;

pub(crate) const POPOVER_TAIL_OFFSET: i32 = 10;
pub(crate) const POPOVER_CHROME_X: i32 = 14;
const DOWNLOADS_MAX_HEIGHT: i32 = 280;
const HISTORY_MAX_HEIGHT: i32 = 260;
const BOOKMARKS_OVERFLOW_MAX_HEIGHT: i32 = 340;
const SPURIOUS_CLOSE_GUARD_MS: u128 = 120;

fn should_reshow_spurious_close(expected_open: bool, reshown: bool, elapsed_ms: u128) -> bool {
    expected_open && !reshown && elapsed_ms < SPURIOUS_CLOSE_GUARD_MS
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct DownloadsPopupItem {
    pub(crate) id: u64,
    pub(crate) filename: String,
    pub(crate) status: String,
    pub(crate) status_label: String,
    pub(crate) progress: u8,
    #[serde(default)]
    pub(crate) has_path: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct DownloadsPopupLabels {
    pub(crate) title: String,
    pub(crate) open_folder: String,
    pub(crate) empty: String,
    pub(crate) show_all: String,
    pub(crate) cancel: String,
    pub(crate) open_file: String,
    pub(crate) show_in_folder: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct HistoryPopupItem {
    pub(crate) title: String,
    pub(crate) url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct HistoryPopupLabels {
    pub(crate) search_placeholder: String,
    pub(crate) empty: String,
    pub(crate) no_matches: String,
    pub(crate) open_all: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct ZoomPopupLabels {
    pub(crate) zoom_out: String,
    pub(crate) reset: String,
    pub(crate) zoom_in: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct BookmarksOverflowItem {
    pub(crate) title: String,
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) favicon: Option<String>,
    #[serde(default)]
    pub(crate) monogram: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct BookmarksOverflowLabels {
    pub(crate) open: String,
    pub(crate) open_in_new_tab: String,
    pub(crate) rename: String,
    pub(crate) remove: String,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct BookmarksOverflowActionPayload {
    action: &'static str,
    url: String,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct BookmarksOverflowReorderPayload {
    url: String,
    to_slot: usize,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct BookmarksOverflowDragPayload {
    phase: &'static str,
    url: String,
    x: f64,
    y: f64,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct DownloadsActionPayload {
    action: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct HistoryPickPayload {
    url: String,
    new_tab: bool,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Serialize)]
struct ZoomActionPayload {
    action: &'static str,
}

pub(crate) fn clamp_popup_rect(
    x: f64,
    y: f64,
    width: f64,
    max_window_width: Option<i32>,
    min_width: i32,
) -> (i32, i32, i32) {
    let min_w = min_width.max(1);
    let mut iw = if width.is_finite() {
        (width.round() as i32).max(min_w)
    } else {
        min_w
    };
    if let Some(max_w) = max_window_width.filter(|&w| w > 0) {
        iw = iw.min(max_w.max(min_w));
    }
    let mut ix = if x.is_finite() { x.round() as i32 } else { 0 };
    if let Some(max_w) = max_window_width.filter(|&w| w > 0) {
        let max_x = (max_w - iw).max(0);
        ix = ix.clamp(0, max_x);
    }
    let iy = if y.is_finite() {
        (y.round() as i32 - POPOVER_TAIL_OFFSET - 1).max(0)
    } else {
        0
    };
    (ix, iy, iw)
}

#[cfg(target_os = "linux")]
const POPUP_CSS_DARK: &[u8] = br#"
popover.mirlum-popup,
popover.background.mirlum-popup,
popover.mirlum-popup:backdrop,
popover.background.mirlum-popup:backdrop {
    background: none;
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 0;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup arrow,
popover.mirlum-popup > arrow {
    min-width: 0;
    min-height: 0;
    background: none;
    background-color: transparent;
    border: none;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card {
    background-color: #1e1e1e;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 10px;
    padding: 6px;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card.is-compact {
    padding: 4px;
    border-radius: 8px;
}
popover.mirlum-popup scrolledwindow,
popover.mirlum-popup list,
popover.mirlum-popup viewport {
    background-color: transparent;
    background-image: none;
    border: none;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row {
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 4px 8px;
    margin: 1px 0;
    min-height: 32px;
    color: #eaeaea;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row.is-hover,
popover.mirlum-popup row.mirlum-popup-row.is-selected {
    background-color: #2a2a2a;
    border-color: rgba(255, 255, 255, 0.07);
}
popover.mirlum-popup .mirlum-popup-head {
    padding: 4px 4px 6px 6px;
}
popover.mirlum-popup .mirlum-popup-title {
    color: #eaeaea;
    font-size: 12px;
    font-weight: 600;
}
popover.mirlum-popup .mirlum-popup-sep {
    background-color: rgba(255, 255, 255, 0.08);
    min-height: 1px;
    margin: 4px 2px;
}
popover.mirlum-popup .mirlum-popup-icon {
    color: #6e6e6e;
}
popover.mirlum-popup .mirlum-popup-row-title {
    color: #eaeaea;
    font-size: 13px;
}
popover.mirlum-popup .mirlum-popup-row-url {
    color: #6e6e6e;
    font-size: 12px;
}
popover.mirlum-popup .mirlum-popup-badge {
    color: #6e6e6e;
    font-size: 11px;
}
popover.mirlum-popup .mirlum-popup-empty {
    color: #6e6e6e;
    font-size: 12px;
    padding: 16px 8px;
}
popover.mirlum-popup button.mirlum-popup-icon-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #a1a1a1;
    padding: 4px;
    min-width: 24px;
    min-height: 24px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-icon-btn:hover {
    background-color: #2a2a2a;
    color: #eaeaea;
}
popover.mirlum-popup button.mirlum-popup-link-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 6px;
    color: #d4d4d4;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 8px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-link-btn:hover {
    background-color: #2a2a2a;
    color: #eaeaea;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #eaeaea;
    font-size: 13px;
    font-weight: 500;
    padding: 0 8px;
    min-width: 28px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn:hover {
    background-color: #2a2a2a;
}
popover.mirlum-popup entry.mirlum-popup-search {
    background-color: #161616;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    color: #eaeaea;
    font-size: 12px;
    padding: 4px 8px;
    min-height: 28px;
    box-shadow: none;
    caret-color: #eaeaea;
}
popover.mirlum-popup entry.mirlum-popup-search:focus {
    border-color: rgba(255, 255, 255, 0.28);
}
popover.mirlum-popup progressbar.mirlum-popup-progress trough {
    background-color: rgba(255, 255, 255, 0.08);
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup progressbar.mirlum-popup-progress progress {
    background-color: #d4d4d4;
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup scrollbar slider {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 4px;
    min-width: 6px;
}
popover.mirlum-popup .mirlum-popup-monogram {
    background-color: #2a2a2a;
    color: #d4d4d4;
    border-radius: 3px;
    font-size: 9px;
    font-weight: 600;
    min-width: 16px;
    min-height: 16px;
}
popover.mirlum-popup .mirlum-popup-card.is-dragging-out {
    opacity: 0.42;
}
popover.mirlum-popup row.mirlum-popup-row.is-dragging {
    opacity: 0.35;
    background-color: rgba(255, 255, 255, 0.04);
    border: 1px dashed rgba(255, 255, 255, 0.24);
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-before {
    box-shadow: inset 0 2px 0 0 #d4d4d4;
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-after {
    box-shadow: inset 0 -2px 0 0 #d4d4d4;
}
"#;

#[cfg(target_os = "linux")]
const POPUP_CSS_CRIMSON: &[u8] = br#"
popover.mirlum-popup,
popover.background.mirlum-popup,
popover.mirlum-popup:backdrop,
popover.background.mirlum-popup:backdrop {
    background: none;
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 0;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup arrow,
popover.mirlum-popup > arrow {
    min-width: 0;
    min-height: 0;
    background: none;
    background-color: transparent;
    border: none;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card {
    background-color: #221d1c;
    background-image: none;
    border: 1px solid rgba(235, 229, 218, 0.173);
    border-radius: 10px;
    padding: 6px;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card.is-compact {
    padding: 4px;
    border-radius: 8px;
}
popover.mirlum-popup scrolledwindow,
popover.mirlum-popup list,
popover.mirlum-popup viewport {
    background-color: transparent;
    background-image: none;
    border: none;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row {
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 4px 8px;
    margin: 1px 0;
    min-height: 32px;
    color: #ebe5da;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row.is-hover,
popover.mirlum-popup row.mirlum-popup-row.is-selected {
    background-color: #38312f;
    border-color: rgba(235, 229, 218, 0.094);
}
popover.mirlum-popup .mirlum-popup-head {
    padding: 4px 4px 6px 6px;
}
popover.mirlum-popup .mirlum-popup-title {
    color: #ebe5da;
    font-size: 12px;
    font-weight: 600;
}
popover.mirlum-popup .mirlum-popup-sep {
    background-color: rgba(235, 229, 218, 0.094);
    min-height: 1px;
    margin: 4px 2px;
}
popover.mirlum-popup .mirlum-popup-icon {
    color: #7d756c;
}
popover.mirlum-popup .mirlum-popup-row-title {
    color: #ebe5da;
    font-size: 13px;
}
popover.mirlum-popup .mirlum-popup-row-url {
    color: #7d756c;
    font-size: 12px;
}
popover.mirlum-popup .mirlum-popup-badge {
    color: #7d756c;
    font-size: 11px;
}
popover.mirlum-popup .mirlum-popup-empty {
    color: #7d756c;
    font-size: 12px;
    padding: 16px 8px;
}
popover.mirlum-popup button.mirlum-popup-icon-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #b4aba0;
    padding: 4px;
    min-width: 24px;
    min-height: 24px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-icon-btn:hover {
    background-color: #38312f;
    color: #ebe5da;
}
popover.mirlum-popup button.mirlum-popup-link-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 6px;
    color: #c93645;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 8px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-link-btn:hover {
    background-color: #38312f;
    color: #ebe5da;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #ebe5da;
    font-size: 13px;
    font-weight: 500;
    padding: 0 8px;
    min-width: 28px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn:hover {
    background-color: #38312f;
}
popover.mirlum-popup entry.mirlum-popup-search {
    background-color: #1a1615;
    background-image: none;
    border: 1px solid rgba(235, 229, 218, 0.15);
    border-radius: 6px;
    color: #ebe5da;
    font-size: 12px;
    padding: 4px 8px;
    min-height: 28px;
    box-shadow: none;
    caret-color: #ebe5da;
}
popover.mirlum-popup entry.mirlum-popup-search:focus {
    border-color: rgba(201, 54, 69, 0.533);
}
popover.mirlum-popup progressbar.mirlum-popup-progress trough {
    background-color: rgba(235, 229, 218, 0.094);
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup progressbar.mirlum-popup-progress progress {
    background-color: #c93645;
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup scrollbar slider {
    background-color: rgba(235, 229, 218, 0.173);
    border-radius: 4px;
    min-width: 6px;
}
popover.mirlum-popup .mirlum-popup-monogram {
    background-color: #38312f;
    color: #c93645;
    border-radius: 3px;
    font-size: 9px;
    font-weight: 600;
    min-width: 16px;
    min-height: 16px;
}
popover.mirlum-popup .mirlum-popup-card.is-dragging-out {
    opacity: 0.42;
}
popover.mirlum-popup row.mirlum-popup-row.is-dragging {
    opacity: 0.35;
    background-color: rgba(201, 54, 69, 0.08);
    border: 1px dashed rgba(201, 54, 69, 0.45);
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-before {
    box-shadow: inset 0 2px 0 0 #c93645;
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-after {
    box-shadow: inset 0 -2px 0 0 #c93645;
}
"#;

#[cfg(target_os = "linux")]
const POPUP_CSS_LIGHT: &[u8] = br#"
popover.mirlum-popup,
popover.background.mirlum-popup,
popover.mirlum-popup:backdrop,
popover.background.mirlum-popup:backdrop {
    background: none;
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 0;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup arrow,
popover.mirlum-popup > arrow {
    min-width: 0;
    min-height: 0;
    background: none;
    background-color: transparent;
    border: none;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card {
    background-color: #f7f7f5;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.16);
    border-radius: 10px;
    padding: 6px;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup .mirlum-popup-card.is-compact {
    padding: 4px;
    border-radius: 8px;
}
popover.mirlum-popup scrolledwindow,
popover.mirlum-popup list,
popover.mirlum-popup viewport {
    background-color: transparent;
    background-image: none;
    border: none;
    padding: 0;
    margin: 0;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row {
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 4px 8px;
    margin: 1px 0;
    min-height: 32px;
    color: #1a1a1a;
    box-shadow: none;
}
popover.mirlum-popup row.mirlum-popup-row.is-hover,
popover.mirlum-popup row.mirlum-popup-row.is-selected {
    background-color: #d3d3ce;
    border-color: rgba(0, 0, 0, 0.08);
}
popover.mirlum-popup .mirlum-popup-head {
    padding: 4px 4px 6px 6px;
}
popover.mirlum-popup .mirlum-popup-title {
    color: #1a1a1a;
    font-size: 12px;
    font-weight: 600;
}
popover.mirlum-popup .mirlum-popup-sep {
    background-color: rgba(0, 0, 0, 0.09);
    min-height: 1px;
    margin: 4px 2px;
}
popover.mirlum-popup .mirlum-popup-icon {
    color: #7a7a7a;
}
popover.mirlum-popup .mirlum-popup-row-title {
    color: #1a1a1a;
    font-size: 13px;
}
popover.mirlum-popup .mirlum-popup-row-url {
    color: #7a7a7a;
    font-size: 12px;
}
popover.mirlum-popup .mirlum-popup-badge {
    color: #7a7a7a;
    font-size: 11px;
}
popover.mirlum-popup .mirlum-popup-empty {
    color: #7a7a7a;
    font-size: 12px;
    padding: 16px 8px;
}
popover.mirlum-popup button.mirlum-popup-icon-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #525252;
    padding: 4px;
    min-width: 24px;
    min-height: 24px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-icon-btn:hover {
    background-color: #dcdcd8;
    color: #1a1a1a;
}
popover.mirlum-popup button.mirlum-popup-link-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 6px;
    color: #2e2e2e;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 8px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-link-btn:hover {
    background-color: #dcdcd8;
    color: #1a1a1a;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn {
    background-color: transparent;
    background-image: none;
    border: none;
    border-radius: 5px;
    color: #1a1a1a;
    font-size: 13px;
    font-weight: 500;
    padding: 0 8px;
    min-width: 28px;
    min-height: 28px;
    box-shadow: none;
}
popover.mirlum-popup button.mirlum-popup-zoom-btn:hover {
    background-color: #dcdcd8;
}
popover.mirlum-popup entry.mirlum-popup-search {
    background-color: #eeeeec;
    background-image: none;
    border: 1px solid rgba(0, 0, 0, 0.14);
    border-radius: 6px;
    color: #1a1a1a;
    font-size: 12px;
    padding: 4px 8px;
    min-height: 28px;
    box-shadow: none;
    caret-color: #1a1a1a;
}
popover.mirlum-popup entry.mirlum-popup-search:focus {
    border-color: rgba(0, 0, 0, 0.32);
}
popover.mirlum-popup progressbar.mirlum-popup-progress trough {
    background-color: rgba(0, 0, 0, 0.08);
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup progressbar.mirlum-popup-progress progress {
    background-color: #2e2e2e;
    border: none;
    border-radius: 2px;
    min-height: 3px;
}
popover.mirlum-popup scrollbar slider {
    background-color: rgba(0, 0, 0, 0.18);
    border-radius: 4px;
    min-width: 6px;
}
popover.mirlum-popup .mirlum-popup-monogram {
    background-color: #d3d3ce;
    color: #2e2e2e;
    border-radius: 3px;
    font-size: 9px;
    font-weight: 600;
    min-width: 16px;
    min-height: 16px;
}
popover.mirlum-popup .mirlum-popup-card.is-dragging-out {
    opacity: 0.42;
}
popover.mirlum-popup row.mirlum-popup-row.is-dragging {
    opacity: 0.35;
    background-color: rgba(0, 0, 0, 0.04);
    border: 1px dashed rgba(0, 0, 0, 0.26);
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-before {
    box-shadow: inset 0 2px 0 0 #2e2e2e;
}
popover.mirlum-popup row.mirlum-popup-row.is-drop-after {
    box-shadow: inset 0 -2px 0 0 #2e2e2e;
}
"#;

#[cfg(target_os = "linux")]
thread_local! {
    static CSS_PROVIDER: std::cell::RefCell<Option<gtk::CssProvider>> = const { std::cell::RefCell::new(None) };
    static CSS_THEME: std::cell::Cell<Option<Theme>> = const { std::cell::Cell::new(None) };
    static DOWNLOADS_STATE: std::cell::RefCell<Option<DownloadsPopupState>> = const { std::cell::RefCell::new(None) };
    static HISTORY_STATE: std::cell::RefCell<Option<HistoryPopupState>> = const { std::cell::RefCell::new(None) };
    static ZOOM_STATE: std::cell::RefCell<Option<ZoomPopupState>> = const { std::cell::RefCell::new(None) };
    static BOOKMARKS_OVERFLOW_STATE: std::cell::RefCell<Option<BookmarksOverflowPopupState>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "linux")]
pub(crate) fn apply_theme(theme: Theme) {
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
                    Theme::Crimson => POPUP_CSS_CRIMSON,
                };
                let _ = provider.load_from_data(css);
                cur.set(Some(theme));
            }
        });
    });
}

#[cfg(target_os = "linux")]
pub(crate) fn resolve_theme(app: &AppHandle, theme: Option<&str>) -> Theme {
    match theme {
        Some("light") => Theme::Light,
        Some("crimson") => Theme::Crimson,
        Some("dark") => Theme::Dark,
        _ => crate::read_settings(app, |s| s.theme).unwrap_or(Theme::Dark),
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn create_popover(
    ui_view: &webkit2gtk::WebView,
    modal: bool,
    can_focus: bool,
) -> (gtk::Popover, gtk::Box) {
    use gtk::prelude::{ContainerExt, PopoverExt, StyleContextExt, WidgetExt};

    let popover = gtk::Popover::new(Some(ui_view));
    popover.set_modal(modal);
    popover.set_can_focus(can_focus);
    popover.set_position(gtk::PositionType::Bottom);
    popover.set_constrain_to(gtk::PopoverConstraint::Window);
    popover.style_context().add_class("mirlum-popup");

    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.set_can_focus(false);
    card.style_context().add_class("mirlum-popup-card");
    popover.add(&card);

    (popover, card)
}

#[cfg(target_os = "linux")]
pub(crate) fn set_popover_anchor(
    popover: &gtk::Popover,
    ui_view: &webkit2gtk::WebView,
    x: f64,
    y: f64,
    width: f64,
    min_width: i32,
) -> (i32, i32, i32) {
    use gtk::prelude::{PopoverExt, WidgetExt};
    let max_w = ui_view.allocation().width();
    let (rx, ry, rw) = clamp_popup_rect(x, y, width, (max_w > 1).then_some(max_w), min_width);
    let rect = gdk::Rectangle::new(rx, ry, rw, 1);
    popover.set_pointing_to(&rect);
    (rx, ry, rw)
}

#[cfg(target_os = "linux")]
pub(crate) fn bind_pointer_hover(
    widget: &impl gtk::prelude::IsA<gtk::Widget>,
    row: Option<gtk::ListBoxRow>,
) {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    let enter_row = row.clone();
    widget.connect_enter_notify_event(move |w, _| {
        if let Some(r) = &enter_row {
            r.style_context().add_class("is-hover");
        }
        if let Some(win) = w.window() {
            let cursor = gdk::Cursor::from_name(&w.display(), "pointer");
            win.set_cursor(cursor.as_ref());
        }
        glib::Propagation::Proceed
    });
    let leave_row = row;
    widget.connect_leave_notify_event(move |w, _| {
        if let Some(r) = &leave_row {
            r.style_context().remove_class("is-hover");
        }
        if let Some(win) = w.window() {
            win.set_cursor(None);
        }
        glib::Propagation::Proceed
    });
}

#[cfg(target_os = "linux")]
fn make_icon_button(icon_name: &str, tooltip: &str) -> gtk::Button {
    use gtk::prelude::{ButtonExt, StyleContextExt, WidgetExt};
    let btn = gtk::Button::from_icon_name(Some(icon_name), gtk::IconSize::Menu);
    btn.set_relief(gtk::ReliefStyle::None);
    btn.set_can_focus(false);
    btn.set_tooltip_text(Some(tooltip));
    btn.style_context().add_class("mirlum-popup-icon-btn");
    bind_pointer_hover(&btn, None);
    btn
}

#[cfg(target_os = "linux")]
#[derive(Clone)]
struct PopupLifecycle {
    expected_open: std::rc::Rc<std::cell::Cell<bool>>,
    reshown: std::rc::Rc<std::cell::Cell<bool>>,
    popup_gen: std::rc::Rc<std::cell::Cell<u64>>,
    opened_at: std::rc::Rc<std::cell::Cell<std::time::Instant>>,
}

#[cfg(target_os = "linux")]
impl PopupLifecycle {
    fn new() -> Self {
        Self {
            expected_open: std::rc::Rc::new(std::cell::Cell::new(false)),
            reshown: std::rc::Rc::new(std::cell::Cell::new(false)),
            popup_gen: std::rc::Rc::new(std::cell::Cell::new(0)),
            opened_at: std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now())),
        }
    }

    fn mark_open(&self, gen: u64, freshly_shown: bool) {
        self.popup_gen.set(gen);
        self.expected_open.set(true);
        if freshly_shown {
            self.reshown.set(false);
            self.opened_at.set(std::time::Instant::now());
        }
    }

    fn hide_popover(&self, popover: &gtk::Popover) {
        use gtk::prelude::WidgetExt;
        self.expected_open.set(false);
        if popover.is_visible() {
            popover.hide();
        }
    }

    fn attach_closed(&self, popover: &gtk::Popover, app: AppHandle, event: &'static str) {
        use gtk::prelude::{PopoverExt, WidgetExt};
        let life = self.clone();
        popover.connect_closed(move |pop| {
            let gen = life.popup_gen.get();
            if should_reshow_spurious_close(
                life.expected_open.get(),
                life.reshown.get(),
                life.opened_at.get().elapsed().as_millis(),
            ) {
                life.reshown.set(true);
                let retry_pop = pop.clone();
                let retry_life = life.clone();
                glib::idle_add_local_once(move || {
                    if retry_life.expected_open.get()
                        && retry_life.popup_gen.get() == gen
                        && !retry_pop.is_visible()
                    {
                        retry_pop.show();
                    }
                });
                return;
            }
            life.expected_open.set(false);
            let _ = app.emit_to(UI_LABEL, event, gen);
        });
    }
}

#[cfg(target_os = "linux")]
fn hide_toolbar_popups_except(keep: &'static str) {
    if keep != "downloads" {
        DOWNLOADS_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    }
    if keep != "history" {
        HISTORY_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    }
    if keep != "zoom" {
        ZOOM_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    }
    if keep != "bookmarks_overflow" {
        BOOKMARKS_OVERFLOW_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    }
    if keep != "suggestions" {
        crate::suggestions_popup::hide_on_main();
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn hide_all_toolbar_popups_on_main() {
    hide_toolbar_popups_except("suggestions");
}

#[cfg(target_os = "linux")]
struct DownloadsPopupState {
    popover: gtk::Popover,
    card: gtk::Box,
    title_label: gtk::Label,
    open_folder_btn: gtk::Button,
    scrolled: gtk::ScrolledWindow,
    listbox: gtk::ListBox,
    show_all_btn: gtk::Button,
    rows: Vec<gtk::ListBoxRow>,
    items: Vec<DownloadsPopupItem>,
    labels: DownloadsPopupLabels,
    last_rect: (i32, i32, i32),
    lifecycle: PopupLifecycle,
}

#[cfg(target_os = "linux")]
fn build_download_row(
    app: &AppHandle,
    item: &DownloadsPopupItem,
    labels: &DownloadsPopupLabels,
) -> gtk::ListBoxRow {
    use gtk::prelude::{
        BoxExt, ButtonExt, ContainerExt, LabelExt, ListBoxRowExt, ProgressBarExt, StyleContextExt,
        WidgetExt,
    };

    let row = gtk::ListBoxRow::new();
    row.set_can_focus(false);
    row.set_selectable(false);
    row.set_activatable(false);
    row.style_context().add_class("mirlum-popup-row");

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    hbox.set_can_focus(false);

    let meta = gtk::Box::new(gtk::Orientation::Vertical, 2);
    meta.set_hexpand(true);

    let name = gtk::Label::new(Some(&item.filename));
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    name.set_single_line_mode(true);
    name.set_tooltip_text(Some(&item.filename));
    name.style_context().add_class("mirlum-popup-row-title");
    meta.pack_start(&name, false, false, 0);

    let status = gtk::Label::new(Some(&item.status_label));
    status.set_xalign(0.0);
    status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    status.set_single_line_mode(true);
    status.style_context().add_class("mirlum-popup-badge");
    meta.pack_start(&status, false, false, 0);

    if item.status == "downloading" {
        let bar = gtk::ProgressBar::new();
        let frac = (item.progress as f64 / 100.0).clamp(0.04, 1.0);
        bar.set_fraction(frac);
        bar.style_context().add_class("mirlum-popup-progress");
        meta.pack_start(&bar, false, false, 2);
    }

    hbox.pack_start(&meta, true, true, 0);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    actions.set_valign(gtk::Align::Center);
    let dl_id = item.id;

    if item.status == "downloading" {
        let cancel_btn = make_icon_button("window-close-symbolic", &labels.cancel);
        let emit_app = app.clone();
        cancel_btn.connect_clicked(move |_| {
            let _ = emit_app.emit_to(
                UI_LABEL,
                "downloads-popup-action",
                DownloadsActionPayload {
                    action: "cancel",
                    id: Some(dl_id),
                },
            );
        });
        actions.pack_start(&cancel_btn, false, false, 0);
    } else {
        if item.status == "done" {
            let open_btn = make_icon_button("document-open-symbolic", &labels.open_file);
            let emit_app = app.clone();
            open_btn.connect_clicked(move |_| {
                let _ = emit_app.emit_to(
                    UI_LABEL,
                    "downloads-popup-action",
                    DownloadsActionPayload {
                        action: "open",
                        id: Some(dl_id),
                    },
                );
            });
            actions.pack_start(&open_btn, false, false, 0);
        }
        if item.has_path {
            let reveal_btn = make_icon_button("folder-open-symbolic", &labels.show_in_folder);
            let emit_app = app.clone();
            reveal_btn.connect_clicked(move |_| {
                let _ = emit_app.emit_to(
                    UI_LABEL,
                    "downloads-popup-action",
                    DownloadsActionPayload {
                        action: "reveal",
                        id: Some(dl_id),
                    },
                );
            });
            actions.pack_start(&reveal_btn, false, false, 0);
        }
    }

    hbox.pack_end(&actions, false, false, 0);
    row.add(&hbox);
    row
}

#[cfg(target_os = "linux")]
pub(crate) fn show_downloads_popup(
    app: &AppHandle,
    mut items: Vec<DownloadsPopupItem>,
    labels: DownloadsPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: u64,
) -> bool {
    use gtk::prelude::{
        BoxExt, ButtonExt, Cast, ContainerExt, LabelExt, ListBoxExt, ListBoxRowExt, PopoverExt,
        ScrolledWindowExt, StyleContextExt, WidgetExt,
    };

    items.truncate(8);
    let Some(ui) = app.get_webview(UI_LABEL) else {
        return false;
    };
    let resolved_theme = resolve_theme(app, theme.as_deref());
    let app_for_ui = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        hide_toolbar_popups_except("downloads");

        DOWNLOADS_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            if let Some(state) = guard.as_ref() {
                if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>())
                {
                    state.popover.set_relative_to(Some(&ui_view));
                }
            } else {
                let (popover, card) = create_popover(&ui_view, true, false);
                let head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                head.style_context().add_class("mirlum-popup-head");

                let title_label = gtk::Label::new(Some(&labels.title));
                title_label.set_xalign(0.0);
                title_label.set_hexpand(true);
                title_label.style_context().add_class("mirlum-popup-title");
                head.pack_start(&title_label, true, true, 0);

                let open_folder_btn = make_icon_button("folder-open-symbolic", &labels.open_folder);
                let emit_folder = app_for_ui.clone();
                open_folder_btn.connect_clicked(move |_| {
                    let _ = emit_folder.emit_to(
                        UI_LABEL,
                        "downloads-popup-action",
                        DownloadsActionPayload {
                            action: "open_folder",
                            id: None,
                        },
                    );
                });
                head.pack_end(&open_folder_btn, false, false, 0);
                card.pack_start(&head, false, false, 0);

                let top_sep = gtk::Separator::new(gtk::Orientation::Horizontal);
                top_sep.style_context().add_class("mirlum-popup-sep");
                card.pack_start(&top_sep, false, false, 0);

                let scrolled =
                    gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
                scrolled.set_can_focus(false);
                scrolled.set_shadow_type(gtk::ShadowType::None);
                scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
                scrolled.set_propagate_natural_height(true);
                scrolled.set_max_content_height(DOWNLOADS_MAX_HEIGHT);

                let listbox = gtk::ListBox::new();
                listbox.set_can_focus(false);
                listbox.set_selection_mode(gtk::SelectionMode::None);
                listbox.set_activate_on_single_click(false);
                scrolled.add(&listbox);
                card.pack_start(&scrolled, true, true, 0);

                let foot_sep = gtk::Separator::new(gtk::Orientation::Horizontal);
                foot_sep.style_context().add_class("mirlum-popup-sep");
                card.pack_start(&foot_sep, false, false, 0);

                let show_all_btn = gtk::Button::with_label(&labels.show_all);
                show_all_btn.set_relief(gtk::ReliefStyle::None);
                show_all_btn.set_can_focus(false);
                show_all_btn
                    .style_context()
                    .add_class("mirlum-popup-link-btn");
                bind_pointer_hover(&show_all_btn, None);
                let lifecycle = PopupLifecycle::new();
                let emit_all = app_for_ui.clone();
                let pop_for_all = popover.clone();
                let life_for_all = lifecycle.clone();
                show_all_btn.connect_clicked(move |_| {
                    life_for_all.hide_popover(&pop_for_all);
                    let _ = emit_all.emit_to(
                        UI_LABEL,
                        "downloads-popup-action",
                        DownloadsActionPayload {
                            action: "show_all",
                            id: None,
                        },
                    );
                });
                card.pack_start(&show_all_btn, false, false, 0);

                lifecycle.attach_closed(&popover, app_for_ui.clone(), "downloads-popup-closed");

                *guard = Some(DownloadsPopupState {
                    popover,
                    card,
                    title_label,
                    open_folder_btn,
                    scrolled,
                    listbox,
                    show_all_btn,
                    rows: Vec::new(),
                    items: Vec::new(),
                    labels: labels.clone(),
                    last_rect: (0, 0, 0),
                    lifecycle,
                });
            }

            let Some(state) = guard.as_mut() else {
                return;
            };
            let labels_changed = state.labels != labels;
            if labels_changed {
                state.title_label.set_text(&labels.title);
                state
                    .open_folder_btn
                    .set_tooltip_text(Some(&labels.open_folder));
                state.show_all_btn.set_label(&labels.show_all);
                state.labels = labels.clone();
            }
            if state.items != items || state.rows.is_empty() || labels_changed {
                for row in state.rows.drain(..) {
                    state.listbox.remove(&row);
                }
                if items.is_empty() {
                    let row = gtk::ListBoxRow::new();
                    row.set_can_focus(false);
                    row.set_selectable(false);
                    row.set_activatable(false);
                    let empty = gtk::Label::new(Some(&state.labels.empty));
                    empty.style_context().add_class("mirlum-popup-empty");
                    row.add(&empty);
                    state.listbox.add(&row);
                    state.rows.push(row);
                } else {
                    for item in &items {
                        let row = build_download_row(&app_for_ui, item, &state.labels);
                        state.listbox.add(&row);
                        state.rows.push(row);
                    }
                }
                state.items = items;
                state.listbox.show_all();
            }

            let rect_tuple = set_popover_anchor(&state.popover, &ui_view, x, y, width, 240);
            if state.last_rect != rect_tuple {
                let inner_w = (rect_tuple.2 - POPOVER_CHROME_X).max(200);
                state.scrolled.set_min_content_width(inner_w);
                state.card.set_size_request(inner_w, -1);
                state.last_rect = rect_tuple;
            }
            let was_visible = state.popover.is_visible();
            state.lifecycle.mark_open(popup_gen, !was_visible);
            if !was_visible {
                state.card.show_all();
                state.popover.show();
            }
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_downloads_popup(
    _app: &AppHandle,
    _items: Vec<DownloadsPopupItem>,
    _labels: DownloadsPopupLabels,
    _x: f64,
    _y: f64,
    _width: f64,
    _theme: Option<String>,
    _popup_gen: u64,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn hide_downloads_popup(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        DOWNLOADS_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_downloads_popup(_app: &AppHandle) {}

#[cfg(target_os = "linux")]
struct HistoryPopupState {
    popover: gtk::Popover,
    card: gtk::Box,
    search: gtk::SearchEntry,
    scrolled: gtk::ScrolledWindow,
    listbox: gtk::ListBox,
    open_all_btn: gtk::Button,
    rows: Vec<gtk::ListBoxRow>,
    all_items: std::rc::Rc<std::cell::RefCell<Vec<HistoryPopupItem>>>,
    labels: std::rc::Rc<std::cell::RefCell<HistoryPopupLabels>>,
    last_rect: (i32, i32, i32),
    lifecycle: PopupLifecycle,
}

#[cfg(target_os = "linux")]
fn populate_history_rows(
    app: &AppHandle,
    popover: &gtk::Popover,
    lifecycle: &PopupLifecycle,
    listbox: &gtk::ListBox,
    rows: &mut Vec<gtk::ListBoxRow>,
    all_items: &[HistoryPopupItem],
    labels: &HistoryPopupLabels,
    query: &str,
) {
    use gtk::prelude::{
        BoxExt, ContainerExt, EventBoxExt, LabelExt, ListBoxRowExt, StyleContextExt,
        WidgetExt, WidgetExtManual,
    };

    for row in rows.drain(..) {
        listbox.remove(&row);
    }

    let needle = query.trim().to_lowercase();
    let filtered: Vec<&HistoryPopupItem> = all_items
        .iter()
        .filter(|entry| {
            if needle.is_empty() {
                return true;
            }
            entry.title.to_lowercase().contains(&needle)
                || entry.url.to_lowercase().contains(&needle)
        })
        .take(25)
        .collect();

    if filtered.is_empty() {
        let row = gtk::ListBoxRow::new();
        row.set_can_focus(false);
        row.set_selectable(false);
        row.set_activatable(false);
        let msg = if needle.is_empty() {
            &labels.empty
        } else {
            &labels.no_matches
        };
        let empty = gtk::Label::new(Some(msg));
        empty.style_context().add_class("mirlum-popup-empty");
        row.add(&empty);
        listbox.add(&row);
        rows.push(row);
    } else {
        for entry in filtered {
            let row = gtk::ListBoxRow::new();
            row.set_can_focus(false);
            row.set_selectable(false);
            row.set_activatable(false);
            row.style_context().add_class("mirlum-popup-row");

            let eb = gtk::EventBox::new();
            eb.set_visible_window(false);
            eb.set_can_focus(false);
            eb.set_above_child(true);
            eb.add_events(
                gdk::EventMask::BUTTON_PRESS_MASK
                    | gdk::EventMask::ENTER_NOTIFY_MASK
                    | gdk::EventMask::LEAVE_NOTIFY_MASK,
            );

            let vbox = gtk::Box::new(gtk::Orientation::Vertical, 1);
            let title_text = if entry.title.is_empty() {
                entry.url.as_str()
            } else {
                entry.title.as_str()
            };
            let title = gtk::Label::new(Some(title_text));
            title.set_xalign(0.0);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title.set_single_line_mode(true);
            title.style_context().add_class("mirlum-popup-row-title");
            vbox.pack_start(&title, false, false, 0);

            let url = gtk::Label::new(Some(&entry.url));
            url.set_xalign(0.0);
            url.set_ellipsize(gtk::pango::EllipsizeMode::End);
            url.set_single_line_mode(true);
            url.style_context().add_class("mirlum-popup-row-url");
            vbox.pack_start(&url, false, false, 0);

            eb.add(&vbox);
            eb.set_tooltip_text(Some(&entry.url));
            row.add(&eb);
            bind_pointer_hover(&eb, Some(row.clone()));

            let emit_app = app.clone();
            let pop_close = popover.clone();
            let life_close = lifecycle.clone();
            let pick_url = entry.url.clone();
            eb.connect_button_press_event(move |_, ev| {
                if ev.event_type() != gdk::EventType::ButtonPress || ev.button() != 1 {
                    return glib::Propagation::Proceed;
                }
                let mods = ev.state();
                let new_tab = mods.contains(gdk::ModifierType::CONTROL_MASK)
                    || mods.contains(gdk::ModifierType::META_MASK);
                let next_app = emit_app.clone();
                let next_url = pick_url.clone();
                life_close.hide_popover(&pop_close);
                glib::idle_add_local_once(move || {
                    let _ = next_app.emit_to(
                        UI_LABEL,
                        "history-popup-pick",
                        HistoryPickPayload {
                            url: next_url,
                            new_tab,
                        },
                    );
                });
                glib::Propagation::Stop
            });

            listbox.add(&row);
            rows.push(row);
        }
    }
    listbox.show_all();
}

#[cfg(target_os = "linux")]
pub(crate) fn show_history_popup(
    app: &AppHandle,
    items: Vec<HistoryPopupItem>,
    labels: HistoryPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: u64,
) -> bool {
    use gtk::prelude::{
        BoxExt, ButtonExt, Cast, ContainerExt, EntryExt, ListBoxExt, PopoverExt,
        ScrolledWindowExt, SearchEntryExt, StyleContextExt, WidgetExt,
    };

    let Some(ui) = app.get_webview(UI_LABEL) else {
        return false;
    };
    let resolved_theme = resolve_theme(app, theme.as_deref());
    let app_for_ui = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        hide_toolbar_popups_except("history");

        let mut just_opened = false;
        HISTORY_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            if let Some(state) = guard.as_ref() {
                if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>())
                {
                    state.popover.set_relative_to(Some(&ui_view));
                }
            } else {
                let (popover, card) = create_popover(&ui_view, true, true);
                let search = gtk::SearchEntry::new();
                search.set_placeholder_text(Some(&labels.search_placeholder));
                search.style_context().add_class("mirlum-popup-search");
                card.pack_start(&search, false, false, 0);

                let top_sep = gtk::Separator::new(gtk::Orientation::Horizontal);
                top_sep.style_context().add_class("mirlum-popup-sep");
                card.pack_start(&top_sep, false, false, 0);

                let scrolled =
                    gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
                scrolled.set_can_focus(false);
                scrolled.set_shadow_type(gtk::ShadowType::None);
                scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
                scrolled.set_propagate_natural_height(true);
                scrolled.set_max_content_height(HISTORY_MAX_HEIGHT);

                let listbox = gtk::ListBox::new();
                listbox.set_can_focus(false);
                listbox.set_selection_mode(gtk::SelectionMode::None);
                listbox.set_activate_on_single_click(false);
                scrolled.add(&listbox);
                card.pack_start(&scrolled, true, true, 0);

                let foot_sep = gtk::Separator::new(gtk::Orientation::Horizontal);
                foot_sep.style_context().add_class("mirlum-popup-sep");
                card.pack_start(&foot_sep, false, false, 0);

                let open_all_btn = gtk::Button::with_label(&labels.open_all);
                open_all_btn.set_relief(gtk::ReliefStyle::None);
                open_all_btn.set_can_focus(false);
                open_all_btn
                    .style_context()
                    .add_class("mirlum-popup-link-btn");
                bind_pointer_hover(&open_all_btn, None);
                let lifecycle = PopupLifecycle::new();
                let emit_all = app_for_ui.clone();
                let pop_all = popover.clone();
                let life_all = lifecycle.clone();
                open_all_btn.connect_clicked(move |_| {
                    life_all.hide_popover(&pop_all);
                    let _ = emit_all.emit_to(UI_LABEL, "history-popup-open-all", ());
                });
                card.pack_start(&open_all_btn, false, false, 0);

                let all_items =
                    std::rc::Rc::new(std::cell::RefCell::new(Vec::<HistoryPopupItem>::new()));
                let shared_labels = std::rc::Rc::new(std::cell::RefCell::new(labels.clone()));

                let items_for_search = all_items.clone();
                let labels_for_search = shared_labels.clone();
                let app_for_search = app_for_ui.clone();
                let pop_for_search = popover.clone();
                let life_for_search = lifecycle.clone();
                let lb_for_search = listbox.clone();
                search.connect_search_changed(move |entry| {
                    let q = entry.text();
                    HISTORY_STATE.with(|s| {
                        if let Ok(mut guard) = s.try_borrow_mut() {
                            if let Some(st) = guard.as_mut() {
                                populate_history_rows(
                                    &app_for_search,
                                    &pop_for_search,
                                    &life_for_search,
                                    &lb_for_search,
                                    &mut st.rows,
                                    &items_for_search.borrow(),
                                    &labels_for_search.borrow(),
                                    q.as_str(),
                                );
                            }
                        }
                    });
                });

                let pop_for_key = popover.clone();
                let life_for_key = lifecycle.clone();
                search.connect_key_press_event(move |_, ev| {
                    if ev.keyval() == gdk::keys::constants::Escape {
                        life_for_key.hide_popover(&pop_for_key);
                        return glib::Propagation::Stop;
                    }
                    glib::Propagation::Proceed
                });

                lifecycle.attach_closed(&popover, app_for_ui.clone(), "history-popup-closed");

                *guard = Some(HistoryPopupState {
                    popover,
                    card,
                    search,
                    scrolled,
                    listbox,
                    open_all_btn,
                    rows: Vec::new(),
                    all_items,
                    labels: shared_labels,
                    last_rect: (0, 0, 0),
                    lifecycle,
                });
            }

            let Some(state) = guard.as_mut() else {
                return;
            };
            let was_visible = state.popover.is_visible();
            if *state.labels.borrow() != labels {
                state
                    .search
                    .set_placeholder_text(Some(&labels.search_placeholder));
                state.open_all_btn.set_label(&labels.open_all);
                *state.labels.borrow_mut() = labels.clone();
            }
            let query = if was_visible {
                state.search.text().to_string()
            } else {
                state.search.set_text("");
                String::new()
            };
            *state.all_items.borrow_mut() = items;
            populate_history_rows(
                &app_for_ui,
                &state.popover,
                &state.lifecycle,
                &state.listbox,
                &mut state.rows,
                &state.all_items.borrow(),
                &state.labels.borrow(),
                &query,
            );

            let rect_tuple = set_popover_anchor(&state.popover, &ui_view, x, y, width, 240);
            if state.last_rect != rect_tuple {
                let inner_w = (rect_tuple.2 - POPOVER_CHROME_X).max(200);
                state.scrolled.set_min_content_width(inner_w);
                state.card.set_size_request(inner_w, -1);
                state.last_rect = rect_tuple;
            }
            state.lifecycle.mark_open(popup_gen, !was_visible);
            if !was_visible {
                state.card.show_all();
                state.popover.show();
                just_opened = true;
            }
        });

        if just_opened {
            HISTORY_STATE.with(|slot| {
                if let Some(st) = slot.borrow().as_ref() {
                    st.search.grab_focus();
                }
            });
        }
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_history_popup(
    _app: &AppHandle,
    _items: Vec<HistoryPopupItem>,
    _labels: HistoryPopupLabels,
    _x: f64,
    _y: f64,
    _width: f64,
    _theme: Option<String>,
    _popup_gen: u64,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn hide_history_popup(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        HISTORY_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_history_popup(_app: &AppHandle) {}

#[cfg(target_os = "linux")]
struct ZoomPopupState {
    popover: gtk::Popover,
    card: gtk::Box,
    out_btn: gtk::Button,
    reset_btn: gtk::Button,
    in_btn: gtk::Button,
    lifecycle: PopupLifecycle,
}

#[cfg(target_os = "linux")]
pub(crate) fn show_zoom_popup(
    app: &AppHandle,
    zoom_percent: u32,
    labels: ZoomPopupLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: u64,
) -> bool {
    use gtk::prelude::{BoxExt, ButtonExt, Cast, PopoverExt, StyleContextExt, WidgetExt};

    let Some(ui) = app.get_webview(UI_LABEL) else {
        return false;
    };
    let resolved_theme = resolve_theme(app, theme.as_deref());
    let app_for_ui = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        hide_toolbar_popups_except("zoom");

        ZOOM_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            if let Some(state) = guard.as_ref() {
                if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>())
                {
                    state.popover.set_relative_to(Some(&ui_view));
                }
            } else {
                let (popover, card) = create_popover(&ui_view, true, false);
                card.style_context().add_class("is-compact");

                let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 2);

                let out_btn = gtk::Button::with_label("−");
                out_btn.set_relief(gtk::ReliefStyle::None);
                out_btn.set_can_focus(false);
                out_btn.style_context().add_class("mirlum-popup-zoom-btn");
                bind_pointer_hover(&out_btn, None);
                let emit_out = app_for_ui.clone();
                out_btn.connect_clicked(move |_| {
                    let _ = emit_out.emit_to(
                        UI_LABEL,
                        "zoom-popup-action",
                        ZoomActionPayload { action: "out" },
                    );
                });

                let reset_btn = gtk::Button::with_label(&format!("{}%", zoom_percent));
                reset_btn.set_relief(gtk::ReliefStyle::None);
                reset_btn.set_can_focus(false);
                reset_btn.style_context().add_class("mirlum-popup-zoom-btn");
                bind_pointer_hover(&reset_btn, None);
                let emit_reset = app_for_ui.clone();
                reset_btn.connect_clicked(move |_| {
                    let _ = emit_reset.emit_to(
                        UI_LABEL,
                        "zoom-popup-action",
                        ZoomActionPayload { action: "reset" },
                    );
                });

                let in_btn = gtk::Button::with_label("+");
                in_btn.set_relief(gtk::ReliefStyle::None);
                in_btn.set_can_focus(false);
                in_btn.style_context().add_class("mirlum-popup-zoom-btn");
                bind_pointer_hover(&in_btn, None);
                let emit_in = app_for_ui.clone();
                in_btn.connect_clicked(move |_| {
                    let _ = emit_in.emit_to(
                        UI_LABEL,
                        "zoom-popup-action",
                        ZoomActionPayload { action: "in" },
                    );
                });

                hbox.pack_start(&out_btn, false, false, 0);
                hbox.pack_start(&reset_btn, true, true, 0);
                hbox.pack_start(&in_btn, false, false, 0);
                card.pack_start(&hbox, false, false, 0);

                let lifecycle = PopupLifecycle::new();
                lifecycle.attach_closed(&popover, app_for_ui.clone(), "zoom-popup-closed");

                *guard = Some(ZoomPopupState {
                    popover,
                    card,
                    out_btn,
                    reset_btn,
                    in_btn,
                    lifecycle,
                });
            }

            let Some(state) = guard.as_mut() else {
                return;
            };
            state.out_btn.set_tooltip_text(Some(&labels.zoom_out));
            state.reset_btn.set_label(&format!("{}%", zoom_percent));
            state.reset_btn.set_tooltip_text(Some(&labels.reset));
            state.in_btn.set_tooltip_text(Some(&labels.zoom_in));

            let _ = set_popover_anchor(&state.popover, &ui_view, x, y, width, 120);
            let was_visible = state.popover.is_visible();
            state.lifecycle.mark_open(popup_gen, !was_visible);
            if !was_visible {
                state.card.show_all();
                state.popover.show();
            }
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn show_zoom_popup(
    _app: &AppHandle,
    _zoom_percent: u32,
    _labels: ZoomPopupLabels,
    _x: f64,
    _y: f64,
    _width: f64,
    _theme: Option<String>,
    _popup_gen: u64,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn hide_zoom_popup(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        ZOOM_STATE.with(|s| {
            if let Some(st) = s.borrow().as_ref() {
                st.lifecycle.hide_popover(&st.popover);
            }
        });
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_zoom_popup(_app: &AppHandle) {}

#[cfg(target_os = "linux")]
const OVERFLOW_DRAG_THRESHOLD_PX: f64 = 5.0;

#[cfg(any(target_os = "linux", test))]
fn compute_overflow_drop_slot(y: f64, row_bounds: &[(i32, i32)]) -> Option<usize> {
    if row_bounds.is_empty() {
        return None;
    }
    for (idx, &(top, height)) in row_bounds.iter().enumerate() {
        if y < (top as f64) + (height as f64) / 2.0 {
            return Some(idx);
        }
    }
    Some(row_bounds.len())
}

#[cfg(any(target_os = "linux", test))]
fn overflow_target_index(from_index: usize, slot: usize) -> Option<usize> {
    if slot == from_index || slot == from_index + 1 {
        return None;
    }
    Some(if slot > from_index { slot - 1 } else { slot })
}

#[cfg(target_os = "linux")]
#[derive(Clone)]
struct BookmarksOverflowDragState {
    url: String,
    from_index: usize,
    start_card_x: f64,
    start_card_y: f64,
    ctrl_or_meta: bool,
    dragging: bool,
    dragging_out: bool,
    target_slot: Option<usize>,
    last_ui_x: f64,
    last_ui_y: f64,
}

#[cfg(target_os = "linux")]
struct BookmarksOverflowPopupState {
    popover: gtk::Popover,
    card: gtk::Box,
    scrolled: gtk::ScrolledWindow,
    listbox: gtk::ListBox,
    rows: Vec<gtk::ListBoxRow>,
    items: Vec<BookmarksOverflowItem>,
    labels: BookmarksOverflowLabels,
    theme: Theme,
    last_rect: (i32, i32, i32),
    lifecycle: PopupLifecycle,
    drag: Option<BookmarksOverflowDragState>,
    external_drop_slot: Option<usize>,
}

#[cfg(target_os = "linux")]
fn update_external_overflow_drop_styles(state: &BookmarksOverflowPopupState, slot: Option<usize>) {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    let count = state.rows.len();
    for (idx, row) in state.rows.iter().enumerate() {
        let ctx = row.style_context();
        ctx.remove_class("is-hover");
        ctx.remove_class("is-dragging");
        if slot == Some(idx) {
            ctx.add_class("is-drop-before");
        } else {
            ctx.remove_class("is-drop-before");
        }
        if slot == Some(count) && idx + 1 == count {
            ctx.add_class("is-drop-after");
        } else {
            ctx.remove_class("is-drop-after");
        }
    }
}

#[cfg(target_os = "linux")]
fn clear_overflow_drag_styles(state: &BookmarksOverflowPopupState) {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    state.card.style_context().remove_class("is-dragging-out");
    for row in &state.rows {
        let ctx = row.style_context();
        ctx.remove_class("is-dragging");
        ctx.remove_class("is-drop-before");
        ctx.remove_class("is-drop-after");
        ctx.remove_class("is-hover");
    }
    if let Some(win) = state.card.window() {
        win.set_cursor(None);
    }
}

#[cfg(target_os = "linux")]
fn update_overflow_drop_styles(
    state: &BookmarksOverflowPopupState,
    from_index: usize,
    slot: Option<usize>,
    dragging_out: bool,
) {
    use gtk::prelude::{StyleContextExt, WidgetExt};
    if dragging_out {
        state.card.style_context().add_class("is-dragging-out");
    } else {
        state.card.style_context().remove_class("is-dragging-out");
    }
    let count = state.rows.len();
    let effective_slot = slot.filter(|&s| !dragging_out && overflow_target_index(from_index, s).is_some());
    for (idx, row) in state.rows.iter().enumerate() {
        let ctx = row.style_context();
        ctx.remove_class("is-hover");
        if idx == from_index {
            ctx.add_class("is-dragging");
        } else {
            ctx.remove_class("is-dragging");
        }
        let drop_before = effective_slot == Some(idx);
        let drop_after = effective_slot == Some(count) && idx + 1 == count;
        if drop_before {
            ctx.add_class("is-drop-before");
        } else {
            ctx.remove_class("is-drop-before");
        }
        if drop_after {
            ctx.add_class("is-drop-after");
        } else {
            ctx.remove_class("is-drop-after");
        }
    }
}

#[cfg(target_os = "linux")]
fn pointer_to_ui_coords(
    eb: &gtk::EventBox,
    card: &gtk::Box,
    ui_view: &webkit2gtk::WebView,
    last_rect: (i32, i32, i32),
    ex: f64,
    ey: f64,
) -> (i32, i32, f64, f64) {
    use gtk::prelude::WidgetExt;
    let (cx, cy) = eb
        .translate_coordinates(card, ex.round() as i32, ey.round() as i32)
        .unwrap_or((ex.round() as i32, ey.round() as i32));
    if let Some((ux, uy)) = eb.translate_coordinates(ui_view, ex.round() as i32, ey.round() as i32) {
        return (cx, cy, ux as f64, uy as f64);
    }
    let card_w = card.allocated_width().max(1);
    let (rx, ry, rw) = last_rect;
    let ux = (rx + rw - card_w).max(0) as f64 + cx as f64;
    let uy = (ry + POPOVER_TAIL_OFFSET + 1) as f64 + cy as f64;
    (cx, cy, ux, uy)
}

#[cfg(target_os = "linux")]
fn rebuild_overflow_rows(state: &mut BookmarksOverflowPopupState, app: &AppHandle, ui_view: &webkit2gtk::WebView) {
    use gtk::prelude::{ContainerExt, WidgetExt};
    for row in state.rows.drain(..) {
        state.listbox.remove(&row);
    }
    let labels = state.labels.clone();
    let theme = state.theme;
    let popover = state.popover.clone();
    let lifecycle = state.lifecycle.clone();
    let items_snapshot = state.items.clone();
    for item in &items_snapshot {
        let row = build_bookmarks_overflow_row(
            app,
            ui_view,
            &popover,
            &lifecycle,
            item,
            &labels,
            theme,
        );
        state.listbox.add(&row);
        state.rows.push(row);
    }
    state.listbox.show_all();
}

#[cfg(target_os = "linux")]
fn build_bookmarks_overflow_row(
    app: &AppHandle,
    ui_view: &webkit2gtk::WebView,
    popover: &gtk::Popover,
    lifecycle: &PopupLifecycle,
    item: &BookmarksOverflowItem,
    labels: &BookmarksOverflowLabels,
    theme: Theme,
) -> gtk::ListBoxRow {
    use gtk::prelude::{
        BoxExt, ContainerExt, EventBoxExt, ImageExt, LabelExt, ListBoxRowExt, StyleContextExt,
        WidgetExt, WidgetExtManual,
    };

    let row = gtk::ListBoxRow::new();
    row.set_can_focus(false);
    row.set_selectable(false);
    row.set_activatable(false);
    row.style_context().add_class("mirlum-popup-row");

    let eb = gtk::EventBox::new();
    eb.set_visible_window(false);
    eb.set_can_focus(false);
    eb.set_above_child(true);
    eb.add_events(
        gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::BUTTON_RELEASE_MASK
            | gdk::EventMask::POINTER_MOTION_MASK
            | gdk::EventMask::BUTTON1_MOTION_MASK
            | gdk::EventMask::ENTER_NOTIFY_MASK
            | gdk::EventMask::LEAVE_NOTIFY_MASK,
    );

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let muted_color = match theme {
        Theme::Dark => "#8a8a8a",
        Theme::Light => "#666666",
        Theme::Crimson => "#9e948a",
    };

    if let Some(fav_url) = crate::context_menu::resolve_favicon_url(item.favicon.clone()) {
        let icon = gtk::Image::new();
        icon.set_size_request(16, 16);
        if let Some(pb) = crate::context_menu::svg_pixbuf(
            crate::context_menu::fallback_icon_body(&item.url),
            muted_color,
            16,
        ) {
            icon.set_from_pixbuf(Some(&pb));
        }
        crate::context_menu::load_cached_or_fetch_favicon(fav_url, icon.clone());
        hbox.pack_start(&icon, false, false, 0);
    } else if !item.monogram.trim().is_empty() {
        let badge = gtk::Label::new(Some(item.monogram.trim()));
        badge.set_size_request(16, 16);
        badge.set_valign(gtk::Align::Center);
        badge.set_xalign(0.5);
        badge.style_context().add_class("mirlum-popup-monogram");
        hbox.pack_start(&badge, false, false, 0);
    } else {
        let icon = gtk::Image::new();
        icon.set_size_request(16, 16);
        if let Some(pb) = crate::context_menu::svg_pixbuf(
            crate::context_menu::fallback_icon_body(&item.url),
            muted_color,
            16,
        ) {
            icon.set_from_pixbuf(Some(&pb));
        }
        hbox.pack_start(&icon, false, false, 0);
    }

    let title_text = if item.title.trim().is_empty() {
        item.url.as_str()
    } else {
        item.title.as_str()
    };
    let title = gtk::Label::new(Some(title_text));
    title.set_xalign(0.0);
    title.set_hexpand(true);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_single_line_mode(true);
    title.style_context().add_class("mirlum-popup-row-title");
    hbox.pack_start(&title, true, true, 0);

    let tooltip = if item.title.trim().is_empty() {
        item.url.clone()
    } else {
        format!("{}\n{}", item.title.trim(), item.url)
    };
    eb.set_tooltip_text(Some(&tooltip));
    eb.add(&hbox);
    row.add(&eb);
    bind_pointer_hover(&eb, Some(row.clone()));

    let emit_app = app.clone();
    let ui_for_press = ui_view.clone();
    let pop_close = popover.clone();
    let life_close = lifecycle.clone();
    let target_url = item.url.clone();
    let lbls = labels.clone();
    eb.connect_button_press_event(move |eb_ref, ev| {
        if ev.event_type() != gdk::EventType::ButtonPress {
            return glib::Propagation::Proceed;
        }
        let btn = ev.button();
        if btn == 1 {
            let mods = ev.state();
            let ctrl_or_meta = mods.contains(gdk::ModifierType::CONTROL_MASK)
                || mods.contains(gdk::ModifierType::META_MASK);
            let (ex, ey) = ev.position();
            BOOKMARKS_OVERFLOW_STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().as_mut() {
                    let from_index = state
                        .items
                        .iter()
                        .position(|it| it.url == target_url)
                        .unwrap_or(0);
                    let (cx, cy, ux, uy) = pointer_to_ui_coords(
                        eb_ref,
                        &state.card,
                        &ui_for_press,
                        state.last_rect,
                        ex,
                        ey,
                    );
                    state.drag = Some(BookmarksOverflowDragState {
                        url: target_url.clone(),
                        from_index,
                        start_card_x: cx as f64,
                        start_card_y: cy as f64,
                        ctrl_or_meta,
                        dragging: false,
                        dragging_out: false,
                        target_slot: None,
                        last_ui_x: ux,
                        last_ui_y: uy,
                    });
                }
            });
            return glib::Propagation::Stop;
        }
        if btn == 2 {
            let next_app = emit_app.clone();
            let next_url = target_url.clone();
            life_close.hide_popover(&pop_close);
            glib::idle_add_local_once(move || {
                let _ = next_app.emit_to(
                    UI_LABEL,
                    "bookmarks-overflow-action",
                    BookmarksOverflowActionPayload {
                        action: "open_new_tab",
                        url: next_url,
                    },
                );
            });
            return glib::Propagation::Stop;
        }
        if btn == 3 {
            let entries = [
                ("open", lbls.open.as_str(), false, "arrowRight"),
                ("open_new_tab", lbls.open_in_new_tab.as_str(), false, "external"),
                ("rename", lbls.rename.as_str(), false, "pencil"),
                ("separator", "", false, ""),
                ("remove", lbls.remove.as_str(), true, "trash"),
            ];
            let next_app = emit_app.clone();
            let next_url = target_url.clone();
            let next_pop = pop_close.clone();
            let next_life = life_close.clone();
            crate::context_menu::popup_overflow_bookmark_menu(
                &ui_for_press,
                theme,
                ev,
                &entries,
                move |action| {
                    let app_cb = next_app.clone();
                    let url_cb = next_url.clone();
                    next_life.hide_popover(&next_pop);
                    glib::idle_add_local_once(move || {
                        let _ = app_cb.emit_to(
                            UI_LABEL,
                            "bookmarks-overflow-action",
                            BookmarksOverflowActionPayload { action, url: url_cb },
                        );
                    });
                },
            );
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });

    let app_for_motion = app.clone();
    let ui_for_motion = ui_view.clone();
    let motion_url = item.url.clone();
    eb.connect_motion_notify_event(move |eb_ref, ev| {
        let (ex, ey) = ev.position();
        let mut emit_drag: Option<BookmarksOverflowDragPayload> = None;
        BOOKMARKS_OVERFLOW_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(state) = guard.as_mut() else {
                return;
            };
            let Some(mut drag) = state.drag.take() else {
                return;
            };
            if drag.url != motion_url {
                state.drag = Some(drag);
                return;
            }
            let (cx, cy, ux, uy) = pointer_to_ui_coords(
                eb_ref,
                &state.card,
                &ui_for_motion,
                state.last_rect,
                ex,
                ey,
            );
            drag.last_ui_x = ux;
            drag.last_ui_y = uy;
            if !drag.dragging {
                let dist = (cx as f64 - drag.start_card_x).hypot(cy as f64 - drag.start_card_y);
                if dist < OVERFLOW_DRAG_THRESHOLD_PX {
                    state.drag = Some(drag);
                    return;
                }
                drag.dragging = true;
                if let Some(win) = state.card.window() {
                    let cursor = gdk::Cursor::from_name(&state.card.display(), "grabbing");
                    win.set_cursor(cursor.as_ref());
                }
            }
            let card_w = state.card.allocated_width();
            let card_h = state.card.allocated_height();
            let out_of_card = if drag.dragging_out {
                cx < 0 || cx > card_w || cy < 0 || cy > card_h
            } else {
                cy < -4 || cx < -12 || cx > card_w + 12 || cy > card_h + 12
            };
            if out_of_card {
                drag.dragging_out = true;
                drag.target_slot = None;
                update_overflow_drop_styles(state, drag.from_index, None, true);
                emit_drag = Some(BookmarksOverflowDragPayload {
                    phase: "move",
                    url: drag.url.clone(),
                    x: ux,
                    y: uy,
                });
            } else {
                if drag.dragging_out {
                    drag.dragging_out = false;
                    emit_drag = Some(BookmarksOverflowDragPayload {
                        phase: "cancel",
                        url: drag.url.clone(),
                        x: ux,
                        y: uy,
                    });
                }
                let ly = eb_ref
                    .translate_coordinates(&state.listbox, ex.round() as i32, ey.round() as i32)
                    .map(|(_, y)| y as f64)
                    .unwrap_or(cy as f64);
                let bounds: Vec<(i32, i32)> = state
                    .rows
                    .iter()
                    .map(|r| {
                        let alloc = r.allocation();
                        (alloc.y(), alloc.height())
                    })
                    .collect();
                let next_slot = compute_overflow_drop_slot(ly, &bounds);
                drag.target_slot = next_slot;
                update_overflow_drop_styles(state, drag.from_index, next_slot, false);
            }
            state.drag = Some(drag);
        });
        if let Some(payload) = emit_drag {
            let _ = app_for_motion.emit_to(UI_LABEL, "bookmarks-overflow-drag", payload);
        }
        glib::Propagation::Stop
    });

    let app_for_rel = app.clone();
    let ui_for_rel = ui_view.clone();
    let pop_rel = popover.clone();
    let life_rel = lifecycle.clone();
    let rel_url = item.url.clone();
    eb.connect_button_release_event(move |eb_ref, ev| {
        if ev.button() != 1 {
            return glib::Propagation::Proceed;
        }
        let (ex, ey) = ev.position();
        enum ReleaseOutcome {
            None,
            Click { url: String, new_tab: bool },
            Reorder { url: String, to_slot: usize },
            DropOut { url: String, x: f64, y: f64 },
            CancelDrag { url: String },
        }
        let mut outcome = ReleaseOutcome::None;
        let mut needs_rebuild = false;
        BOOKMARKS_OVERFLOW_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(state) = guard.as_mut() else {
                return;
            };
            let Some(drag) = state.drag.take() else {
                return;
            };
            if drag.url != rel_url {
                clear_overflow_drag_styles(state);
                return;
            }
            let (_, _, ux, uy) = pointer_to_ui_coords(
                eb_ref,
                &state.card,
                &ui_for_rel,
                state.last_rect,
                ex,
                ey,
            );
            clear_overflow_drag_styles(state);
            if !drag.dragging {
                let mods = ev.state();
                let new_tab = drag.ctrl_or_meta
                    || mods.contains(gdk::ModifierType::CONTROL_MASK)
                    || mods.contains(gdk::ModifierType::META_MASK);
                outcome = ReleaseOutcome::Click {
                    url: drag.url,
                    new_tab,
                };
            } else if drag.dragging_out {
                outcome = ReleaseOutcome::DropOut {
                    url: drag.url,
                    x: ux,
                    y: uy,
                };
            } else if let Some(target_slot) = drag.target_slot {
                if let Some(to_slot) = overflow_target_index(drag.from_index, target_slot) {
                    if drag.from_index < state.items.len() && to_slot < state.items.len() {
                        let moved = state.items.remove(drag.from_index);
                        state.items.insert(to_slot, moved);
                        needs_rebuild = true;
                        outcome = ReleaseOutcome::Reorder {
                            url: drag.url,
                            to_slot,
                        };
                    }
                } else {
                    outcome = ReleaseOutcome::CancelDrag { url: drag.url };
                }
            } else {
                outcome = ReleaseOutcome::CancelDrag { url: drag.url };
            }
            if needs_rebuild {
                rebuild_overflow_rows(state, &app_for_rel, &ui_for_rel);
            }
        });

        match outcome {
            ReleaseOutcome::None => {}
            ReleaseOutcome::Click { url, new_tab } => {
                let next_app = app_for_rel.clone();
                life_rel.hide_popover(&pop_rel);
                glib::idle_add_local_once(move || {
                    let _ = next_app.emit_to(
                        UI_LABEL,
                        "bookmarks-overflow-action",
                        BookmarksOverflowActionPayload {
                            action: if new_tab { "open_new_tab" } else { "open" },
                            url,
                        },
                    );
                });
            }
            ReleaseOutcome::Reorder { url, to_slot } => {
                let next_app = app_for_rel.clone();
                glib::idle_add_local_once(move || {
                    let _ = next_app.emit_to(
                        UI_LABEL,
                        "bookmarks-overflow-reorder",
                        BookmarksOverflowReorderPayload { url, to_slot },
                    );
                });
            }
            ReleaseOutcome::DropOut { url, x, y } => {
                let next_app = app_for_rel.clone();
                life_rel.hide_popover(&pop_rel);
                glib::idle_add_local_once(move || {
                    let _ = next_app.emit_to(
                        UI_LABEL,
                        "bookmarks-overflow-drag",
                        BookmarksOverflowDragPayload {
                            phase: "drop",
                            url,
                            x,
                            y,
                        },
                    );
                });
            }
            ReleaseOutcome::CancelDrag { url } => {
                let _ = app_for_rel.emit_to(
                    UI_LABEL,
                    "bookmarks-overflow-drag",
                    BookmarksOverflowDragPayload {
                        phase: "cancel",
                        url,
                        x: 0.0,
                        y: 0.0,
                    },
                );
            }
        }
        glib::Propagation::Stop
    });

    row
}

#[cfg(target_os = "linux")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_bookmarks_overflow_popup(
    app: &AppHandle,
    items: Vec<BookmarksOverflowItem>,
    labels: BookmarksOverflowLabels,
    x: f64,
    y: f64,
    width: f64,
    theme: Option<String>,
    popup_gen: u64,
    drop_mode: bool,
) -> bool {
    use gtk::prelude::{
        BoxExt, Cast, ContainerExt, ListBoxExt, PopoverExt, ScrolledWindowExt, WidgetExt,
    };

    let Some(ui) = app.get_webview(UI_LABEL) else {
        return false;
    };
    let resolved_theme = resolve_theme(app, theme.as_deref());
    let app_for_ui = app.clone();
    let res = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        apply_theme(resolved_theme);
        hide_toolbar_popups_except("bookmarks_overflow");

        BOOKMARKS_OVERFLOW_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            if let Some(state) = guard.as_ref() {
                if state.popover.relative_to().as_ref() != Some(ui_view.upcast_ref::<gtk::Widget>())
                {
                    state.popover.set_relative_to(Some(&ui_view));
                }
            } else {
                let (popover, card) = create_popover(&ui_view, !drop_mode, false);
                let scrolled =
                    gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
                scrolled.set_can_focus(false);
                scrolled.set_shadow_type(gtk::ShadowType::None);
                scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
                scrolled.set_propagate_natural_height(true);
                scrolled.set_max_content_height(BOOKMARKS_OVERFLOW_MAX_HEIGHT);

                let listbox = gtk::ListBox::new();
                listbox.set_can_focus(false);
                listbox.set_selection_mode(gtk::SelectionMode::None);
                listbox.set_activate_on_single_click(false);
                scrolled.add(&listbox);
                card.pack_start(&scrolled, true, true, 0);

                let lifecycle = PopupLifecycle::new();
                lifecycle.attach_closed(
                    &popover,
                    app_for_ui.clone(),
                    "bookmarks-overflow-closed",
                );
                popover.connect_closed(|_| {
                    BOOKMARKS_OVERFLOW_STATE.with(|slot| {
                        if let Some(st) = slot.borrow_mut().as_mut() {
                            st.drag = None;
                            st.external_drop_slot = None;
                            clear_overflow_drag_styles(st);
                        }
                    });
                });

                *guard = Some(BookmarksOverflowPopupState {
                    popover,
                    card,
                    scrolled,
                    listbox,
                    rows: Vec::new(),
                    items: Vec::new(),
                    labels: labels.clone(),
                    theme: resolved_theme,
                    last_rect: (0, 0, 0),
                    lifecycle,
                    drag: None,
                    external_drop_slot: None,
                });
            }

            let Some(state) = guard.as_mut() else {
                return;
            };
            let labels_changed = state.labels != labels;
            let theme_changed = state.theme != resolved_theme;
            if labels_changed {
                state.labels = labels.clone();
            }
            if theme_changed {
                state.theme = resolved_theme;
            }
            if state.items != items || state.rows.is_empty() || labels_changed || theme_changed {
                state.items = items;
                rebuild_overflow_rows(state, &app_for_ui, &ui_view);
            }
            state.drag = None;
            state.external_drop_slot = None;
            clear_overflow_drag_styles(state);
            state.popover.set_modal(!drop_mode);

            let rect_tuple = set_popover_anchor(&state.popover, &ui_view, x, y, width, 200);
            if state.last_rect != rect_tuple {
                let inner_w = (rect_tuple.2 - POPOVER_CHROME_X).max(180);
                state.scrolled.set_min_content_width(inner_w);
                state.card.set_size_request(inner_w, -1);
                state.last_rect = rect_tuple;
            }
            let was_visible = state.popover.is_visible();
            state.lifecycle.mark_open(popup_gen, !was_visible);
            if !was_visible {
                state.card.show_all();
                state.popover.show();
            }
        });
    });
    res.is_ok()
}

#[cfg(not(target_os = "linux"))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_bookmarks_overflow_popup(
    _app: &AppHandle,
    _items: Vec<BookmarksOverflowItem>,
    _labels: BookmarksOverflowLabels,
    _x: f64,
    _y: f64,
    _width: f64,
    _theme: Option<String>,
    _popup_gen: u64,
    _drop_mode: bool,
) -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(crate) fn set_bookmarks_overflow_drop_hint(app: &AppHandle, active: bool, ui_x: f64, ui_y: f64) {
    use gtk::prelude::WidgetExt;
    let Some(ui) = app.get_webview(UI_LABEL) else {
        return;
    };
    let app_for_emit = app.clone();
    let _ = ui.with_webview(move |platform| {
        let ui_view = platform.inner();
        let changed_slot: Option<Option<usize>> = BOOKMARKS_OVERFLOW_STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(state) = guard.as_mut() else {
                return None;
            };
            if !active || !state.popover.is_visible() {
                if state.external_drop_slot.take().is_some() {
                    clear_overflow_drag_styles(state);
                    return Some(None);
                }
                return None;
            }
            let card_w = state.card.allocated_width().max(1);
            let card_h = state.card.allocated_height().max(1);
            let (cx, cy) = ui_view
                .translate_coordinates(&state.card, ui_x.round() as i32, ui_y.round() as i32)
                .unwrap_or_else(|| {
                    let (rx, ry, rw) = state.last_rect;
                    let origin_x = (rx + rw - card_w).max(0);
                    let origin_y = ry + POPOVER_TAIL_OFFSET + 1;
                    (ui_x.round() as i32 - origin_x, ui_y.round() as i32 - origin_y)
                });
            let next_slot = if cx >= -8 && cx <= card_w + 8 && cy >= -6 && cy <= card_h + 8 {
                let ly = ui_view
                    .translate_coordinates(&state.listbox, ui_x.round() as i32, ui_y.round() as i32)
                    .map(|(_, y)| y as f64)
                    .unwrap_or(cy as f64);
                let bounds: Vec<(i32, i32)> = state
                    .rows
                    .iter()
                    .map(|r| {
                        let alloc = r.allocation();
                        (alloc.y(), alloc.height())
                    })
                    .collect();
                compute_overflow_drop_slot(ly, &bounds)
            } else {
                None
            };
            if state.external_drop_slot != next_slot {
                state.external_drop_slot = next_slot;
                update_external_overflow_drop_styles(state, next_slot);
                Some(next_slot)
            } else {
                None
            }
        });
        if let Some(next) = changed_slot {
            let _ = app_for_emit.emit_to(UI_LABEL, "bookmarks-overflow-external-slot", next);
        }
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn set_bookmarks_overflow_drop_hint(_app: &AppHandle, _active: bool, _ui_x: f64, _ui_y: f64) {}

#[cfg(target_os = "linux")]
pub(crate) fn hide_bookmarks_overflow_popup(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        BOOKMARKS_OVERFLOW_STATE.with(|s| {
            let hide_target = if let Some(st) = s.borrow_mut().as_mut() {
                st.drag = None;
                st.external_drop_slot = None;
                clear_overflow_drag_styles(st);
                Some((st.lifecycle.clone(), st.popover.clone()))
            } else {
                None
            };
            if let Some((life, pop)) = hide_target {
                life.hide_popover(&pop);
            }
        });
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn hide_bookmarks_overflow_popup(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::{
        clamp_popup_rect, compute_overflow_drop_slot, overflow_target_index,
        should_reshow_spurious_close, POPOVER_TAIL_OFFSET, SPURIOUS_CLOSE_GUARD_MS,
    };

    #[test]
    fn computes_overflow_drop_slot_and_target_index() {
        let rows = [(0, 32), (34, 32), (68, 32)];
        assert_eq!(compute_overflow_drop_slot(-10.0, &rows), Some(0));
        assert_eq!(compute_overflow_drop_slot(10.0, &rows), Some(0));
        assert_eq!(compute_overflow_drop_slot(20.0, &rows), Some(1));
        assert_eq!(compute_overflow_drop_slot(55.0, &rows), Some(2));
        assert_eq!(compute_overflow_drop_slot(95.0, &rows), Some(3));
        assert_eq!(compute_overflow_drop_slot(10.0, &[]), None);

        assert_eq!(overflow_target_index(1, 0), Some(0));
        assert_eq!(overflow_target_index(1, 1), None);
        assert_eq!(overflow_target_index(1, 2), None);
        assert_eq!(overflow_target_index(1, 3), Some(2));
        assert_eq!(overflow_target_index(0, 3), Some(2));
    }

    #[test]
    fn reshow_guard_only_allows_single_spurious_close_within_window() {
        assert!(should_reshow_spurious_close(true, false, 0));
        assert!(should_reshow_spurious_close(true, false, SPURIOUS_CLOSE_GUARD_MS - 1));
        assert!(!should_reshow_spurious_close(true, false, SPURIOUS_CLOSE_GUARD_MS));
        assert!(!should_reshow_spurious_close(true, true, 10));
        assert!(!should_reshow_spurious_close(false, false, 10));
    }

    #[test]
    fn clamps_popup_rect_within_window_and_offsets_tail() {
        assert_eq!(
            clamp_popup_rect(120.4, 74.6, 540.2, Some(1200), 160),
            (120, 75 - POPOVER_TAIL_OFFSET - 1, 540)
        );
        assert_eq!(
            clamp_popup_rect(10.0, 5.0, 300.0, Some(1200), 160),
            (10, 0, 300)
        );
        assert_eq!(
            clamp_popup_rect(1000.0, 80.0, 320.0, Some(1200), 200),
            (880, 69, 320)
        );
        assert_eq!(
            clamp_popup_rect(0.0, 0.0, 20.0, Some(1200), 160),
            (0, 0, 160)
        );
        assert_eq!(
            clamp_popup_rect(f64::NAN, f64::INFINITY, f64::NEG_INFINITY, Some(800), 160),
            (0, 0, 160)
        );
    }
}
