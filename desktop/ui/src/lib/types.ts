export type TabPosition = "top" | "left";
export type FindBarPosition = "top" | "bottom";
export type BookmarksBarMode = "always" | "new_tab" | "hidden";
export type SearchEngine = "duckduckgo" | "brave" | "google" | "startpage";
export type StartupMode = "clean" | "restore";
export type AddressSuggestionsMode = "full" | "compact";
export type Language = "en" | "ru" | "uk";
export type Theme = "dark" | "light" | "crimson";
export type DownloadsButtonMode = "always" | "auto";
export type HistoryOpenMode = "tab" | "popup";
export type NewTabShortcutsMode = "custom" | "recent" | "mixed";
export type WindowControlsMode = "full" | "close-only";

export interface Tab {
  id: number;
  url: string;
  title: string;
  loading: boolean;
  can_go_back: boolean;
  can_go_forward: boolean;
  has_webview: boolean;
  unloaded: boolean;
  pinned: boolean;
  favicon: string | null;
  folder_id: number | null;
  zoom: number;
}

export interface Folder {
  id: number;
  name: string;
  collapsed: boolean;
}

export interface TabsSnapshot {
  tabs: Tab[];
  folders: Folder[];
  active_tab_id: number;
}

export interface NavState {
  url: string;
  title: string;
  loading: boolean;
  can_go_back: boolean;
  can_go_forward: boolean;
  zoom: number;
}

export interface Settings {
  tab_position: TabPosition;
  search_engine: SearchEngine;
  startup_mode: StartupMode;
  restore_session: boolean;
  home_page: string;
  adblock_enabled: boolean;
  address_suggestions_mode: AddressSuggestionsMode;
  newtab_suggestions_enabled: boolean;
  language: Language;
  theme: Theme;
  tab_bar_layout: string[];
  tab_bar_right_layout: string[];
  toolbar_layout: string[];
  downloads_button_mode: DownloadsButtonMode;
  history_open_mode: HistoryOpenMode;
  new_tab_shortcuts_mode: NewTabShortcutsMode;
  new_tab_shortcuts_limit: number;
  smooth_scrolling: boolean;
  find_bar_position: FindBarPosition;
  bookmarks_bar_mode: BookmarksBarMode;
  sidebar_collapsed: boolean;
}

export type SettingsPatch = Partial<Settings>;

export interface HistoryEntry {
  url: string;
  title: string;
  visited_at: number;
  visit_count: number;
}

export interface BookmarkEntry {
  id: number;
  url: string;
  title: string;
  created_at: number;
}

export interface ShortcutEntry {
  id: number;
  title: string;
  url: string;
}

export interface Suggestion {
  url: string;
  title: string;
  is_bookmark: boolean;
}

export interface DetectedBrowserProfile {
  id: string;
  browser: string;
  profile: string;
  bookmarks_path: string | null;
  has_bookmarks: boolean;
  has_cookies: boolean;
}

export interface BookmarkImportResult {
  added: number;
  skipped: number;
  canceled: boolean;
}

export interface BookmarkExportResult {
  exported: number;
  path: string;
  canceled: boolean;
}

export interface CookieImportResult {
  imported: number;
  skipped: number;
  failed: number;
  canceled: boolean;
}

export interface LibrarySnapshot {
  history: HistoryEntry[];
  bookmarks: BookmarkEntry[];
  shortcuts: ShortcutEntry[];
}

export interface DownloadItem {
  id: number;
  filename: string;
  path: string;
  received: number;
  total: number;
  progress: number;
  status: string;
}

export interface FilterListInfo {
  name: string;
  bytes: number;
}

export interface FilterStatus {
  busy: boolean;
  message: string;
}

export interface FindCountPayload {
  tab_id: number;
  count: number;
}

export type ContextMenuItem =
  | {
      type?: "item";
      id?: string;
      label: string;
      icon?: string;
      disabled?: boolean;
      checked?: boolean;
      danger?: boolean;
      action: () => void | Promise<void>;
    }
  | {
      type: "separator";
    };

export interface ContextMenuOptions {
  preserveFocus?: boolean;
  needsOverlay?: boolean;
  overlayHeight?: number;
  onClose?: () => void;
}

export interface NativeContextMenuEntry {
  kind: "item" | "separator";
  label?: string;
  icon?: string | null;
  disabled?: boolean;
  checked?: boolean | null;
  danger?: boolean;
  action_id?: number;
}

export interface SuggestionPopupItem {
  title: string;
  url: string;
  kind: string;
  is_bookmark: boolean;
  badge: string | null;
}

export interface DownloadsPopupItem {
  id: number;
  filename: string;
  status: string;
  status_label: string;
  progress: number;
  has_path: boolean;
}

export interface DownloadsPopupLabels {
  title: string;
  open_folder: string;
  empty: string;
  show_all: string;
  cancel: string;
  open_file: string;
  show_in_folder: string;
}

export interface HistoryPopupItem {
  title: string;
  url: string;
}

export interface HistoryPopupLabels {
  search_placeholder: string;
  empty: string;
  no_matches: string;
  open_all: string;
}

export interface BookmarksOverflowItem {
  title: string;
  url: string;
  favicon: string | null;
  monogram: string;
}

export interface BookmarksOverflowLabels {
  open: string;
  open_in_new_tab: string;
  rename: string;
  remove: string;
}

export interface BookmarksOverflowActionPayload {
  action: "open" | "open_new_tab" | "rename" | "remove";
  url: string;
}

export interface BookmarksOverflowReorderPayload {
  url: string;
  to_slot: number;
}

export interface BookmarksOverflowDragPayload {
  phase: "move" | "drop" | "cancel";
  url: string;
  x: number;
  y: number;
}

export interface ZoomPopupLabels {
  zoom_out: string;
  reset: string;
  zoom_in: string;
}

export interface FolderPopupItem {
  id: number;
  label: string;
  url: string;
  favicon: string | null;
  active: boolean;
  unloaded: boolean;
  close_tooltip: string;
}

export interface IpcCommandMap {
  get_incognito_mode: { args: Record<string, never>; result: boolean };
  open_incognito_window: { args: Record<string, never>; result: void };
  get_window_controls_mode: {
    args: Record<string, never>;
    result: WindowControlsMode;
  };
  get_settings: { args: Record<string, never>; result: Settings };
  update_settings: { args: { patch: SettingsPatch }; result: Settings };
  refresh_filters: { args: Record<string, never>; result: void };
  get_filter_lists_info: {
    args: Record<string, never>;
    result: FilterListInfo[];
  };
  clear_filter_cache: { args: Record<string, never>; result: void };
  get_custom_filters: { args: Record<string, never>; result: string };
  save_custom_filters: { args: { content: string }; result: void };
  get_tab_position: { args: Record<string, never>; result: TabPosition };
  set_ui_overlay: { args: { height: number; bottomHeight?: number }; result: void };
  set_customizing_toolbar: { args: { active: boolean }; result: void };
  clipboard_read_text: { args: Record<string, never>; result: string };
  clipboard_write_text: { args: { text: string }; result: void };
  get_downloads: { args: Record<string, never>; result: DownloadItem[] };
  download_cancel: { args: { id: number }; result: void };
  download_open: { args: { id: number }; result: void };
  download_reveal: { args: { id: number }; result: void };
  downloads_clear_finished: { args: Record<string, never>; result: void };
  downloads_open_dir: { args: Record<string, never>; result: void };
  get_library_state: { args: Record<string, never>; result: LibrarySnapshot };
  get_suggestions: { args: { query: string }; result: Suggestion[] };
  bookmark_toggle: {
    args: { url: string; title: string };
    result: LibrarySnapshot;
  };
  bookmark_remove: { args: { url: string }; result: LibrarySnapshot };
  bookmark_rename: {
    args: { url: string; title: string };
    result: LibrarySnapshot;
  };
  bookmark_reorder: {
    args: { url: string; toIndex: number };
    result: LibrarySnapshot;
  };
  history_list: {
    args: { query?: string; limit?: number };
    result: HistoryEntry[];
  };
  history_delete: { args: { url: string }; result: LibrarySnapshot };
  bookmark_list: { args: Record<string, never>; result: BookmarkEntry[] };
  history_clear: { args: Record<string, never>; result: LibrarySnapshot };
  history_clear_today: { args: Record<string, never>; result: LibrarySnapshot };
  import_detect_browsers: {
    args: Record<string, never>;
    result: DetectedBrowserProfile[];
  };
  import_bookmarks_from_file: {
    args: { path?: string | null };
    result: BookmarkImportResult;
  };
  import_bookmarks_from_browser: {
    args: { profileId: string };
    result: BookmarkImportResult;
  };
  export_bookmarks_html: {
    args: { path?: string | null };
    result: BookmarkExportResult;
  };
  import_cookies_from_file: {
    args: { path?: string | null };
    result: CookieImportResult;
  };
  get_tabs_state: { args: Record<string, never>; result: TabsSnapshot };
  tab_create: {
    args: { url?: string | null; folder_id?: number | null };
    result: number;
  };
  tab_switch: { args: { id: number }; result: void };
  tab_cycle: { args: { forward: boolean }; result: void };
  tab_select_index: { args: { index: number }; result: void };
  zoom_adjust: { args: { delta: number }; result: void };
  tab_set_zoom: { args: { tab_id: number; factor: number }; result: number };
  tab_reset_zoom: { args: { tab_id: number }; result: number };
  find_in_page: { args: { query: string }; result: void };
  find_next: { args: Record<string, never>; result: void };
  find_previous: { args: Record<string, never>; result: void };
  find_finish: { args: Record<string, never>; result: void };
  toggle_devtools: { args: Record<string, never>; result: void };
  stop_loading: { args: Record<string, never>; result: void };
  folder_create: { args: { name: string }; result: Folder };
  folder_rename: { args: { id: number; name: string }; result: void };
  folder_toggle: { args: { id: number }; result: void };
  folder_delete: { args: { id: number; deleteTabs?: boolean }; result: void };
  folder_delete_dialog: {
    args: {
      id: number;
      title: string;
      message: string;
      cancelLabel: string;
      keepTabsLabel: string;
      deleteTabsLabel: string;
    };
    result: boolean;
  };
  show_folder_popup: {
    args: {
      folder_id: number;
      folder_name: string;
      items: FolderPopupItem[];
      x: number;
      y: number;
      width: number;
      height: number;
    };
    result: boolean;
  };
  show_context_menu: {
    args: { items: NativeContextMenuEntry[]; x: number; y: number };
    result: boolean;
  };
  close_folder_popup: { args: Record<string, never>; result: void };
  show_suggestions_popup: {
    args: {
      items: SuggestionPopupItem[];
      selectedIndex: number | null;
      x: number;
      y: number;
      width: number;
      theme?: Theme;
    };
    result: boolean;
  };
  hide_suggestions_popup: { args: Record<string, never>; result: void };
  show_downloads_popup: {
    args: {
      items: DownloadsPopupItem[];
      labels: DownloadsPopupLabels;
      x: number;
      y: number;
      width: number;
      theme?: Theme;
      popupGen?: number;
    };
    result: boolean;
  };
  hide_downloads_popup: { args: Record<string, never>; result: void };
  show_history_popup: {
    args: {
      items: HistoryPopupItem[];
      labels: HistoryPopupLabels;
      x: number;
      y: number;
      width: number;
      theme?: Theme;
      popupGen?: number;
    };
    result: boolean;
  };
  hide_history_popup: { args: Record<string, never>; result: void };
  show_zoom_popup: {
    args: {
      zoomPercent: number;
      labels: ZoomPopupLabels;
      x: number;
      y: number;
      width: number;
      theme?: Theme;
      popupGen?: number;
    };
    result: boolean;
  };
  hide_zoom_popup: { args: Record<string, never>; result: void };
  show_bookmarks_overflow_popup: {
    args: {
      items: BookmarksOverflowItem[];
      labels: BookmarksOverflowLabels;
      x: number;
      y: number;
      width: number;
      theme?: Theme;
      popupGen?: number;
      dropMode?: boolean;
    };
    result: boolean;
  };
  hide_bookmarks_overflow_popup: { args: Record<string, never>; result: void };
  set_bookmarks_overflow_drop_hint: {
    args: { active: boolean; x: number; y: number };
    result: void;
  };
  tab_move_to_folder: {
    args: { tab_id: number; folder_id: number | null };
    result: void;
  };
  shortcut_add: {
    args: { title: string; url: string };
    result: LibrarySnapshot;
  };
  shortcut_update: {
    args: { id: number; title: string; url: string };
    result: LibrarySnapshot;
  };
  shortcut_remove: { args: { id: number }; result: LibrarySnapshot };
  tab_toggle_pin: { args: { id: number }; result: void };
  tab_duplicate: { args: { id: number }; result: void };
  tab_reopen_closed: { args: Record<string, never>; result: void };
  tab_unload: { args: { id: number }; result: void };
  tab_remove: { args: { id: number }; result: void };
  tab_close: { args: { id: number }; result: void };
  navigate: { args: { url: string }; result: void };
  go_back: { args: Record<string, never>; result: void };
  go_forward: { args: Record<string, never>; result: void };
  reload: { args: Record<string, never>; result: void };
}

export type IpcCommand = keyof IpcCommandMap;

export interface IpcEventMap {
  "tabs-state": TabsSnapshot;
  "nav-state": NavState;
  "settings-state": Settings;
  "tab-position": TabPosition;
  "library-state": LibrarySnapshot;
  "downloads-state": DownloadItem[];
  "filters-status": FilterStatus;
  "context-menu-action": number;
  "context-menu-closed": void;
  "folder-menu-closed": number;
  "downloads-popup-action": { action: "open_folder" | "open" | "reveal" | "cancel" | "show_all"; id?: number };
  "downloads-popup-closed": number;
  "history-popup-pick": { url: string; new_tab: boolean };
  "history-popup-open-all": void;
  "history-popup-closed": number;
  "zoom-popup-action": { action: "out" | "reset" | "in" };
  "zoom-popup-closed": number;
  "bookmarks-overflow-action": BookmarksOverflowActionPayload;
  "bookmarks-overflow-reorder": BookmarksOverflowReorderPayload;
  "bookmarks-overflow-drag": BookmarksOverflowDragPayload;
  "bookmarks-overflow-external-slot": number | null;
  "bookmarks-overflow-closed": number;
  "suggestions-popup-pick": { index: number; new_tab: boolean };
  "find-count": FindCountPayload;
  "hover-url": string;
  "focus-address": void;
  "focus-find": void;
  "open-settings": void;
  "toggle-bookmarks-bar": void;
  "toggle-sidebar": void;
  "escape-pressed": void;
  "window-maximized": boolean;
}

export type IpcEvent = keyof IpcEventMap;
