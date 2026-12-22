import { writable } from "svelte/store";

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
  restore_session: true,
  home_page: "",
  adblock_enabled: true,
  address_suggestions_mode: "full",
  newtab_suggestions_enabled: true,
  ui_scale: 1,
  default_page_zoom: 1,
});
export const libraryStore = writable({
  history: [],
  bookmarks: [],
  shortcuts: [],
});
export const downloadsStore = writable([]);
export const filterStatusStore = writable({ busy: false, message: "" });
export const dataStatusStore = writable("");
