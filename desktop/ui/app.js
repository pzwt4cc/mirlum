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

const ICONS = {
  plus: ["M12 5v14", "M5 12h14"],
  close: ["M18 6 6 18", "m6 6 12 12"],
  chevronDown: ["m6 9 6 6 6-6"],
  folder: ["M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"],
  folderOpen: ["m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"],
  pencil: ["M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"],
  trash: ["M3 6h18", "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6", "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"],
  globe: ["M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Z", "M2 12h20", "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z"],
  compass: ["M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Z", "m16.24 7.76-2.12 6.36-6.36 2.12 2.12-6.36Z"],
  star: ["M12 3.5l2.6 5.27 5.82.85-4.21 4.1.99 5.79L12 16.77l-5.2 2.74.99-5.79-4.21-4.1 5.82-.85z"],
  clock: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z", "M12 7v5l3 2"],
  download: ["M12 4v12", "M7 11l5 5 5-5", "M5 20h14"],
  settings: ["M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z", "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51h.01a1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"],
  external: ["M14 4h6v6", "M10 14L20 4", "M20 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h5"],
  search: ["M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14Z", "m20 20-3.5-3.5"],
  tab: ["M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z", "M4 10h16"],
  arrowRight: ["M5 12h14", "m13 6 6 6-6 6"],
  check: ["m5 12 5 5L20 7"],
};

const chrome = document.getElementById("chrome");
const tabPositionBtn = document.getElementById("tab-position-btn");
const newFolderBtn = document.getElementById("new-folder-btn");
const sidebarNewFolderBtn = document.getElementById("sidebar-new-folder-btn");
const sidebarNewTabBtn = document.getElementById("sidebar-new-tab-btn");
const folderChips = document.getElementById("folder-chips");
const folderDropdown = document.getElementById("folder-dropdown");
const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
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
const newtabSuggestionsBox = document.getElementById("newtab-suggestions");
const newtabSuggestionsCard = document.getElementById("newtab-suggestions-card");
const addressWrap = input.parentElement;
const newtabSearchWrap = newtabSearchInput.parentElement;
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
const settingsTabTop = document.getElementById("settings-tab-top");
const settingsTabLeft = document.getElementById("settings-tab-left");
const settingsSuggestFull = document.getElementById("settings-suggest-full");
const settingsSuggestCompact = document.getElementById("settings-suggest-compact");
const newtabSuggestionsToggle = document.getElementById("newtab-suggestions-toggle");
const dataStatus = document.getElementById("data-status");
const settingsNavBtns = Array.from(document.querySelectorAll(".settings-nav-btn"));
const settingsPanes = Array.from(document.querySelectorAll("[data-settings-pane]"));
const searchEngineRoot = document.getElementById("search-engine-select");
const searchEngineTrigger = document.getElementById("search-engine-trigger");
const searchEngineValue = document.getElementById("search-engine-value");
const searchEngineMenu = document.getElementById("search-engine-menu");
const confirmHistoryActions = document.getElementById("confirm-history-actions");
const confirmHistoryCancel = document.getElementById("confirm-history-cancel");
const confirmHistoryYes = document.getElementById("confirm-history-yes");
const confirmFiltersActions = document.getElementById("confirm-filters-actions");
const confirmFiltersCancel = document.getElementById("confirm-filters-cancel");
const confirmFiltersYes = document.getElementById("confirm-filters-yes");

const SEARCH_ENGINES = [
  { value: "duckduckgo", label: "DuckDuckGo" },
  { value: "brave", label: "Brave" },
  { value: "google", label: "Google" },
  { value: "startpage", label: "Startpage" },
];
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
let folders = [];
let activeTabId = null;
let activeTabTitle = "";
let library = { history: [], bookmarks: [], shortcuts: [] };
let downloads = [];
let activeInternalPage = "";
let activeTabLoading = false;
let findOpen = false;
let contextMenuTabId = null;
let openFolderDropdownId = null;
let renamingFolderId = null;
let pendingRenameFolderId = null;
let dragTabId = null;
let escapeHandledAt = 0;
let activeLibraryTab = "history";
let lastOverlayHeight = 0;
let tabPosition = "top";
let adblockEnabled = true;
let addressSuggestionsMode = "full";
let newtabSuggestionsEnabled = true;
let activeSettingsCategory = "appearance";

const tabElements = new Map();
const folderElements = new Map();

const rootDropZone = document.createElement("div");
rootDropZone.className = "sidebar-root-drop";
rootDropZone.addEventListener("dragover", (event) => {
  if (dragTabId === null) return;
  event.preventDefault();
  rootDropZone.classList.add("drag-over");
});
rootDropZone.addEventListener("dragleave", () => {
  rootDropZone.classList.remove("drag-over");
});
rootDropZone.addEventListener("drop", (event) => {
  event.preventDefault();
  rootDropZone.classList.remove("drag-over");
  if (dragTabId !== null) {
    const id = dragTabId;
    dragTabId = null;
    invoke("tab_move_to_folder", { tabId: id, folderId: null }).catch(() => {});
  }
});

function createSvgIcon(paths) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("shape-rendering", "geometricPrecision");
  svg.setAttribute("aria-hidden", "true");
  for (const d of paths) {
    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", d);
    svg.append(path);
  }
  return svg;
}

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

function renderTabIcon(iconWrap, tab) {
  iconWrap.replaceChildren();
  if (tab.pinned) {
    const dot = document.createElement("span");
    dot.className = "tab-pin-dot";
    iconWrap.append(dot);
    return;
  }
  const url = tab.url || "";
  const internal = internalPageForUrl(url);
  if (internal === INTERNAL_SETTINGS) {
    iconWrap.append(createSvgIcon(ICONS.settings));
    return;
  }
  if (internal === INTERNAL_DOWNLOADS) {
    iconWrap.append(createSvgIcon(ICONS.download));
    return;
  }
  if (internal === INTERNAL_HISTORY) {
    iconWrap.append(createSvgIcon(ICONS.clock));
    return;
  }
  if (internal === INTERNAL_BOOKMARKS) {
    iconWrap.append(createSvgIcon(ICONS.star));
    return;
  }
  if (tab.favicon && isHttpUrl(tab.favicon)) {
    const img = document.createElement("img");
    img.className = "tab-favicon";
    img.alt = "";
    img.src = tab.favicon;
    img.addEventListener("error", () => {
      if (img.parentNode === iconWrap) {
        iconWrap.replaceChildren(makeFallbackBadge(url));
      }
    });
    iconWrap.append(img);
    return;
  }
  if (isHttpUrl(url)) {
    iconWrap.append(makeFallbackBadge(url));
    return;
  }
  iconWrap.append(createSvgIcon(ICONS.compass));
}

function applyTabPosition(position) {
  const next = position === "left" ? "left" : "top";
  const changed = next !== tabPosition;
  tabPosition = next;
  chrome.dataset.tabPosition = tabPosition;
  const isLeft = tabPosition === "left";
  tabPositionBtn.classList.toggle("active", isLeft);
  tabPositionBtn.setAttribute("aria-pressed", String(isLeft));
  tabPositionBtn.setAttribute("aria-label", isLeft ? "Switch to top tabs" : "Switch to sidebar tabs");
  tabPositionBtn.title = isLeft ? "Top tabs" : "Sidebar tabs";
  settingsTabTop.classList.toggle("active", !isLeft);
  settingsTabTop.setAttribute("aria-pressed", String(!isLeft));
  settingsTabLeft.classList.toggle("active", isLeft);
  settingsTabLeft.setAttribute("aria-pressed", String(isLeft));
  if (changed) {
    hideFolderDropdown();
    hideTabContextMenu();
    syncTabsDom();
    syncOverlayHeight();
  }
}

function applyAddressSuggestionsMode(mode) {
  const next = mode === "compact" ? "compact" : "full";
  addressSuggestionsMode = next;
  chrome.dataset.suggestionsMode = next;
  const isCompact = next === "compact";
  settingsSuggestFull.classList.toggle("active", !isCompact);
  settingsSuggestFull.setAttribute("aria-pressed", String(!isCompact));
  settingsSuggestCompact.classList.toggle("active", isCompact);
  settingsSuggestCompact.setAttribute("aria-pressed", String(isCompact));
  syncOverlayHeight();
}

function setSettingsCategory(category) {
  activeSettingsCategory = category;
  searchEngineControl.close();
  resetInlineConfirm();
  for (const btn of settingsNavBtns) {
    const active = btn.dataset.settingsTab === category;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-selected", String(active));
  }
  for (const pane of settingsPanes) {
    pane.hidden = pane.dataset.settingsPane !== category;
  }
}

function applySettings(settings) {
  if (!settings) return;
  if (settings.tab_position) {
    applyTabPosition(settings.tab_position);
  }
  if (settings.address_suggestions_mode) {
    applyAddressSuggestionsMode(settings.address_suggestions_mode);
  }
  if (typeof settings.newtab_suggestions_enabled === "boolean") {
    newtabSuggestionsEnabled = settings.newtab_suggestions_enabled;
    newtabSuggestionsToggle.checked = newtabSuggestionsEnabled;
    if (!newtabSuggestionsEnabled) {
      newtabSuggest.hide();
    }
  }
  if (settings.search_engine) {
    searchEngineControl.setValue(settings.search_engine);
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
  if (!status) return;
  const busy = Boolean(status.busy);
  refreshFiltersBtn.disabled = busy;
  saveCustomBtn.disabled = busy;
  filtersStatus.textContent = status.message || "";
  if (activeSettingsCategory === "data") {
    dataStatus.textContent = status.message || "";
  }
  if (!busy && activeInternalPage === INTERNAL_SETTINGS) {
    loadFilterListsInfo();
  }
}

function hideTabContextMenu() {
  if (contextMenuTabId === null) return;
  contextMenuTabId = null;
  tabContextMenu.hidden = true;
  syncOverlayHeight();
}

function hideFolderDropdown() {
  if (openFolderDropdownId === null) return;
  openFolderDropdownId = null;
  folderDropdown.hidden = true;
  for (const chip of folderChips.children) {
    chip.classList.remove("open");
  }
  syncOverlayHeight();
}

function openTabContextMenu(tab, x, y) {
  hideFolderDropdown();
  contextMenuTabId = tab.id;
  ctxPinBtn.textContent = tab.pinned ? "Unpin tab" : "Pin tab";
  ctxCloseBtn.disabled = Boolean(tab.pinned);

  ctxFolders.replaceChildren();
  const canFolder = !tab.pinned && (folders.length > 0 || tab.folder_id !== null);
  ctxFolders.hidden = !canFolder;
  if (canFolder) {
    const label = document.createElement("div");
    label.className = "ctx-label";
    label.textContent = "Folder";
    ctxFolders.append(label);
    for (const folder of folders) {
      if (folder.id === tab.folder_id) continue;
      const btn = document.createElement("button");
      btn.className = "ctx-item";
      btn.type = "button";
      btn.setAttribute("role", "menuitem");
      btn.append(createSvgIcon(ICONS.folder));
      const text = document.createElement("span");
      text.className = "ctx-item-label";
      text.textContent = folder.name;
      btn.append(text);
      btn.addEventListener("click", () => {
        const targetId = tab.id;
        hideTabContextMenu();
        invoke("tab_move_to_folder", { tabId: targetId, folderId: folder.id }).catch(() => {});
      });
      ctxFolders.append(btn);
    }
    if (tab.folder_id !== null) {
      const removeBtn = document.createElement("button");
      removeBtn.className = "ctx-item";
      removeBtn.type = "button";
      removeBtn.setAttribute("role", "menuitem");
      removeBtn.append(createSvgIcon(ICONS.arrowRight));
      const text = document.createElement("span");
      text.className = "ctx-item-label";
      text.textContent = "Remove from folder";
      removeBtn.append(text);
      removeBtn.addEventListener("click", () => {
        const targetId = tab.id;
        hideTabContextMenu();
        invoke("tab_move_to_folder", { tabId: targetId, folderId: null }).catch(() => {});
      });
      ctxFolders.append(removeBtn);
    }
  }

  tabContextMenu.hidden = false;
  const menuW = Math.max(180, tabContextMenu.offsetWidth || 180);
  const menuH = Math.max(120, tabContextMenu.offsetHeight || 160);
  const maxLeft = Math.max(8, window.innerWidth - menuW - 8);
  const maxTop = Math.max(8, window.innerHeight - menuH - 8);
  tabContextMenu.style.left = `${Math.min(x, maxLeft)}px`;
  tabContextMenu.style.top = `${Math.min(y, maxTop)}px`;
  syncOverlayHeight();
}

function openFolderDropdown(folder, anchorEl) {
  if (openFolderDropdownId === folder.id) {
    hideFolderDropdown();
    return;
  }
  hideTabContextMenu();
  openFolderDropdownId = folder.id;
  folderDropdown.replaceChildren();

  const header = document.createElement("div");
  header.className = "ctx-label";
  header.textContent = folder.name;
  folderDropdown.append(header);

  const folderTabs = tabs.filter((t) => t.folder_id === folder.id);
  for (const tab of folderTabs) {
    const item = document.createElement("button");
    item.className = "ctx-item";
    item.type = "button";
    item.setAttribute("role", "menuitem");
    item.append(createSvgIcon(ICONS.tab));
    const text = document.createElement("span");
    text.className = "ctx-item-label";
    text.textContent = tabLabel(tab);
    item.append(text);
    item.addEventListener("click", () => {
      hideFolderDropdown();
      invoke("tab_switch", { id: tab.id }).catch(() => {});
    });
    folderDropdown.append(item);
  }

  const divider = document.createElement("div");
  divider.className = "ctx-divider";
  folderDropdown.append(divider);

  const addTabBtn = document.createElement("button");
  addTabBtn.className = "ctx-item";
  addTabBtn.type = "button";
  addTabBtn.setAttribute("role", "menuitem");
  addTabBtn.append(createSvgIcon(ICONS.plus));
  const addLabel = document.createElement("span");
  addLabel.className = "ctx-item-label";
  addLabel.textContent = "New tab in folder";
  addTabBtn.append(addLabel);
  addTabBtn.addEventListener("click", () => {
    hideFolderDropdown();
    invoke("tab_create", { url: null, folderId: folder.id })
      .then(() => focusAddress())
      .catch(() => {});
  });
  folderDropdown.append(addTabBtn);

  const delBtn = document.createElement("button");
  delBtn.className = "ctx-item";
  delBtn.type = "button";
  delBtn.setAttribute("role", "menuitem");
  delBtn.append(createSvgIcon(ICONS.trash));
  const delLabel = document.createElement("span");
  delLabel.className = "ctx-item-label";
  delLabel.textContent = "Delete folder";
  delBtn.append(delLabel);
  delBtn.addEventListener("click", () => {
    hideFolderDropdown();
    invoke("folder_delete", { id: folder.id }).catch(() => {});
  });
  folderDropdown.append(delBtn);

  const rect = anchorEl.getBoundingClientRect();
  folderDropdown.style.left = `${Math.max(8, Math.min(rect.left, window.innerWidth - 220))}px`;
  folderDropdown.style.top = `${rect.bottom + 4}px`;
  folderDropdown.hidden = false;
  for (const chip of folderChips.children) {
    chip.classList.toggle("open", Number(chip.dataset.folderId) === folder.id);
  }
  syncOverlayHeight();
}

function syncOverlayHeight() {
  let height = 0;
  suggestionsBox.style.height = "";
  const count = addressSuggest ? addressSuggest.count() : 0;
  if (count > 0 && !suggestionsBox.hidden) {
    height = Math.min(SUGGESTION_MAX_HEIGHT, count * SUGGESTION_ROW_HEIGHT + 30);
    if (addressSuggestionsMode === "compact") {
      suggestionsBox.style.height = `${height}px`;
    }
  } else if ((contextMenuTabId !== null || openFolderDropdownId !== null) && tabPosition === "top") {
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

function syncInternalPage(url) {
  const activeTab = tabs.find((tab) => tab.id === activeTabId);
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
    loadFilterListsInfo();
    invoke("get_custom_filters")
      .then((text) => {
        customFiltersInput.value = typeof text === "string" ? text : "";
      })
      .catch(() => {});
  }
  if (!isSettings) {
    searchEngineControl.close();
    resetInlineConfirm();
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
  const internal = internalPageForUrl(currentUrl) !== "" || isBlankUrl(currentUrl);
  backBtn.disabled = internal || !payload.can_go_back;
  forwardBtn.disabled = internal || !payload.can_go_forward;
  reloadBtn.disabled = internal || currentUrl.length === 0;
  syncBookmarkButton();
  syncInternalPage(currentUrl);
}

function tabLabel(tab) {
  const title = (tab.title || "").trim();
  if (title) return title;
  if (tab.url) return hostFromUrl(tab.url);
  return "New Tab";
}

function ensureChildOrder(container, desiredNodes) {
  for (let i = 0; i < desiredNodes.length; i += 1) {
    const node = desiredNodes[i];
    if (container.children[i] !== node) {
      container.insertBefore(node, container.children[i] || null);
    }
  }
  while (container.children.length > desiredNodes.length) {
    container.lastElementChild.remove();
  }
}

function getOrCreateTabElement(tab) {
  let entry = tabElements.get(tab.id);
  if (entry) return entry;

  const el = document.createElement("div");
  el.className = "tab";
  el.setAttribute("role", "tab");
  el.draggable = true;

  const iconWrap = document.createElement("span");
  iconWrap.className = "tab-icon";

  const titleEl = document.createElement("span");
  titleEl.className = "tab-title";

  const closeBtn = document.createElement("button");
  closeBtn.className = "tab-close";
  closeBtn.type = "button";
  closeBtn.setAttribute("aria-label", "Close tab");
  closeBtn.append(createSvgIcon(ICONS.close));
  closeBtn.addEventListener("click", (event) => {
    event.stopPropagation();
    invoke("tab_close", { id: tab.id }).catch(() => {});
  });

  el.append(iconWrap, titleEl, closeBtn);

  el.addEventListener("click", () => {
    if (tab.id !== activeTabId) {
      invoke("tab_switch", { id: tab.id }).catch(() => {});
    }
  });
  el.addEventListener("auxclick", (event) => {
    if (event.button === 1) {
      const latest = tabs.find((t) => t.id === tab.id);
      if (latest && !latest.pinned) {
        event.preventDefault();
        invoke("tab_close", { id: tab.id }).catch(() => {});
      }
    }
  });
  el.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    const latest = tabs.find((t) => t.id === tab.id);
    if (latest) {
      openTabContextMenu(latest, event.clientX, event.clientY);
    }
  });
  el.addEventListener("dragstart", (event) => {
    const latest = tabs.find((t) => t.id === tab.id);
    if (!latest || latest.pinned) {
      event.preventDefault();
      return;
    }
    dragTabId = tab.id;
    el.classList.add("dragging");
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(tab.id));
    }
  });
  el.addEventListener("dragend", () => {
    dragTabId = null;
    el.classList.remove("dragging");
    rootDropZone.classList.remove("drag-over");
    for (const fe of folderElements.values()) {
      fe.header.classList.remove("drag-over");
    }
  });

  entry = { el, iconWrap, iconKey: "", titleEl, closeBtn };
  tabElements.set(tab.id, entry);
  return entry;
}

function updateTabElement(entry, tab) {
  const isActive = tab.id === activeTabId;
  entry.el.classList.toggle("active", isActive);
  entry.el.classList.toggle("pinned", Boolean(tab.pinned));
  entry.el.setAttribute("aria-selected", String(isActive));
  entry.el.draggable = !tab.pinned && tabPosition === "left";

  const label = tabLabel(tab);
  if (entry.titleEl.textContent !== label) {
    entry.titleEl.textContent = label;
  }
  const tip = tab.title || tab.url || "New Tab";
  if (entry.el.title !== tip) {
    entry.el.title = tip;
  }
  entry.closeBtn.hidden = Boolean(tab.pinned);

  const iconKey = `${tab.pinned ? 1 : 0}|${tab.favicon || ""}|${tab.url || ""}`;
  if (entry.iconKey !== iconKey) {
    entry.iconKey = iconKey;
    renderTabIcon(entry.iconWrap, tab);
  }
}

function startFolderRename(folderId) {
  const fe = folderElements.get(folderId);
  const folder = folders.find((f) => f.id === folderId);
  if (!fe || !folder) return;
  renamingFolderId = folderId;
  fe.nameEl.hidden = true;
  fe.renameInput.hidden = false;
  fe.renameInput.value = folder.name;
  fe.renameInput.focus();
  fe.renameInput.select();
}

function finishFolderRename(folderId, commit) {
  if (renamingFolderId !== folderId) return;
  renamingFolderId = null;
  const fe = folderElements.get(folderId);
  if (!fe) return;
  const nextName = fe.renameInput.value.trim();
  fe.renameInput.hidden = true;
  fe.nameEl.hidden = false;
  if (commit && nextName) {
    invoke("folder_rename", { id: folderId, name: nextName }).catch(() => {});
  }
}

function getOrCreateFolderElement(folder) {
  let fe = folderElements.get(folder.id);
  if (fe) return fe;

  const el = document.createElement("div");
  el.className = "folder-group";

  const header = document.createElement("div");
  header.className = "folder-header";

  const chevron = document.createElement("span");
  chevron.className = "folder-chevron";
  chevron.append(createSvgIcon(ICONS.chevronDown));

  const icon = document.createElement("span");
  icon.className = "folder-icon";
  icon.append(createSvgIcon(ICONS.folder));

  const nameEl = document.createElement("span");
  nameEl.className = "folder-name";

  const renameInput = document.createElement("input");
  renameInput.className = "folder-rename-input";
  renameInput.type = "text";
  renameInput.maxLength = 60;
  renameInput.hidden = true;
  renameInput.addEventListener("click", (event) => event.stopPropagation());
  renameInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      finishFolderRename(folder.id, true);
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      finishFolderRename(folder.id, false);
    }
  });
  renameInput.addEventListener("blur", () => {
    finishFolderRename(folder.id, true);
  });

  const countEl = document.createElement("span");
  countEl.className = "folder-count";

  const actions = document.createElement("div");
  actions.className = "folder-actions";

  const addBtn = document.createElement("button");
  addBtn.className = "icon-btn folder-action-btn";
  addBtn.type = "button";
  addBtn.title = "New tab in folder";
  addBtn.setAttribute("aria-label", "New tab in folder");
  addBtn.append(createSvgIcon(ICONS.plus));
  addBtn.addEventListener("click", (event) => {
    event.stopPropagation();
    invoke("tab_create", { url: null, folderId: folder.id })
      .then(() => focusAddress())
      .catch(() => {});
  });

  const renameBtn = document.createElement("button");
  renameBtn.className = "icon-btn folder-action-btn";
  renameBtn.type = "button";
  renameBtn.title = "Rename folder";
  renameBtn.setAttribute("aria-label", "Rename folder");
  renameBtn.append(createSvgIcon(ICONS.pencil));
  renameBtn.addEventListener("click", (event) => {
    event.stopPropagation();
    startFolderRename(folder.id);
  });

  const deleteBtn = document.createElement("button");
  deleteBtn.className = "icon-btn folder-action-btn";
  deleteBtn.type = "button";
  deleteBtn.title = "Delete folder";
  deleteBtn.setAttribute("aria-label", "Delete folder");
  deleteBtn.append(createSvgIcon(ICONS.trash));
  deleteBtn.addEventListener("click", (event) => {
    event.stopPropagation();
    invoke("folder_delete", { id: folder.id }).catch(() => {});
  });

  actions.append(addBtn, renameBtn, deleteBtn);
  header.append(chevron, icon, nameEl, renameInput, countEl, actions);

  header.addEventListener("click", () => {
    if (renamingFolderId === folder.id) return;
    invoke("folder_toggle", { id: folder.id }).catch(() => {});
  });
  nameEl.addEventListener("dblclick", (event) => {
    event.stopPropagation();
    startFolderRename(folder.id);
  });
  header.addEventListener("dragover", (event) => {
    if (dragTabId === null) return;
    event.preventDefault();
    header.classList.add("drag-over");
  });
  header.addEventListener("dragleave", () => {
    header.classList.remove("drag-over");
  });
  header.addEventListener("drop", (event) => {
    event.preventDefault();
    header.classList.remove("drag-over");
    if (dragTabId !== null) {
      const id = dragTabId;
      dragTabId = null;
      invoke("tab_move_to_folder", { tabId: id, folderId: folder.id }).catch(() => {});
    }
  });

  const children = document.createElement("div");
  children.className = "folder-children";
  const childrenInner = document.createElement("div");
  childrenInner.className = "folder-children-inner";
  const tabsWrap = document.createElement("div");
  tabsWrap.className = "folder-tabs";
  childrenInner.append(tabsWrap);
  children.append(childrenInner);
  el.append(header, children);

  fe = { el, header, nameEl, renameInput, countEl, tabsWrap, icon, isCollapsed: null };
  folderElements.set(folder.id, fe);
  return fe;
}

function renderFolderChips() {
  if (tabPosition !== "top" || folders.length === 0) {
    folderChips.hidden = true;
    folderChips.replaceChildren();
    return;
  }
  folderChips.hidden = false;
  folderChips.replaceChildren();
  for (const folder of folders) {
    const folderTabs = tabs.filter((t) => t.folder_id === folder.id);
    const hasActive = folderTabs.some((t) => t.id === activeTabId);
    const chip = document.createElement("button");
    chip.type = "button";
    chip.dataset.folderId = String(folder.id);
    chip.className = "folder-chip";
    if (hasActive) chip.classList.add("has-active");
    if (openFolderDropdownId === folder.id) chip.classList.add("open");
    chip.append(createSvgIcon(ICONS.folder));
    const name = document.createElement("span");
    name.className = "folder-chip-name";
    name.textContent = folder.name;
    chip.append(name);
    if (folderTabs.length > 0) {
      const count = document.createElement("span");
      count.className = "folder-chip-count";
      count.textContent = String(folderTabs.length);
      chip.append(count);
    }
    chip.addEventListener("click", (event) => {
      event.stopPropagation();
      openFolderDropdown(folder, chip);
    });
    folderChips.append(chip);
  }
}

function syncTabsDom() {
  const validTabIds = new Set(tabs.map((t) => t.id));
  for (const [id, entry] of tabElements.entries()) {
    if (!validTabIds.has(id)) {
      entry.el.remove();
      tabElements.delete(id);
    }
  }
  const validFolderIds = new Set(folders.map((f) => f.id));
  for (const [id, fe] of folderElements.entries()) {
    if (!validFolderIds.has(id)) {
      fe.el.remove();
      folderElements.delete(id);
    }
  }

  if (tabPosition === "left") {
    const desiredTop = [];
    for (const folder of folders) {
      const fe = getOrCreateFolderElement(folder);
      const collapsed = Boolean(folder.collapsed);
      fe.el.classList.toggle("collapsed", collapsed);
      if (fe.isCollapsed !== collapsed) {
        fe.isCollapsed = collapsed;
        fe.icon.replaceChildren(createSvgIcon(collapsed ? ICONS.folder : ICONS.folderOpen));
      }
      if (renamingFolderId !== folder.id && fe.nameEl.textContent !== folder.name) {
        fe.nameEl.textContent = folder.name;
      }
      const memberTabs = tabs.filter((t) => t.folder_id === folder.id);
      const countStr = String(memberTabs.length);
      if (fe.countEl.textContent !== countStr) {
        fe.countEl.textContent = countStr;
      }
      const childNodes = memberTabs.map((tab) => {
        const te = getOrCreateTabElement(tab);
        updateTabElement(te, tab);
        return te.el;
      });
      ensureChildOrder(fe.tabsWrap, childNodes);
      desiredTop.push(fe.el);
    }

    const rootTabs = tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id));
    for (const tab of rootTabs) {
      const te = getOrCreateTabElement(tab);
      updateTabElement(te, tab);
      desiredTop.push(te.el);
    }
    if (folders.length > 0) {
      desiredTop.push(rootDropZone);
    }
    ensureChildOrder(tabList, desiredTop);
    folderChips.hidden = true;
  } else {
    renderFolderChips();
    const visibleTabs = tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id));
    const desiredNodes = visibleTabs.map((tab) => {
      const te = getOrCreateTabElement(tab);
      updateTabElement(te, tab);
      return te.el;
    });
    ensureChildOrder(tabList, desiredNodes);
  }

  if (pendingRenameFolderId !== null && folderElements.has(pendingRenameFolderId)) {
    const id = pendingRenameFolderId;
    pendingRenameFolderId = null;
    if (tabPosition === "left") {
      startFolderRename(id);
    }
  }
}

function renderTabs(snapshot) {
  if (!snapshot || !Array.isArray(snapshot.tabs)) return;
  tabs = snapshot.tabs;
  folders = Array.isArray(snapshot.folders) ? snapshot.folders : [];
  const activeId = snapshot.active_tab_id;
  if (activeTabId !== null && activeId !== activeTabId && findOpen) {
    closeFindBar();
  }
  activeTabId = activeId;
  syncTabsDom();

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

function buildSuggestionRow(item, isSelected, onPick) {
  const row = document.createElement("div");
  row.className = isSelected ? "suggestion-row selected" : "suggestion-row";
  row.setAttribute("role", "option");
  row.setAttribute("aria-selected", String(isSelected));
  row.title = item.url || item.title;

  const icon = document.createElement("span");
  icon.className = "suggestion-icon";
  if (item.kind === "tab") {
    icon.append(createSvgIcon(ICONS.tab));
  } else if (item.is_bookmark) {
    icon.append(createSvgIcon(ICONS.star));
  } else if (item.kind === "search") {
    icon.append(createSvgIcon(ICONS.search));
  } else {
    icon.append(createSvgIcon(ICONS.globe));
  }

  const text = document.createElement("div");
  text.className = "suggestion-inline-text";

  const title = document.createElement("span");
  title.className = "suggestion-title";
  title.textContent = entryTitle(item);
  text.append(title);

  if (item.url) {
    const urlSpan = document.createElement("span");
    urlSpan.className = "suggestion-url";
    urlSpan.textContent = item.url;
    text.append(urlSpan);
  }

  row.append(icon, text);

  if (item.kind === "tab") {
    const kind = document.createElement("span");
    kind.className = "suggestion-kind";
    kind.textContent = "Switch";
    row.append(kind);
  } else if (item.is_bookmark) {
    const kind = document.createElement("span");
    kind.className = "suggestion-kind";
    kind.textContent = "Bookmark";
    row.append(kind);
  }

  row.addEventListener("mousedown", (event) => {
    event.preventDefault();
    onPick(item, event.ctrlKey || event.metaKey);
  });
  return row;
}

function matchTabSuggestions(needle) {
  const matches = [];
  for (const tab of tabs) {
    if (!tab.url && !tab.title) continue;
    const hay = `${tab.title || ""} ${tab.url || ""}`.toLowerCase();
    if (!needle || hay.includes(needle)) {
      matches.push({
        kind: "tab",
        tabId: tab.id,
        title: tabLabel(tab),
        url: tab.url || "",
        is_bookmark: false,
      });
    }
    if (matches.length >= 3) break;
  }
  return matches;
}

function createSuggestionsController({ inputEl, wrapEl, boxEl, cardEl, isEnabled, isOverlay, requireQuery = false, onOpen, onBlur }) {
  let items = [];
  let selected = -1;
  let requestId = 0;

  function syncOverlay() {
    if (isOverlay) syncOverlayHeight();
  }

  function hide() {
    requestId += 1;
    items = [];
    selected = -1;
    boxEl.hidden = true;
    cardEl.replaceChildren();
    inputEl.setAttribute("aria-expanded", "false");
    syncOverlay();
  }

  function openItem(item, inNewTab) {
    hide();
    inputEl.blur();
    if (onOpen) onOpen();
    if (item.kind === "tab") {
      invoke("tab_switch", { id: item.tabId }).catch(() => {});
      return;
    }
    openUrl(item.url, inNewTab);
  }

  function render() {
    cardEl.replaceChildren();
    if (!isEnabled() || items.length === 0) {
      boxEl.hidden = true;
      inputEl.setAttribute("aria-expanded", "false");
      syncOverlay();
      return;
    }
    items.forEach((item, index) => {
      cardEl.append(buildSuggestionRow(item, index === selected, openItem));
    });
    boxEl.hidden = false;
    inputEl.setAttribute("aria-expanded", "true");
    syncOverlay();
  }

  function setSelected(nextIndex) {
    selected = nextIndex;
    const rows = cardEl.children;
    for (let i = 0; i < rows.length; i += 1) {
      const active = i === selected;
      rows[i].classList.toggle("selected", active);
      rows[i].setAttribute("aria-selected", String(active));
    }
  }

  function refresh(rawQuery) {
    if (!isEnabled()) {
      hide();
      return;
    }
    const query = (rawQuery || "").trim();
    if (!query && requireQuery) {
      hide();
      return;
    }
    const tabMatches = matchTabSuggestions(query.toLowerCase());
    if (!query) {
      const seen = new Set(tabMatches.map((m) => m.url).filter(Boolean));
      const extras = [];
      for (const h of library.history) {
        if (tabMatches.length + extras.length >= 6) break;
        if (!seen.has(h.url)) {
          seen.add(h.url);
          extras.push({ kind: "history", title: h.title, url: h.url, is_bookmark: false });
        }
      }
      items = [...tabMatches, ...extras];
      selected = -1;
      render();
      return;
    }
    const currentRequest = requestId + 1;
    requestId = currentRequest;
    invoke("get_suggestions", { query })
      .then((remoteItems) => {
        if (currentRequest !== requestId || document.activeElement !== inputEl || !isEnabled()) return;
        const remote = Array.isArray(remoteItems) ? remoteItems : [];
        const seen = new Set(tabMatches.map((m) => m.url).filter(Boolean));
        const merged = [...tabMatches];
        for (const item of remote) {
          if (merged.length >= 6) break;
          if (!seen.has(item.url)) {
            seen.add(item.url);
            merged.push({ ...item, kind: "history" });
          }
        }
        items = merged;
        selected = -1;
        render();
      })
      .catch(() => {
        if (currentRequest === requestId && isEnabled()) {
          items = tabMatches;
          selected = -1;
          render();
        }
      });
  }

  inputEl.addEventListener("focus", () => refresh(inputEl.value));
  inputEl.addEventListener("input", () => refresh(inputEl.value));
  inputEl.addEventListener("keydown", (event) => {
    if (items.length === 0 || boxEl.hidden) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((selected + 1) % items.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected(selected <= 0 ? items.length - 1 : selected - 1);
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      hide();
    } else if (event.key === "Enter" && selected >= 0) {
      const item = items[selected];
      if (item) {
        event.preventDefault();
        openItem(item, event.ctrlKey || event.metaKey);
      }
    }
  });
  inputEl.addEventListener("blur", () => {
    hide();
    if (onBlur) onBlur();
  });

  return {
    hide,
    refresh,
    count: () => items.length,
    isOpen: () => items.length > 0 || !boxEl.hidden,
    contains: (target) => wrapEl.contains(target),
  };
}

const addressSuggest = createSuggestionsController({
  inputEl: input,
  wrapEl: addressWrap,
  boxEl: suggestionsBox,
  cardEl: suggestionsCard,
  isEnabled: () => true,
  isOverlay: true,
  onBlur: () => {
    input.value = currentUrl;
  },
});

const newtabSuggest = createSuggestionsController({
  inputEl: newtabSearchInput,
  wrapEl: newtabSearchWrap,
  boxEl: newtabSuggestionsBox,
  cardEl: newtabSuggestionsCard,
  isEnabled: () => newtabSuggestionsEnabled && !newtabPage.hidden,
  isOverlay: false,
  requireQuery: true,
  onOpen: () => {
    newtabSearchInput.value = "";
  },
});

function hideSuggestions() {
  addressSuggest.hide();
  newtabSuggest.hide();
}

function refreshSuggestions(rawQuery) {
  addressSuggest.refresh(rawQuery);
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
  refreshSuggestions(input.value);
}

function createNewFolder() {
  invoke("folder_create", { name: "New Folder" })
    .then((folder) => {
      if (folder && typeof folder.id === "number") {
        pendingRenameFolderId = folder.id;
      }
    })
    .catch(() => {});
}

function createNewTab() {
  invoke("tab_create", { url: null })
    .then(() => {
      input.focus();
    })
    .catch(() => {});
}

listen("tabs-state", ({ payload }) => renderTabs(payload));
listen("nav-state", ({ payload }) => applyNavState(payload));
listen("library-state", ({ payload }) => applyLibraryState(payload));
listen("tab-position", ({ payload }) => applyTabPosition(payload));
listen("settings-state", ({ payload }) => applySettings(payload));
listen("filters-status", ({ payload }) => applyFilterStatus(payload));
listen("downloads-state", ({ payload }) => applyDownloads(payload));

function handleEscape() {
  const now = Date.now();
  if (now - escapeHandledAt < 50) return false;
  escapeHandledAt = now;
  if (searchEngineControl.isOpen()) {
    searchEngineControl.close();
    return true;
  }
  if (!confirmHistoryActions.hidden || !confirmFiltersActions.hidden) {
    resetInlineConfirm();
    return true;
  }
  if (!shortcutForm.hidden) {
    hideShortcutForm();
    return true;
  }
  if (openFolderDropdownId !== null) {
    hideFolderDropdown();
    return true;
  }
  if (contextMenuTabId !== null) {
    hideTabContextMenu();
    return true;
  }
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

newTabBtn.addEventListener("click", createNewTab);
sidebarNewTabBtn.addEventListener("click", createNewTab);
newFolderBtn.addEventListener("click", createNewFolder);
sidebarNewFolderBtn.addEventListener("click", createNewFolder);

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
  if (!isHttpUrl(currentUrl)) return;
  invoke("bookmark_toggle", { url: currentUrl, title: activeTabTitle })
    .then(applyLibraryState)
    .catch(() => {});
});

downloadsBtn.addEventListener("click", () => openInternalTab(INTERNAL_DOWNLOADS));
downloadsOpenBtn.addEventListener("click", () => invoke("downloads_open_dir").catch(() => {}));
libraryBtn.addEventListener("click", () => openInternalTab(INTERNAL_HISTORY));
settingsBtn.addEventListener("click", () => openInternalTab(INTERNAL_SETTINGS));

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

settingsSuggestFull.addEventListener("click", () => {
  invoke("update_settings", { patch: { address_suggestions_mode: "full" } })
    .then(applySettings)
    .catch(() => {});
});

settingsSuggestCompact.addEventListener("click", () => {
  invoke("update_settings", { patch: { address_suggestions_mode: "compact" } })
    .then(applySettings)
    .catch(() => {});
});

newtabSuggestionsToggle.addEventListener("change", () => {
  invoke("update_settings", { patch: { newtab_suggestions_enabled: newtabSuggestionsToggle.checked } })
    .then(applySettings)
    .catch(() => {});
});

for (const btn of settingsNavBtns) {
  btn.addEventListener("click", () => {
    setSettingsCategory(btn.dataset.settingsTab);
  });
}

function createCustomSelect({ root, trigger, valueEl, menu, options, onChange }) {
  let value = options[0] ? options[0].value : "";
  let open = false;
  let highlighted = -1;
  const optionButtons = [];

  function renderOptions() {
    menu.replaceChildren();
    optionButtons.length = 0;
    options.forEach((opt, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "custom-select-option";
      btn.setAttribute("role", "option");
      const isSelected = opt.value === value;
      btn.classList.toggle("selected", isSelected);
      btn.setAttribute("aria-selected", String(isSelected));
      const label = document.createElement("span");
      label.textContent = opt.label;
      const check = document.createElement("span");
      check.className = "custom-select-check";
      check.append(createSvgIcon(ICONS.check));
      btn.append(label, check);
      btn.addEventListener("mouseenter", () => setHighlighted(idx));
      btn.addEventListener("click", (event) => {
        event.stopPropagation();
        choose(opt.value);
      });
      optionButtons.push(btn);
      menu.append(btn);
    });
  }

  function setHighlighted(idx) {
    highlighted = idx;
    optionButtons.forEach((btn, i) => {
      btn.classList.toggle("highlighted", i === highlighted);
    });
  }

  function setValue(next) {
    const match = options.find((opt) => opt.value === next);
    if (!match) return;
    value = match.value;
    root.dataset.value = value;
    valueEl.textContent = match.label;
    optionButtons.forEach((btn, i) => {
      const selected = options[i].value === value;
      btn.classList.toggle("selected", selected);
      btn.setAttribute("aria-selected", String(selected));
    });
  }

  function openMenu() {
    if (open) return;
    open = true;
    root.classList.add("open");
    menu.hidden = false;
    trigger.setAttribute("aria-expanded", "true");
    const activeIdx = Math.max(0, options.findIndex((opt) => opt.value === value));
    setHighlighted(activeIdx);
  }

  function closeMenu() {
    if (!open) return;
    open = false;
    root.classList.remove("open");
    menu.hidden = true;
    trigger.setAttribute("aria-expanded", "false");
    setHighlighted(-1);
  }

  function choose(next) {
    const changed = next !== value;
    setValue(next);
    closeMenu();
    trigger.focus();
    if (changed && onChange) {
      onChange(next);
    }
  }

  trigger.addEventListener("click", (event) => {
    event.stopPropagation();
    if (open) closeMenu();
    else openMenu();
  });

  trigger.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (!open) openMenu();
      else setHighlighted((highlighted + 1) % options.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (!open) openMenu();
      else setHighlighted(highlighted <= 0 ? options.length - 1 : highlighted - 1);
    } else if (event.key === "Enter" || event.key === " ") {
      if (open && highlighted >= 0) {
        event.preventDefault();
        choose(options[highlighted].value);
      } else if (!open) {
        event.preventDefault();
        openMenu();
      }
    } else if (event.key === "Escape" && open) {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
    }
  });

  renderOptions();
  setValue(value);

  return {
    setValue,
    close: closeMenu,
    isOpen: () => open,
    contains: (target) => root.contains(target),
  };
}

const searchEngineControl = createCustomSelect({
  root: searchEngineRoot,
  trigger: searchEngineTrigger,
  valueEl: searchEngineValue,
  menu: searchEngineMenu,
  options: SEARCH_ENGINES,
  onChange: (next) => {
    invoke("update_settings", { patch: { search_engine: next } })
      .then(applySettings)
      .catch(() => {});
  },
});

function resetInlineConfirm() {
  confirmHistoryActions.hidden = true;
  settingsClearHistoryBtn.hidden = false;
  confirmFiltersActions.hidden = true;
  clearFilterCacheBtn.hidden = false;
}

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
  resetInlineConfirm();
  settingsClearHistoryBtn.hidden = true;
  confirmHistoryActions.hidden = false;
});

confirmHistoryCancel.addEventListener("click", resetInlineConfirm);
confirmHistoryYes.addEventListener("click", () => {
  resetInlineConfirm();
  invoke("history_clear")
    .then((snap) => {
      applyLibraryState(snap);
      dataStatus.textContent = "History cleared";
    })
    .catch(() => {});
});

clearFilterCacheBtn.addEventListener("click", () => {
  resetInlineConfirm();
  clearFilterCacheBtn.hidden = true;
  confirmFiltersActions.hidden = false;
});

confirmFiltersCancel.addEventListener("click", resetInlineConfirm);
confirmFiltersYes.addEventListener("click", () => {
  resetInlineConfirm();
  invoke("clear_filter_cache").catch((err) => {
    const msg = String(err);
    dataStatus.textContent = msg;
    applyFilterStatus({ busy: false, message: msg });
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

libraryTabBookmarks.addEventListener("click", () => invoke("navigate", { url: INTERNAL_BOOKMARKS }).catch(() => {}));
libraryTabHistory.addEventListener("click", () => invoke("navigate", { url: INTERNAL_HISTORY }).catch(() => {}));
librarySearch.addEventListener("input", () => renderLibrary());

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

document.addEventListener("click", (event) => {
  if (contextMenuTabId !== null && !tabContextMenu.contains(event.target)) {
    hideTabContextMenu();
  }
  if (openFolderDropdownId !== null && !folderDropdown.contains(event.target) && !folderChips.contains(event.target)) {
    hideFolderDropdown();
  }
  if (searchEngineControl.isOpen() && !searchEngineControl.contains(event.target)) {
    searchEngineControl.close();
  }
  if (addressSuggest.isOpen() && !addressSuggest.contains(event.target)) {
    addressSuggest.hide();
  }
  if (newtabSuggest.isOpen() && !newtabSuggest.contains(event.target)) {
    newtabSuggest.hide();
  }
});

ctxPinBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) invoke("tab_toggle_pin", { id }).catch(() => {});
});

ctxDupBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) invoke("tab_duplicate", { id }).catch(() => {});
});

ctxCloseBtn.addEventListener("click", () => {
  const id = contextMenuTabId;
  hideTabContextMenu();
  if (id !== null) invoke("tab_close", { id }).catch(() => {});
});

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

historyClearBtn.addEventListener("click", () => {
  invoke("history_clear").then(applyLibraryState).catch(() => {});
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

setSettingsCategory(activeSettingsCategory);
invoke("set_ui_overlay", { height: 0 }).catch(() => {});
invoke("get_tabs_state").then(renderTabs).catch(() => {});
invoke("get_settings").then(applySettings).catch(() => {});
invoke("get_library_state").then(applyLibraryState).catch(() => {});
invoke("get_downloads").then(applyDownloads).catch(() => {});
