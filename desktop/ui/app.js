const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const INTERNAL_HISTORY = "mirlum://history";
const INTERNAL_BOOKMARKS = "mirlum://bookmarks";
const INTERNAL_SETTINGS = "mirlum://settings";
const INTERNAL_DOWNLOADS = "mirlum://downloads";
const SUGGESTION_ROW_HEIGHT = 42;
const SUGGESTION_MAX_HEIGHT = 268;
const FIND_BAR_HEIGHT = 40;
const MENU_OVERLAY_HEIGHT = 120;

const chrome = document.getElementById("chrome");
const tabPositionBtn = document.getElementById("tab-position-btn");
const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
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
const ctxCloseBtn = document.getElementById("ctx-close");
const newtabPage = document.getElementById("newtab-page");
const newtabSearchForm = document.getElementById("newtab-search-form");
const newtabSearchInput = document.getElementById("newtab-search-input");
const newtabGrid = document.getElementById("newtab-grid");
const suggestionsBox = document.getElementById("suggestions");
const libraryPanel = document.getElementById("library-panel");
const libraryTabBookmarks = document.getElementById("library-tab-bookmarks");
const libraryTabHistory = document.getElementById("library-tab-history");
const librarySearch = document.getElementById("library-search");
const historyClearBtn = document.getElementById("history-clear-btn");
const libraryList = document.getElementById("library-list");
const libraryEmpty = document.getElementById("library-empty");
const settingsBtn = document.getElementById("settings-btn");
const settingsPanel = document.getElementById("settings-panel");
const settingsTabTop = document.getElementById("settings-tab-top");
const settingsTabLeft = document.getElementById("settings-tab-left");
const searchEngineSelect = document.getElementById("search-engine-select");
const homePageInput = document.getElementById("home-page-input");
const restoreSessionToggle = document.getElementById("restore-session-toggle");
const adblockEnabledToggle = document.getElementById("adblock-enabled-toggle");
const filterListsInfo = document.getElementById("filter-lists-info");
const refreshFiltersBtn = document.getElementById("refresh-filters-btn");
const filtersStatus = document.getElementById("filters-status");
const settingsClearHistoryBtn = document.getElementById("settings-clear-history-btn");
const clearFilterCacheBtn = document.getElementById("clear-filter-cache-btn");
const customFiltersInput = document.getElementById("custom-filters-input");
const saveCustomBtn = document.getElementById("save-custom-btn");

let currentUrl = "";
let tabs = [];
let activeTabId = null;
let activeTabTitle = "";
let library = { history: [], bookmarks: [] };
let downloads = [];
let activeInternalPage = "";
let activeTabLoading = false;
let findOpen = false;
let contextMenuTabId = null;
let escapeHandledAt = 0;
let activeLibraryTab = "history";
let suggestions = [];
let selectedSuggestion = -1;
let suggestRequestId = 0;
let lastOverlayHeight = 0;
let tabPosition = "top";
let adblockEnabled = true;

function isHttpUrl(url) {
  return url.startsWith("http://") || url.startsWith("https://");
}

function internalPageForUrl(url) {
  const normalized = (url || "").trim().replace(/\/+$/, "").toLowerCase();
  if (normalized === INTERNAL_HISTORY || normalized === INTERNAL_BOOKMARKS || normalized === INTERNAL_SETTINGS || normalized === INTERNAL_DOWNLOADS) {
    return normalized;
  }
  return "";
}

function entryTitle(entry) {
  const title = (entry.title || "").trim();
  if (title) {
    return title;
  }
  if (entry.url) {
    try {
      return new URL(entry.url).hostname || entry.url;
    } catch {
      return entry.url;
    }
  }
  return "Untitled";
}

function isBookmarked(url) {
  return library.bookmarks.some((item) => item.url === url);
}

function setLoading(loading) {
  progressBar.classList.toggle("active", loading);
}

function applyTabPosition(position) {
  tabPosition = position === "left" ? "left" : "top";
  chrome.dataset.tabPosition = tabPosition;
  const isLeft = tabPosition === "left";
  tabPositionBtn.classList.toggle("active", isLeft);
  tabPositionBtn.setAttribute("aria-pressed", String(isLeft));
  tabPositionBtn.setAttribute("aria-label", isLeft ? "Switch to top tabs" : "Switch to sidebar tabs");
  tabPositionBtn.title = isLeft ? "Top tabs" : "Sidebar tabs";
  settingsTabTop.classList.toggle("active", !isLeft);
  settingsTabLeft.classList.toggle("active", isLeft);
}

function applySettings(settings) {
  if (!settings) {
    return;
  }
  if (settings.tab_position) {
    applyTabPosition(settings.tab_position);
  }
  if (settings.search_engine) {
    searchEngineSelect.value = settings.search_engine;
  }
  if (typeof settings.home_page === "string" && document.activeElement !== homePageInput) {
    homePageInput.value = settings.home_page;
  }
  if (typeof settings.restore_session === "boolean") {
    restoreSessionToggle.checked = settings.restore_session;
  }
  if (typeof settings.adblock_enabled === "boolean") {
    adblockEnabled = settings.adblock_enabled;
    adblockEnabledToggle.checked = adblockEnabled;
    adblockBtn.classList.toggle("active", adblockEnabled);
    adblockBtn.setAttribute("aria-pressed", String(adblockEnabled));
    adblockBtn.title = adblockEnabled ? "Ad blocker on" : "Ad blocker off";
  }
}

function loadFilterListsInfo() {
  invoke("get_filter_lists_info")
    .then((lists) => {
      filterListsInfo.replaceChildren();
      if (!Array.isArray(lists) || lists.length === 0) {
        const empty = document.createElement("span");
        empty.className = "settings-status";
        empty.textContent = "Built-in defaults only";
        filterListsInfo.append(empty);
        return;
      }
      for (const item of lists) {
        const pill = document.createElement("span");
        pill.className = "filter-pill";
        const kb = Math.max(1, Math.round((item.bytes || 0) / 1024));
        pill.textContent = `${item.name} (${kb} KB)`;
        filterListsInfo.append(pill);
      }
    })
    .catch(() => {});
}

function applyFilterStatus(status) {
  if (!status) {
    return;
  }
  const busy = Boolean(status.busy);
  refreshFiltersBtn.disabled = busy;
  saveCustomBtn.disabled = busy;
  filtersStatus.textContent = status.message || "";
  if (!busy && activeInternalPage === INTERNAL_SETTINGS) {
    loadFilterListsInfo();
  }
}

function hideTabContextMenu() {
  if (contextMenuTabId === null) {
    return;
  }
  contextMenuTabId = null;
  tabContextMenu.hidden = true;
  syncOverlayHeight();
}

function openTabContextMenu(tab, x, y) {
  contextMenuTabId = tab.id;
  ctxPinBtn.textContent = tab.pinned ? "Unpin tab" : "Pin tab";
  ctxCloseBtn.disabled = Boolean(tab.pinned);
  const maxLeft = Math.max(8, window.innerWidth - 160);
  const maxTop = Math.max(8, window.innerHeight - 110);
  tabContextMenu.style.left = `${Math.min(x, maxLeft)}px`;
  tabContextMenu.style.top = `${Math.min(y, maxTop)}px`;
  tabContextMenu.hidden = false;
  syncOverlayHeight();
}

function syncOverlayHeight() {
  let height = 0;
  suggestionsBox.style.height = "";
  if (suggestions.length > 0) {
    height = Math.min(SUGGESTION_MAX_HEIGHT, suggestions.length * SUGGESTION_ROW_HEIGHT + 12);
    suggestionsBox.style.height = `${height}px`;
  } else if (contextMenuTabId !== null && tabPosition === "top") {
    height = MENU_OVERLAY_HEIGHT;
  } else if (findOpen) {
    height = FIND_BAR_HEIGHT;
  }
  if (height !== lastOverlayHeight) {
    lastOverlayHeight = height;
    invoke("set_ui_overlay", { height }).catch(() => {});
  }
}

function openFindBar() {
  if (internalPageForUrl(currentUrl) !== "") {
    return;
  }
  hideSuggestions();
  findOpen = true;
  findBar.hidden = false;
  syncOverlayHeight();
  findInput.focus();
  findInput.select();
}

function closeFindBar() {
  if (!findOpen) {
    return;
  }
  findOpen = false;
  findBar.hidden = true;
  invoke("find_finish").catch(() => {});
  syncOverlayHeight();
}

function renderNewTabGrid() {
  newtabGrid.replaceChildren();
  const seen = new Set();
  const items = [];
  for (const b of library.bookmarks) {
    if (items.length >= 8) break;
    if (!seen.has(b.url)) {
      seen.add(b.url);
      items.push(b);
    }
  }
  const sortedHistory = [...library.history].sort((a, b) => (b.visit_count || 1) - (a.visit_count || 1));
  for (const h of sortedHistory) {
    if (items.length >= 8) break;
    if (!seen.has(h.url)) {
      seen.add(h.url);
      items.push(h);
    }
  }
  for (const entry of items) {
    const tile = document.createElement("button");
    tile.className = "newtab-tile";
    tile.type = "button";
    tile.title = entry.url;
    const title = document.createElement("span");
    title.className = "newtab-tile-title";
    title.textContent = entryTitle(entry);
    const host = document.createElement("span");
    host.className = "newtab-tile-url";
    try {
      host.textContent = new URL(entry.url).hostname || entry.url;
    } catch {
      host.textContent = entry.url;
    }
    tile.append(title, host);
    tile.addEventListener("click", (event) => {
      openUrl(entry.url, event.ctrlKey || event.metaKey);
    });
    newtabGrid.append(tile);
  }
}

function syncInternalPage(url) {
  const activeTab = tabs.find((tab) => tab.id === activeTabId);
  const isNewTab = Boolean(activeTab && !activeTab.has_webview && (url || "") === "");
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
    loadFilterListsInfo();
    invoke("get_custom_filters")
      .then((text) => {
        customFiltersInput.value = typeof text === "string" ? text : "";
      })
      .catch(() => {});
  }
}

function syncBookmarkButton() {
  const canBookmark = isHttpUrl(currentUrl);
  const saved = canBookmark && isBookmarked(currentUrl);
  bookmarkBtn.disabled = !canBookmark;
  bookmarkBtn.classList.toggle("active", saved);
  bookmarkBtn.setAttribute("aria-pressed", String(saved));
  bookmarkBtn.title = saved ? "Remove bookmark" : "Bookmark";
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
  const activeTab = tabs.find((tab) => tab.id === activeTabId);
  const internal = internalPageForUrl(currentUrl) !== "" || Boolean(activeTab && !activeTab.has_webview && currentUrl === "");
  backBtn.disabled = internal || !payload.can_go_back;
  forwardBtn.disabled = internal || !payload.can_go_forward;
  reloadBtn.disabled = internal || currentUrl.length === 0;
  syncBookmarkButton();
  syncInternalPage(currentUrl);
}

function tabLabel(tab) {
  const title = (tab.title || "").trim();
  if (title) {
    return title;
  }
  if (tab.url) {
    try {
      return new URL(tab.url).hostname || tab.url;
    } catch {
      return tab.url;
    }
  }
  return "New Tab";
}

function renderTabs(snapshot) {
  if (!snapshot || !Array.isArray(snapshot.tabs)) {
    return;
  }
  tabs = snapshot.tabs;
  const activeId = snapshot.active_tab_id;
  if (activeTabId !== null && activeId !== activeTabId && findOpen) {
    closeFindBar();
  }
  activeTabId = activeId;
  tabList.replaceChildren();

  for (const tab of snapshot.tabs) {
    const isActive = tab.id === activeId;
    const item = document.createElement("div");
    const classes = ["tab"];
    if (isActive) classes.push("active");
    if (tab.pinned) classes.push("pinned");
    item.className = classes.join(" ");
    item.setAttribute("role", "tab");
    item.setAttribute("aria-selected", String(isActive));
    item.title = tab.title || tab.url || "New Tab";

    if (tab.pinned) {
      const pinDot = document.createElement("span");
      pinDot.className = "tab-pin-dot";
      item.append(pinDot);
    } else if (tab.favicon && isHttpUrl(tab.favicon)) {
      const fav = document.createElement("img");
      fav.className = "tab-favicon";
      fav.alt = "";
      fav.src = tab.favicon;
      fav.addEventListener("error", () => {
        fav.replaceWith(Object.assign(document.createElement("span"), { className: "tab-favicon-placeholder" }));
      });
      item.append(fav);
    } else if (isHttpUrl(tab.url || "")) {
      const placeholder = document.createElement("span");
      placeholder.className = "tab-favicon-placeholder";
      item.append(placeholder);
    }

    const titleSpan = document.createElement("span");
    titleSpan.className = "tab-title";
    titleSpan.textContent = tabLabel(tab);
    item.append(titleSpan);

    if (!tab.pinned) {
      const closeBtn = document.createElement("button");
      closeBtn.className = "tab-close";
      closeBtn.type = "button";
      closeBtn.setAttribute("aria-label", "Close tab");
      closeBtn.textContent = "\u00d7";
      closeBtn.addEventListener("click", (event) => {
        event.stopPropagation();
        invoke("tab_close", { id: tab.id }).catch(() => {});
      });
      item.append(closeBtn);
    }

    item.addEventListener("click", () => {
      if (!isActive) {
        invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    });

    item.addEventListener("auxclick", (event) => {
      if (event.button === 1 && !tab.pinned) {
        event.preventDefault();
        invoke("tab_close", { id: tab.id }).catch(() => {});
      }
    });

    item.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      openTabContextMenu(tab, event.clientX, event.clientY);
    });

    tabList.append(item);
  }

  const activeTab = snapshot.tabs.find((tab) => tab.id === activeId);
  if (activeTab) {
    applyNavState(activeTab);
  }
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

function createSvgIcon(paths) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  for (const d of paths) {
    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", d);
    svg.append(path);
  }
  return svg;
}

function hideSuggestions() {
  suggestRequestId += 1;
  suggestions = [];
  selectedSuggestion = -1;
  suggestionsBox.hidden = true;
  suggestionsBox.replaceChildren();
  input.setAttribute("aria-expanded", "false");
  syncOverlayHeight();
}

function renderSuggestions() {
  suggestionsBox.replaceChildren();
  if (suggestions.length === 0) {
    suggestionsBox.hidden = true;
    input.setAttribute("aria-expanded", "false");
    syncOverlayHeight();
    return;
  }

  suggestions.forEach((item, index) => {
    const row = document.createElement("div");
    row.className = index === selectedSuggestion ? "suggestion-row selected" : "suggestion-row";
    row.setAttribute("role", "option");
    row.setAttribute("aria-selected", String(index === selectedSuggestion));
    row.title = item.url;

    const badge = document.createElement("span");
    badge.className = "suggestion-badge";
    badge.textContent = item.is_bookmark ? "\u2605" : "";

    row.append(badge, createEntryText(item));
    row.addEventListener("mousedown", (event) => {
      event.preventDefault();
      openUrl(item.url, event.ctrlKey || event.metaKey);
    });
    suggestionsBox.append(row);
  });

  suggestionsBox.hidden = false;
  input.setAttribute("aria-expanded", "true");
  syncOverlayHeight();
}

function updateSelectedSuggestion(nextIndex) {
  selectedSuggestion = nextIndex;
  const rows = suggestionsBox.children;
  for (let i = 0; i < rows.length; i += 1) {
    const selected = i === selectedSuggestion;
    rows[i].classList.toggle("selected", selected);
    rows[i].setAttribute("aria-selected", String(selected));
  }
}

function openInternalTab(targetUrl) {
  hideSuggestions();
  const isLibrary = targetUrl === INTERNAL_HISTORY || targetUrl === INTERNAL_BOOKMARKS;
  const existing = tabs.find((tab) => {
    const page = internalPageForUrl(tab.url);
    return isLibrary ? (page === INTERNAL_HISTORY || page === INTERNAL_BOOKMARKS) : page === targetUrl;
  });
  if (existing) {
    if (existing.id !== activeTabId) {
      invoke("tab_switch", { id: existing.id }).catch(() => {});
    }
    return;
  }
  invoke("tab_create", { url: targetUrl }).catch(() => {});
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
    ? allItems.filter((entry) => (entry.title || "").toLowerCase().includes(needle) || (entry.url || "").toLowerCase().includes(needle))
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
    newTabAction.append(createSvgIcon(["M14 4h6v6", "M10 14L20 4", "M20 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h5"]));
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
    removeAction.append(createSvgIcon(["M6 6l12 12", "M18 6l-12 12"]));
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
      fill.style.width = `${pct}%`;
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
  if (!snapshot) {
    return;
  }
  library = {
    history: Array.isArray(snapshot.history) ? snapshot.history : [],
    bookmarks: Array.isArray(snapshot.bookmarks) ? snapshot.bookmarks : [],
  };
  syncBookmarkButton();
  if (activeInternalPage === INTERNAL_HISTORY || activeInternalPage === INTERNAL_BOOKMARKS) {
    renderLibrary();
  }
  if (!newtabPage.hidden) {
    renderNewTabGrid();
  }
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
}

listen("tabs-state", ({ payload }) => {
  renderTabs(payload);
});

listen("nav-state", ({ payload }) => {
  applyNavState(payload);
});

listen("library-state", ({ payload }) => {
  applyLibraryState(payload);
});

listen("tab-position", ({ payload }) => {
  applyTabPosition(payload);
});

listen("settings-state", ({ payload }) => {
  applySettings(payload);
});

listen("filters-status", ({ payload }) => {
  applyFilterStatus(payload);
});

listen("downloads-state", ({ payload }) => {
  applyDownloads(payload);
});

function handleEscape() {
  const now = Date.now();
  if (now - escapeHandledAt < 50) {
    return false;
  }
  escapeHandledAt = now;
  if (contextMenuTabId !== null) {
    hideTabContextMenu();
    return true;
  }
  if (suggestions.length > 0) {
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

listen("focus-address", () => {
  focusAddress();
});

listen("focus-find", () => {
  openFindBar();
});

listen("open-settings", () => {
  openInternalTab(INTERNAL_SETTINGS);
});

listen("escape-pressed", () => {
  handleEscape();
});

document.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey && !event.altKey;
  const alt = event.altKey && !event.ctrlKey && !event.shiftKey;

  if (event.key === "Escape") {
    if (handleEscape()) {
      event.preventDefault();
    }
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
    invoke("tab_create", { url: null }).then(() => {
      input.focus();
      input.select();
    }).catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "w" || key === "ц")) {
    event.preventDefault();
    if (activeTabId !== null) {
      invoke("tab_close", { id: activeTabId }).catch(() => {});
    }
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

newTabBtn.addEventListener("click", () => {
  invoke("tab_create", { url: null })
    .then(() => {
      input.focus();
    })
    .catch(() => {});
});

tabPositionBtn.addEventListener("click", () => {
  const next = tabPosition === "left" ? "top" : "left";
  invoke("update_settings", { patch: { tab_position: next } })
    .then(applySettings)
    .catch(() => {});
});

adblockBtn.addEventListener("click", () => {
  invoke("update_settings", { patch: { adblock_enabled: !adblockEnabled } })
    .then(applySettings)
    .catch(() => {});
});

bookmarkBtn.addEventListener("click", () => {
  if (!isHttpUrl(currentUrl)) {
    return;
  }
  invoke("bookmark_toggle", { url: currentUrl, title: activeTabTitle })
    .then(applyLibraryState)
    .catch(() => {});
});

downloadsBtn.addEventListener("click", () => {
  openInternalTab(INTERNAL_DOWNLOADS);
});

downloadsOpenBtn.addEventListener("click", () => {
  invoke("downloads_open_dir").catch(() => {});
});

libraryBtn.addEventListener("click", () => {
  openInternalTab(INTERNAL_HISTORY);
});

settingsBtn.addEventListener("click", () => {
  openInternalTab(INTERNAL_SETTINGS);
});

settingsTabTop.addEventListener("click", () => {
  invoke("update_settings", { patch: { tab_position: "top" } })
    .then(applySettings)
    .catch(() => {});
});

settingsTabLeft.addEventListener("click", () => {
  invoke("update_settings", { patch: { tab_position: "left" } })
    .then(applySettings)
    .catch(() => {});
});

searchEngineSelect.addEventListener("change", () => {
  invoke("update_settings", { patch: { search_engine: searchEngineSelect.value } })
    .then(applySettings)
    .catch(() => {});
});

homePageInput.addEventListener("change", () => {
  invoke("update_settings", { patch: { home_page: homePageInput.value.trim() } })
    .then(applySettings)
    .catch(() => {});
});

restoreSessionToggle.addEventListener("change", () => {
  invoke("update_settings", { patch: { restore_session: restoreSessionToggle.checked } })
    .then(applySettings)
    .catch(() => {});
});

adblockEnabledToggle.addEventListener("change", () => {
  invoke("update_settings", { patch: { adblock_enabled: adblockEnabledToggle.checked } })
    .then(applySettings)
    .catch(() => {});
});

settingsClearHistoryBtn.addEventListener("click", () => {
  if (!window.confirm("Clear browsing history?")) {
    return;
  }
  invoke("history_clear")
    .then((snap) => {
      applyLibraryState(snap);
      applyFilterStatus({ busy: false, message: "History cleared" });
    })
    .catch(() => {});
});

clearFilterCacheBtn.addEventListener("click", () => {
  if (!window.confirm("Clear downloaded filter lists cache? custom.txt will be kept.")) {
    return;
  }
  invoke("clear_filter_cache").catch((err) => {
    applyFilterStatus({ busy: false, message: String(err) });
  });
});

refreshFiltersBtn.addEventListener("click", () => {
  invoke("refresh_filters").catch((err) => {
    applyFilterStatus({ busy: false, message: String(err) });
  });
});

saveCustomBtn.addEventListener("click", () => {
  invoke("save_custom_filters", { content: customFiltersInput.value }).catch((err) => {
    applyFilterStatus({ busy: false, message: String(err) });
  });
});

libraryTabBookmarks.addEventListener("click", () => {
  invoke("navigate", { url: INTERNAL_BOOKMARKS }).catch(() => {});
});

libraryTabHistory.addEventListener("click", () => {
  invoke("navigate", { url: INTERNAL_HISTORY }).catch(() => {});
});

librarySearch.addEventListener("input", () => {
  renderLibrary();
});

findInput.addEventListener("input", () => {
  invoke("find_in_page", { query: findInput.value }).catch(() => {});
});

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

findPrevBtn.addEventListener("click", () => {
  invoke("find_previous").catch(() => {});
});

findNextBtn.addEventListener("click", () => {
  invoke("find_next").catch(() => {});
});

findCloseBtn.addEventListener("click", () => {
  closeFindBar();
});

document.addEventListener("click", (event) => {
  if (contextMenuTabId !== null && !tabContextMenu.contains(event.target)) {
    hideTabContextMenu();
  }
});

ctxPinBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) {
    invoke("tab_toggle_pin", { id }).catch(() => {});
  }
});

ctxDupBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) {
    invoke("tab_duplicate", { id }).catch(() => {});
  }
});

ctxCloseBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) {
    invoke("tab_close", { id }).catch(() => {});
  }
});

newtabSearchForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const value = newtabSearchInput.value.trim();
  if (!value) {
    return;
  }
  newtabSearchInput.value = "";
  openUrl(value, false);
});

historyClearBtn.addEventListener("click", () => {
  invoke("history_clear")
    .then(applyLibraryState)
    .catch(() => {});
});

input.addEventListener("input", () => {
  const query = input.value.trim();
  if (!query) {
    hideSuggestions();
    return;
  }
  const requestId = suggestRequestId + 1;
  suggestRequestId = requestId;
  invoke("get_suggestions", { query })
    .then((items) => {
      if (requestId !== suggestRequestId || document.activeElement !== input) {
        return;
      }
      suggestions = Array.isArray(items) ? items : [];
      selectedSuggestion = -1;
      renderSuggestions();
    })
    .catch(() => {
      if (requestId === suggestRequestId) {
        hideSuggestions();
      }
    });
});

input.addEventListener("keydown", (event) => {
  if (suggestions.length === 0) {
    return;
  }
  if (event.key === "ArrowDown") {
    event.preventDefault();
    const next = (selectedSuggestion + 1) % suggestions.length;
    updateSelectedSuggestion(next);
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    const next = selectedSuggestion <= 0 ? suggestions.length - 1 : selectedSuggestion - 1;
    updateSelectedSuggestion(next);
  } else if (event.key === "Escape") {
    event.preventDefault();
    event.stopPropagation();
    hideSuggestions();
  } else if (event.key === "Enter" && selectedSuggestion >= 0) {
    const item = suggestions[selectedSuggestion];
    if (item) {
      event.preventDefault();
      openUrl(item.url, event.ctrlKey || event.metaKey);
    }
  }
});

input.addEventListener("blur", () => {
  hideSuggestions();
  input.value = currentUrl;
});

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const value = input.value.trim();
  if (!value) {
    return;
  }
  openUrl(value, false);
});

backBtn.addEventListener("click", () => {
  invoke("go_back").catch(() => {});
});

forwardBtn.addEventListener("click", () => {
  invoke("go_forward").catch(() => {});
});

reloadBtn.addEventListener("click", () => {
  setLoading(true);
  invoke("reload").catch(() => setLoading(false));
});

invoke("set_ui_overlay", { height: 0 }).catch(() => {});
invoke("get_tabs_state")
  .then(renderTabs)
  .catch(() => {});
invoke("get_settings")
  .then(applySettings)
  .catch(() => {});
invoke("get_library_state")
  .then(applyLibraryState)
  .catch(() => {});
invoke("get_downloads")
  .then(applyDownloads)
  .catch(() => {});
