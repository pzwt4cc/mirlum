import { writable } from "svelte/store";
import { DEFAULT_TAB_BAR_LAYOUT, DEFAULT_TAB_BAR_RIGHT_LAYOUT, DEFAULT_TOOLBAR_LAYOUT } from "./utils.js";

export const tabsStore = writable([]);
export const foldersStore = writable([]);
export const activeTabIdStore = writable(null);
export const navStore = writable({
  url: "",
  title: "",
  loading: false,
  can_go_back: false,
  can_go_forward: false,
  zoom: 1,
});
export const settingsStore = writable({
  tab_position: "top",
  search_engine: "duckduckgo",
  startup_mode: "clean",
  restore_session: false,
  home_page: "",
  adblock_enabled: true,
  address_suggestions_mode: "full",
  newtab_suggestions_enabled: true,
  language: "en",
  theme: "dark",
  tab_bar_layout: [...DEFAULT_TAB_BAR_LAYOUT],
  tab_bar_right_layout: [...DEFAULT_TAB_BAR_RIGHT_LAYOUT],
  toolbar_layout: [...DEFAULT_TOOLBAR_LAYOUT],
  downloads_button_mode: "always",
  history_open_mode: "tab",
  new_tab_shortcuts_mode: "mixed",
  new_tab_shortcuts_limit: 8,
  smooth_scrolling: true,
  find_bar_position: "top",
  bookmarks_bar_mode: "always",
  sidebar_collapsed: false,
});
export const libraryStore = writable({
  history: [],
  bookmarks: [],
  shortcuts: [],
});
export const downloadsStore = writable([]);
export const filterStatusStore = writable({ busy: false, message: "" });
export const dataStatusStore = writable("");
