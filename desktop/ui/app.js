import { ICONS, createSvgIcon } from "./icons.js";
import { createSettingsController } from "./settings.js";
import { createSuggestionsController } from "./suggestions.js";
import { createTabsController } from "./tabs.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const INTERNAL_HISTORY = "mirlum://history";
const INTERNAL_BOOKMARKS = "mirlum://bookmarks";
const INTERNAL_SETTINGS = "mirlum://settings";
const INTERNAL_DOWNLOADS = "mirlum://downloads";
const SUGGESTION_ROW_HEIGHT = 40;
const SUGGESTION_MAX_HEIGHT = 300;
const FIND_BAR_HEIGHT = 40;
const MENU_OVERLAY_HEIGHT = 220;
const MAX_NEWTAB_TILES = 8;

const chrome = document.getElementById("chrome");
const tabPositionBtn = document.getElementById("tab-position-btn");
const newFolderBtn = document.getElementById("new-folder-btn");
const sidebarNewFolderBtn = document.getElementById("sidebar-new-folder-btn");
const sidebarNewTabBtn = document.getElementById("sidebar-new-tab-btn");
const folderChips = document.getElementById("folder-chips");
const folderDropdown = document.getElementById("folder-dropdown");
const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const addressWrap = input.parentElement;
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
const reloadIcon = document.getElementById("reload-icon");
const stopIcon = document.getElementById("stop-icon");
const adblockBtn = document.getElementById("adblock-btn");
const bookmarkBtn = document.getElementById("bookmark-btn");
const downloadsBtn = document.getElementById("downloads-btn");
const downloadsPanel = document.getElementById("downloads-panel");
const downloadsOpenBtn = document.getElementById("downloads-open-btn");
const downloadsList = document.getElementById("downloads-list");
const downloadsEmpty = document.getElementById("downloads-empty");
const libraryBtn = document.getElementById("library-btn");
const progressBar = document.getElementById("progress-bar");
const tabList = document.getElementById("tab-list");
const newTabBtn = document.getElementById("new-tab-btn");
const findBar = document.getElementById("find-bar");
const findInput = document.getElementById("find-input");
const findPrevBtn = document.getElementById("find-prev-btn");
const findNextBtn = document.getElementById("find-next-btn");
const findCloseBtn = document.getElementById("find-close-btn");
const tabContextMenu = document.getElementById("tab-context-menu");
const ctxPinBtn = document.getElementById("ctx-pin");
const ctxDupBtn = document.getElementById("ctx-dup");
const ctxFolders = document.getElementById("ctx-folders");
const ctxCloseBtn = document.getElementById("ctx-close");
const newtabPage = document.getElementById("newtab-page");
const newtabSearchForm = document.getElementById("newtab-search-form");
const newtabSearchInput = document.getElementById("newtab-search-input");
const newtabSearchWrap = newtabSearchInput.parentElement;
const newtabSuggestionsBox = document.getElementById("newtab-suggestions");
const newtabSuggestionsCard = document.getElementById("newtab-suggestions-card");
const newtabGrid = document.getElementById("newtab-grid");
const shortcutForm = document.getElementById("shortcut-form");
const shortcutTitleInput = document.getElementById("shortcut-title-input");
const shortcutUrlInput = document.getElementById("shortcut-url-input");
const shortcutCancelBtn = document.getElementById("shortcut-cancel-btn");
const suggestionsBox = document.getElementById("suggestions");
const suggestionsCard = document.getElementById("suggestions-card");
const libraryPanel = document.getElementById("library-panel");
const libraryTabBookmarks = document.getElementById("library-tab-bookmarks");
const libraryTabHistory = document.getElementById("library-tab-history");
const librarySearch = document.getElementById("library-search");
const historyClearBtn = document.getElementById("history-clear-btn");
const libraryList = document.getElementById("library-list");
const libraryEmpty = document.getElementById("library-empty");
const settingsBtn = document.getElementById("settings-btn");
const settingsPanel = document.getElementById("settings-panel");

let currentUrl = "";
let activeTabTitle = "";
let library = { history: [], bookmarks: [], shortcuts: [] };
let downloads = [];
let activeInternalPage = "";
let activeTabLoading = false;
let findOpen = false;
let escapeHandledAt = 0;
let activeLibraryTab = "history";
let lastOverlayHeight = 0;

function isBlankUrl(url) {
  const trimmed = (url || "").trim().toLowerCase();
  return trimmed === "" || trimmed === "about:blank";
}

function isHttpUrl(url) {
  return url.startsWith("http://") || url.startsWith("https://");
}

function hostFromUrl(url) {
  try {
    return new URL(url).hostname.replace(/^www\./, "") || url;
  } catch {
    return url;
  }
}

function monogramChar(url) {
  const host = hostFromUrl(url || "");
  const match = host.match(/[a-zA-Z0-9]/);
  return match ? match[0].toUpperCase() : "";
}

function internalPageForUrl(url) {
  const normalized = (url || "").trim().replace(/\/+$/, "").toLowerCase();
  if (
    normalized === INTERNAL_HISTORY ||
    normalized === INTERNAL_BOOKMARKS ||
    normalized === INTERNAL_SETTINGS ||
    normalized === INTERNAL_DOWNLOADS
  ) {
    return normalized;
  }
  return "";
}

function entryTitle(entry) {
  const title = (entry.title || "").trim();
  if (title) return title;
  if (entry.url) return hostFromUrl(entry.url);
  return "Untitled";
}

function isBookmarked(url) {
  return library.bookmarks.some((item) => item.url === url);
}

function setLoading(loading) {
  progressBar.classList.toggle("active", loading);
  reloadIcon.hidden = loading;
  stopIcon.hidden = !loading;
  reloadBtn.title = loading ? "Stop" : "Reload";
  reloadBtn.setAttribute("aria-label", loading ? "Stop loading" : "Reload");
}

function makeFallbackBadge(url) {
  const ch = monogramChar(url);
  if (ch) {
    const badge = document.createElement("span");
    badge.className = "tab-monogram";
    badge.textContent = ch;
    return badge;
  }
  return createSvgIcon(ICONS.globe);
}

function createEntryText(entry) {
  const wrap = document.createElement("div");
  wrap.className = "entry-text";

  const title = document.createElement("span");
  title.className = "entry-title";
  title.textContent = entryTitle(entry);

  const url = document.createElement("span");
  url.className = "entry-url";
  url.textContent = entry.url;

  wrap.append(title, url);
  return wrap;
}

let settingsController;
let tabsController;
let addressSuggest;
let newtabSuggest;

function syncOverlayHeight() {
  let height = 0;
  suggestionsBox.style.height = "";
  const count = addressSuggest ? addressSuggest.count() : 0;
  const tabPosition = settingsController ? settingsController.getTabPosition() : "top";
  const mode = settingsController ? settingsController.getAddressSuggestionsMode() : "full";
  if (count > 0 && !suggestionsBox.hidden) {
    height = Math.min(SUGGESTION_MAX_HEIGHT, count * SUGGESTION_ROW_HEIGHT + 30);
    if (mode === "compact") {
      suggestionsBox.style.height = `${height}px`;
    }
  } else if (tabsController && tabsController.hasOpenMenu() && tabPosition === "top") {
    height = MENU_OVERLAY_HEIGHT;
  } else if (findOpen) {
    height = FIND_BAR_HEIGHT;
  }
  if (height !== lastOverlayHeight) {
    lastOverlayHeight = height;
    invoke("set_ui_overlay", { height }).catch(() => {});
  }
}

function hideSuggestions() {
  if (addressSuggest) addressSuggest.hide();
  if (newtabSuggest) newtabSuggest.hide();
}

function openUrl(url, inNewTab) {
  hideSuggestions();
  input.blur();
  if (inNewTab) {
    invoke("tab_create", { url }).catch(() => {});
    return;
  }
  setLoading(true);
  invoke("navigate", { url }).catch(() => setLoading(false));
}

function focusAddress() {
  input.focus();
  input.select();
  addressSuggest.refresh(input.value);
}

function openInternalTab(targetUrl) {
  hideSuggestions();
  const isLibrary = targetUrl === INTERNAL_HISTORY || targetUrl === INTERNAL_BOOKMARKS;
  const existing = tabsController.getTabs().find((tab) => {
    const page = internalPageForUrl(tab.url);
    return isLibrary ? (page === INTERNAL_HISTORY || page === INTERNAL_BOOKMARKS) : page === targetUrl;
  });
  if (existing) {
    if (existing.id !== tabsController.getActiveTabId()) {
      invoke("tab_switch", { id: existing.id }).catch(() => {});
    }
    return;
  }
  invoke("tab_create", { url: targetUrl }).catch(() => {});
}

function openFindBar() {
  if (internalPageForUrl(currentUrl) !== "") return;
  hideSuggestions();
  findOpen = true;
  findBar.hidden = false;
  syncOverlayHeight();
  findInput.focus();
  findInput.select();
}

function closeFindBar() {
  if (!findOpen) return;
  findOpen = false;
  findBar.hidden = true;
  invoke("find_finish").catch(() => {});
  syncOverlayHeight();
}

function hideShortcutForm() {
  shortcutForm.hidden = true;
  shortcutTitleInput.value = "";
  shortcutUrlInput.value = "";
}

function buildNewTabTile(entry, removable) {
  const wrap = document.createElement("div");
  wrap.className = "newtab-tile-wrap";

  const tile = document.createElement("button");
  tile.className = "newtab-tile";
  tile.type = "button";
  tile.title = entry.url;

  const box = document.createElement("span");
  box.className = "newtab-tile-box";
  const letter = monogramChar(entry.url);
  if (letter) {
    box.textContent = letter;
  } else {
    box.append(createSvgIcon(ICONS.globe));
  }

  const label = document.createElement("span");
  label.className = "newtab-tile-label";
  label.textContent = entryTitle(entry);

  tile.append(box, label);
  tile.addEventListener("click", (event) => {
    openUrl(entry.url, event.ctrlKey || event.metaKey);
  });

  if (removable && typeof entry.id === "number") {
    tile.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      invoke("shortcut_remove", { id: entry.id }).catch(() => {});
    });
    const removeBtn = document.createElement("button");
    removeBtn.className = "newtab-tile-remove";
    removeBtn.type = "button";
    removeBtn.title = "Remove shortcut";
    removeBtn.setAttribute("aria-label", "Remove shortcut");
    removeBtn.append(createSvgIcon(ICONS.close));
    removeBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("shortcut_remove", { id: entry.id }).catch(() => {});
    });
    wrap.append(tile, removeBtn);
  } else {
    wrap.append(tile);
  }

  return wrap;
}

function renderNewTabGrid() {
  newtabGrid.replaceChildren();
  const seen = new Set();
  const saved = Array.isArray(library.shortcuts) ? library.shortcuts : [];
  let count = 0;

  for (const s of saved) {
    if (count >= MAX_NEWTAB_TILES) break;
    if (!seen.has(s.url)) {
      seen.add(s.url);
      newtabGrid.append(buildNewTabTile(s, true));
      count += 1;
    }
  }
  for (const b of library.bookmarks) {
    if (count >= MAX_NEWTAB_TILES) break;
    if (!seen.has(b.url)) {
      seen.add(b.url);
      newtabGrid.append(buildNewTabTile(b, false));
      count += 1;
    }
  }
  const sortedHistory = [...library.history].sort((a, b) => (b.visit_count || 1) - (a.visit_count || 1));
  for (const h of sortedHistory) {
    if (count >= MAX_NEWTAB_TILES) break;
    if (!seen.has(h.url)) {
      seen.add(h.url);
      newtabGrid.append(buildNewTabTile(h, false));
      count += 1;
    }
  }

  const addWrap = document.createElement("div");
  addWrap.className = "newtab-tile-wrap";
  const addTile = document.createElement("button");
  addTile.className = "newtab-tile";
  addTile.type = "button";
  addTile.setAttribute("aria-label", "Add shortcut");
  const addBox = document.createElement("span");
  addBox.className = "newtab-tile-box";
  addBox.append(createSvgIcon(ICONS.plus));
  const addLabel = document.createElement("span");
  addLabel.className = "newtab-tile-label";
  addLabel.textContent = "Add";
  addTile.append(addBox, addLabel);
  addTile.addEventListener("click", () => {
    shortcutForm.hidden = false;
    shortcutTitleInput.focus();
  });
  addWrap.append(addTile);
  newtabGrid.append(addWrap);
}

function syncBookmarkButton() {
  const canBookmark = isHttpUrl(currentUrl);
  const saved = canBookmark && isBookmarked(currentUrl);
  bookmarkBtn.disabled = !canBookmark;
  bookmarkBtn.classList.toggle("active", saved);
  bookmarkBtn.setAttribute("aria-pressed", String(saved));
  bookmarkBtn.title = saved ? "Remove bookmark" : "Bookmark";
}

function syncInternalPage(url) {
  const activeTab = tabsController.getActiveTab();
  const isNewTab = Boolean(activeTab && isBlankUrl(url));
  const nextPage = internalPageForUrl(url);
  const changed = nextPage !== activeInternalPage;
  activeInternalPage = nextPage;

  const isLibrary = nextPage === INTERNAL_HISTORY || nextPage === INTERNAL_BOOKMARKS;
  const isSettings = nextPage === INTERNAL_SETTINGS;
  const isDownloads = nextPage === INTERNAL_DOWNLOADS;

  newtabPage.hidden = !isNewTab;
  libraryPanel.hidden = !isLibrary;
  settingsPanel.hidden = !isSettings;
  downloadsPanel.hidden = !isDownloads;
  if (isNewTab) {
    renderNewTabGrid();
  } else {
    hideShortcutForm();
    newtabSuggest.hide();
  }
  if (isDownloads) {
    renderDownloads();
  }
  libraryBtn.classList.toggle("active", isLibrary);
  libraryBtn.setAttribute("aria-expanded", String(isLibrary));
  settingsBtn.classList.toggle("active", isSettings);
  settingsBtn.setAttribute("aria-expanded", String(isSettings));
  downloadsBtn.classList.toggle("active", isDownloads);
  downloadsBtn.setAttribute("aria-expanded", String(isDownloads));

  if (isLibrary) {
    activeLibraryTab = nextPage === INTERNAL_BOOKMARKS ? "bookmarks" : "history";
    renderLibrary();
  }
  if (isSettings && changed) {
    settingsController.onOpened();
  }
  if (!isSettings) {
    settingsController.onClosed();
  }
}

function applyNavState(payload) {
  currentUrl = payload.url || "";
  if (typeof payload.title === "string") {
    activeTabTitle = payload.title;
  }
  if (document.activeElement !== input) {
    input.value = currentUrl;
  }
  activeTabLoading = Boolean(payload.loading);
  setLoading(activeTabLoading);
  const internal = internalPageForUrl(currentUrl) !== "" || isBlankUrl(currentUrl);
  backBtn.disabled = internal || !payload.can_go_back;
  forwardBtn.disabled = internal || !payload.can_go_forward;
  reloadBtn.disabled = internal || currentUrl.length === 0;
  syncBookmarkButton();
  syncInternalPage(currentUrl);
}

function renderLibrary() {
  const isBookmarks = activeLibraryTab === "bookmarks";
  libraryTabBookmarks.classList.toggle("active", isBookmarks);
  libraryTabBookmarks.setAttribute("aria-selected", String(isBookmarks));
  libraryTabHistory.classList.toggle("active", !isBookmarks);
  libraryTabHistory.setAttribute("aria-selected", String(!isBookmarks));

  const allItems = isBookmarks ? library.bookmarks : library.history;
  const needle = librarySearch.value.trim().toLowerCase();
  const items = needle
    ? allItems.filter(
        (entry) =>
          (entry.title || "").toLowerCase().includes(needle) ||
          (entry.url || "").toLowerCase().includes(needle)
      )
    : allItems;
  historyClearBtn.hidden = isBookmarks || allItems.length === 0;
  libraryList.replaceChildren();

  if (items.length === 0) {
    libraryEmpty.textContent = needle ? "No matching entries" : (isBookmarks ? "No bookmarks yet" : "No history yet");
    libraryEmpty.hidden = false;
    return;
  }
  libraryEmpty.hidden = true;

  for (const entry of items) {
    const row = document.createElement("div");
    row.className = "library-row";
    row.setAttribute("role", "listitem");
    row.title = entry.url;

    const actions = document.createElement("div");
    actions.className = "row-actions";

    const newTabAction = document.createElement("button");
    newTabAction.className = "icon-btn row-action-btn";
    newTabAction.type = "button";
    newTabAction.title = "Open in new tab";
    newTabAction.setAttribute("aria-label", "Open in new tab");
    newTabAction.append(createSvgIcon(ICONS.external));
    newTabAction.addEventListener("click", (event) => {
      event.stopPropagation();
      openUrl(entry.url, true);
    });
    actions.append(newTabAction);

    const removeAction = document.createElement("button");
    removeAction.className = "icon-btn row-action-btn";
    removeAction.type = "button";
    removeAction.title = isBookmarks ? "Remove bookmark" : "Delete from history";
    removeAction.setAttribute("aria-label", removeAction.title);
    removeAction.append(createSvgIcon(ICONS.close));
    removeAction.addEventListener("click", (event) => {
      event.stopPropagation();
      const cmd = isBookmarks ? "bookmark_remove" : "history_delete";
      invoke(cmd, { url: entry.url }).catch(() => {});
    });
    actions.append(removeAction);

    row.append(createEntryText(entry), actions);
    row.addEventListener("click", (event) => {
      openUrl(entry.url, event.ctrlKey || event.metaKey);
    });
    libraryList.append(row);
  }
}

function renderDownloads() {
  const hasActive = downloads.some((d) => d.status === "downloading");
  downloadsBtn.classList.toggle("has-badge", hasActive);
  downloadsList.replaceChildren();
  if (downloads.length === 0) {
    downloadsEmpty.hidden = false;
    return;
  }
  downloadsEmpty.hidden = true;
  for (const dl of downloads) {
    const row = document.createElement("div");
    row.className = "library-row";
    row.setAttribute("role", "listitem");
    const text = document.createElement("div");
    text.className = "entry-text";
    const title = document.createElement("span");
    title.className = "entry-title";
    title.textContent = dl.filename;
    const meta = document.createElement("span");
    meta.className = "entry-url";
    const pct = Math.round((dl.progress || 0) * 100);
    meta.textContent = dl.status === "downloading" ? `${pct}%` : dl.status;
    text.append(title, meta);
    if (dl.status === "downloading") {
      const bar = document.createElement("div");
      bar.className = "download-progress";
      const fill = document.createElement("div");
      fill.className = "download-progress-fill";
      fill.style.transform = `scaleX(${Math.max(0, Math.min(1, dl.progress || 0))})`;
      bar.append(fill);
      text.append(bar);
    }
    row.append(text);
    if (dl.status === "downloading") {
      const cancelBtn = document.createElement("button");
      cancelBtn.className = "text-btn";
      cancelBtn.type = "button";
      cancelBtn.textContent = "Cancel";
      cancelBtn.addEventListener("click", () => {
        invoke("download_cancel", { id: dl.id }).catch(() => {});
      });
      row.append(cancelBtn);
    }
    downloadsList.append(row);
  }
}

function applyDownloads(list) {
  downloads = Array.isArray(list) ? list : [];
  renderDownloads();
}

function applyLibraryState(snapshot) {
  if (!snapshot) return;
  library = {
    history: Array.isArray(snapshot.history) ? snapshot.history : [],
    bookmarks: Array.isArray(snapshot.bookmarks) ? snapshot.bookmarks : [],
    shortcuts: Array.isArray(snapshot.shortcuts) ? snapshot.shortcuts : [],
  };
  syncBookmarkButton();
  if (activeInternalPage === INTERNAL_HISTORY || activeInternalPage === INTERNAL_BOOKMARKS) {
    renderLibrary();
  }
  if (!newtabPage.hidden) {
    renderNewTabGrid();
  }
}

function createNewTab() {
  invoke("tab_create", { url: null })
    .then(() => {
      input.focus();
    })
    .catch(() => {});
}

settingsController = createSettingsController({
  chrome,
  invoke,
  tabPositionBtn,
  adblockBtn,
  isSettingsOpen: () => activeInternalPage === INTERNAL_SETTINGS,
  onTabPositionApplied: () => {
    tabsController.hideFolderDropdown();
    tabsController.hideTabContextMenu();
    tabsController.syncTabsDom();
    syncOverlayHeight();
  },
  onAddressSuggestionsModeApplied: () => {
    syncOverlayHeight();
  },
  onNewtabSuggestionsChanged: (enabled) => {
    if (!enabled && newtabSuggest) newtabSuggest.hide();
  },
  onHistoryCleared: applyLibraryState,
});

tabsController = createTabsController({
  invoke,
  tabList,
  folderChips,
  folderDropdown,
  tabContextMenu,
  ctxPinBtn,
  ctxDupBtn,
  ctxFolders,
  ctxCloseBtn,
  internalPageForUrl,
  internalPages: {
    history: INTERNAL_HISTORY,
    bookmarks: INTERNAL_BOOKMARKS,
    settings: INTERNAL_SETTINGS,
    downloads: INTERNAL_DOWNLOADS,
  },
  isHttpUrl,
  hostFromUrl,
  makeFallbackBadge,
  getTabPosition: () => settingsController.getTabPosition(),
  onSyncOverlay: syncOverlayHeight,
  onFocusAddress: focusAddress,
  onActiveTabChanged: (activeTab, switched) => {
    if (switched && findOpen) closeFindBar();
    if (activeTab) applyNavState(activeTab);
  },
});

addressSuggest = createSuggestionsController({
  inputEl: input,
  wrapEl: addressWrap,
  boxEl: suggestionsBox,
  cardEl: suggestionsCard,
  invoke,
  getTabs: () => tabsController.getTabs(),
  getHistory: () => library.history,
  tabLabel: (tab) => tabsController.tabLabel(tab),
  entryTitle,
  isEnabled: () => true,
  isOverlay: true,
  onSyncOverlay: syncOverlayHeight,
  onSwitchTab: (id) => invoke("tab_switch", { id }).catch(() => {}),
  onOpenUrl: openUrl,
  onBlur: () => {
    input.value = currentUrl;
  },
});

newtabSuggest = createSuggestionsController({
  inputEl: newtabSearchInput,
  wrapEl: newtabSearchWrap,
  boxEl: newtabSuggestionsBox,
  cardEl: newtabSuggestionsCard,
  invoke,
  getTabs: () => tabsController.getTabs(),
  getHistory: () => library.history,
  tabLabel: (tab) => tabsController.tabLabel(tab),
  entryTitle,
  isEnabled: () => settingsController.isNewtabSuggestionsEnabled() && !newtabPage.hidden,
  isOverlay: false,
  requireQuery: true,
  onOpen: () => {
    newtabSearchInput.value = "";
  },
  onSwitchTab: (id) => invoke("tab_switch", { id }).catch(() => {}),
  onOpenUrl: openUrl,
});

function handleEscape() {
  const now = Date.now();
  if (now - escapeHandledAt < 50) return false;
  escapeHandledAt = now;
  if (settingsController.handleEscape()) return true;
  if (!shortcutForm.hidden) {
    hideShortcutForm();
    return true;
  }
  if (tabsController.handleEscape()) return true;
  if (addressSuggest.isOpen() || newtabSuggest.isOpen()) {
    hideSuggestions();
    return true;
  }
  if (findOpen) {
    closeFindBar();
    return true;
  }
  if (activeTabLoading) {
    invoke("stop_loading").catch(() => {});
    return true;
  }
  return false;
}

listen("tabs-state", ({ payload }) => tabsController.renderTabs(payload));
listen("nav-state", ({ payload }) => applyNavState(payload));
listen("library-state", ({ payload }) => applyLibraryState(payload));
listen("tab-position", ({ payload }) => settingsController.applyTabPosition(payload));
listen("settings-state", ({ payload }) => settingsController.applySettings(payload));
listen("filters-status", ({ payload }) => settingsController.applyFilterStatus(payload));
listen("downloads-state", ({ payload }) => applyDownloads(payload));
listen("focus-address", () => focusAddress());
listen("focus-find", () => openFindBar());
listen("open-settings", () => openInternalTab(INTERNAL_SETTINGS));
listen("escape-pressed", () => handleEscape());

document.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey && !event.altKey;
  const alt = event.altKey && !event.ctrlKey && !event.shiftKey;

  if (event.key === "Escape") {
    if (handleEscape()) event.preventDefault();
    return;
  }

  if (ctrl && event.key === "Tab") {
    event.preventDefault();
    invoke("tab_cycle", { forward: !event.shiftKey }).catch(() => {});
  } else if (ctrl && event.shiftKey && (key === "t" || key === "е")) {
    event.preventDefault();
    invoke("tab_reopen_closed").catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "t" || key === "е")) {
    event.preventDefault();
    createNewTab();
  } else if (ctrl && !event.shiftKey && (key === "w" || key === "ц")) {
    event.preventDefault();
    const id = tabsController.getActiveTabId();
    if (id !== null) invoke("tab_close", { id }).catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "l" || key === "д")) {
    event.preventDefault();
    focusAddress();
  } else if (ctrl && !event.shiftKey && (key === "f" || key === "а")) {
    event.preventDefault();
    openFindBar();
  } else if (ctrl && !event.shiftKey && (event.key === "," || key === "б")) {
    event.preventDefault();
    openInternalTab(INTERNAL_SETTINGS);
  } else if (ctrl && !event.shiftKey && (key === "r" || key === "к")) {
    event.preventDefault();
    setLoading(true);
    invoke("reload").catch(() => setLoading(false));
  } else if (!event.ctrlKey && !event.altKey && !event.shiftKey && event.key === "F5") {
    event.preventDefault();
    setLoading(true);
    invoke("reload").catch(() => setLoading(false));
  } else if (alt && event.key === "ArrowLeft") {
    event.preventDefault();
    invoke("go_back").catch(() => {});
  } else if (alt && event.key === "ArrowRight") {
    event.preventDefault();
    invoke("go_forward").catch(() => {});
  } else if (ctrl && !event.shiftKey && event.key >= "1" && event.key <= "9") {
    event.preventDefault();
    invoke("tab_select_index", { index: Number(event.key) - 1 }).catch(() => {});
  } else if (ctrl && (event.key === "+" || event.key === "=")) {
    event.preventDefault();
    invoke("zoom_adjust", { delta: 1 }).catch(() => {});
  } else if (ctrl && event.key === "-") {
    event.preventDefault();
    invoke("zoom_adjust", { delta: -1 }).catch(() => {});
  } else if (ctrl && !event.shiftKey && event.key === "0") {
    event.preventDefault();
    invoke("zoom_adjust", { delta: 0 }).catch(() => {});
  }
});

document.addEventListener("click", (event) => {
  tabsController.handleOutsideClick(event.target);
  settingsController.handleOutsideClick(event.target);
  if (addressSuggest.isOpen() && !addressSuggest.contains(event.target)) {
    addressSuggest.hide();
  }
  if (newtabSuggest.isOpen() && !newtabSuggest.contains(event.target)) {
    newtabSuggest.hide();
  }
});

newTabBtn.addEventListener("click", createNewTab);
sidebarNewTabBtn.addEventListener("click", createNewTab);
newFolderBtn.addEventListener("click", () => tabsController.createNewFolder());
sidebarNewFolderBtn.addEventListener("click", () => tabsController.createNewFolder());

bookmarkBtn.addEventListener("click", () => {
  if (!isHttpUrl(currentUrl)) return;
  invoke("bookmark_toggle", { url: currentUrl, title: activeTabTitle })
    .then(applyLibraryState)
    .catch(() => {});
});

downloadsBtn.addEventListener("click", () => openInternalTab(INTERNAL_DOWNLOADS));
downloadsOpenBtn.addEventListener("click", () => invoke("downloads_open_dir").catch(() => {}));
libraryBtn.addEventListener("click", () => openInternalTab(INTERNAL_HISTORY));
settingsBtn.addEventListener("click", () => openInternalTab(INTERNAL_SETTINGS));

libraryTabBookmarks.addEventListener("click", () => invoke("navigate", { url: INTERNAL_BOOKMARKS }).catch(() => {}));
libraryTabHistory.addEventListener("click", () => invoke("navigate", { url: INTERNAL_HISTORY }).catch(() => {}));
librarySearch.addEventListener("input", () => renderLibrary());
historyClearBtn.addEventListener("click", () => {
  invoke("history_clear").then(applyLibraryState).catch(() => {});
});

findInput.addEventListener("input", () => invoke("find_in_page", { query: findInput.value }).catch(() => {}));
findInput.addEventListener("keydown", (event) => {
  if (event.key === "Enter") {
    event.preventDefault();
    invoke(event.shiftKey ? "find_previous" : "find_next").catch(() => {});
  } else if (event.key === "Escape") {
    event.preventDefault();
    event.stopPropagation();
    closeFindBar();
  }
});
findPrevBtn.addEventListener("click", () => invoke("find_previous").catch(() => {}));
findNextBtn.addEventListener("click", () => invoke("find_next").catch(() => {}));
findCloseBtn.addEventListener("click", () => closeFindBar());

newtabSearchForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const value = newtabSearchInput.value.trim();
  if (!value) return;
  newtabSearchInput.value = "";
  openUrl(value, false);
});

shortcutCancelBtn.addEventListener("click", hideShortcutForm);
shortcutForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const title = shortcutTitleInput.value.trim();
  const url = shortcutUrlInput.value.trim();
  if (!url) return;
  invoke("shortcut_add", { title, url })
    .then((snap) => {
      applyLibraryState(snap);
      hideShortcutForm();
    })
    .catch(() => {});
});

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const value = input.value.trim();
  if (!value) return;
  openUrl(value, false);
});

backBtn.addEventListener("click", () => invoke("go_back").catch(() => {}));
forwardBtn.addEventListener("click", () => invoke("go_forward").catch(() => {}));
reloadBtn.addEventListener("click", () => {
  if (activeTabLoading) {
    invoke("stop_loading").catch(() => {});
  } else {
    setLoading(true);
    invoke("reload").catch(() => setLoading(false));
  }
});

invoke("set_ui_overlay", { height: 0 }).catch(() => {});
invoke("get_tabs_state").then((snap) => tabsController.renderTabs(snap)).catch(() => {});
invoke("get_settings").then((s) => settingsController.applySettings(s)).catch(() => {});
invoke("get_library_state").then(applyLibraryState).catch(() => {});
invoke("get_downloads").then(applyDownloads).catch(() => {});
