const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const LIBRARY_OVERLAY_HEIGHT = 340;
const SUGGESTION_ROW_HEIGHT = 42;
const SUGGESTION_MAX_HEIGHT = 268;

const chrome = document.getElementById("chrome");
const tabPositionBtn = document.getElementById("tab-position-btn");
const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
const bookmarkBtn = document.getElementById("bookmark-btn");
const libraryBtn = document.getElementById("library-btn");
const progressBar = document.getElementById("progress-bar");
const tabList = document.getElementById("tab-list");
const newTabBtn = document.getElementById("new-tab-btn");
const suggestionsBox = document.getElementById("suggestions");
const libraryPanel = document.getElementById("library-panel");
const libraryTabBookmarks = document.getElementById("library-tab-bookmarks");
const libraryTabHistory = document.getElementById("library-tab-history");
const historyClearBtn = document.getElementById("history-clear-btn");
const libraryCloseBtn = document.getElementById("library-close-btn");
const libraryList = document.getElementById("library-list");
const libraryEmpty = document.getElementById("library-empty");

let currentUrl = "";
let activeTabId = null;
let activeTabTitle = "";
let library = { history: [], bookmarks: [] };
let libraryOpen = false;
let activeLibraryTab = "bookmarks";
let suggestions = [];
let selectedSuggestion = -1;
let suggestRequestId = 0;
let lastOverlayHeight = 0;
let tabPosition = "top";

function isHttpUrl(url) {
  return url.startsWith("http://") || url.startsWith("https://");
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
}

function syncOverlayHeight() {
  let height = 0;
  if (libraryOpen) {
    height = LIBRARY_OVERLAY_HEIGHT;
    libraryPanel.style.height = `${height}px`;
    suggestionsBox.style.height = "";
  } else if (suggestions.length > 0) {
    height = Math.min(SUGGESTION_MAX_HEIGHT, suggestions.length * SUGGESTION_ROW_HEIGHT + 12);
    suggestionsBox.style.height = `${height}px`;
    libraryPanel.style.height = "";
  } else {
    libraryPanel.style.height = "";
    suggestionsBox.style.height = "";
  }
  if (height !== lastOverlayHeight) {
    lastOverlayHeight = height;
    invoke("set_ui_overlay", { height }).catch(() => {});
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
  setLoading(Boolean(payload.loading));
  backBtn.disabled = !payload.can_go_back;
  forwardBtn.disabled = !payload.can_go_forward;
  reloadBtn.disabled = currentUrl.length === 0;
  syncBookmarkButton();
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
  const activeId = snapshot.active_tab_id;
  activeTabId = activeId;
  tabList.replaceChildren();

  for (const tab of snapshot.tabs) {
    const isActive = tab.id === activeId;
    const item = document.createElement("div");
    item.className = isActive ? "tab active" : "tab";
    item.setAttribute("role", "tab");
    item.setAttribute("aria-selected", String(isActive));
    item.title = tab.title || tab.url || "New Tab";

    const titleSpan = document.createElement("span");
    titleSpan.className = "tab-title";
    titleSpan.textContent = tabLabel(tab);

    const closeBtn = document.createElement("button");
    closeBtn.className = "tab-close";
    closeBtn.type = "button";
    closeBtn.setAttribute("aria-label", "Close tab");
    closeBtn.textContent = "\u00d7";
    closeBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("tab_close", { id: tab.id }).catch(() => {});
    });

    item.addEventListener("click", () => {
      if (!isActive) {
        invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    });

    item.append(titleSpan, closeBtn);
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

function openLibrary(section) {
  if (section) {
    activeLibraryTab = section;
  }
  hideSuggestions();
  libraryOpen = true;
  libraryPanel.hidden = false;
  libraryBtn.classList.add("active");
  libraryBtn.setAttribute("aria-expanded", "true");
  renderLibrary();
  syncOverlayHeight();
}

function closeLibrary() {
  if (!libraryOpen) {
    return;
  }
  libraryOpen = false;
  libraryPanel.hidden = true;
  libraryBtn.classList.remove("active");
  libraryBtn.setAttribute("aria-expanded", "false");
  syncOverlayHeight();
}

function renderLibrary() {
  const isBookmarks = activeLibraryTab === "bookmarks";
  libraryTabBookmarks.classList.toggle("active", isBookmarks);
  libraryTabBookmarks.setAttribute("aria-selected", String(isBookmarks));
  libraryTabHistory.classList.toggle("active", !isBookmarks);
  libraryTabHistory.setAttribute("aria-selected", String(!isBookmarks));

  const items = isBookmarks ? library.bookmarks : library.history;
  historyClearBtn.hidden = isBookmarks || items.length === 0;
  libraryList.replaceChildren();

  if (items.length === 0) {
    libraryEmpty.textContent = isBookmarks ? "No bookmarks yet" : "No history yet";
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

    if (isBookmarks) {
      const removeAction = document.createElement("button");
      removeAction.className = "icon-btn row-action-btn";
      removeAction.type = "button";
      removeAction.title = "Remove bookmark";
      removeAction.setAttribute("aria-label", "Remove bookmark");
      removeAction.append(createSvgIcon(["M6 6l12 12", "M18 6l-12 12"]));
      removeAction.addEventListener("click", (event) => {
        event.stopPropagation();
        invoke("bookmark_remove", { url: entry.url }).catch(() => {});
      });
      actions.append(removeAction);
    }

    row.append(createEntryText(entry), actions);
    row.addEventListener("click", (event) => {
      openUrl(entry.url, event.ctrlKey || event.metaKey);
    });
    libraryList.append(row);
  }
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
  if (libraryOpen) {
    renderLibrary();
  }
}

function openUrl(url, inNewTab) {
  hideSuggestions();
  closeLibrary();
  input.blur();
  if (inNewTab) {
    invoke("tab_create", { url }).catch(() => {});
    return;
  }
  setLoading(true);
  invoke("navigate", { url }).catch(() => setLoading(false));
}

function focusAddress() {
  closeLibrary();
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

listen("focus-address", () => {
  focusAddress();
});

document.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey && !event.altKey;
  const alt = event.altKey && !event.ctrlKey && !event.shiftKey;

  if (event.key === "Escape") {
    if (libraryOpen) {
      event.preventDefault();
      closeLibrary();
    } else if (suggestions.length > 0) {
      event.preventDefault();
      hideSuggestions();
    }
    return;
  }

  if (ctrl && event.key === "Tab") {
    event.preventDefault();
    invoke("tab_cycle", { forward: !event.shiftKey }).catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "t" || key === "е")) {
    event.preventDefault();
    closeLibrary();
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
  }
});

newTabBtn.addEventListener("click", () => {
  closeLibrary();
  invoke("tab_create", { url: null })
    .then(() => {
      input.focus();
    })
    .catch(() => {});
});

tabPositionBtn.addEventListener("click", () => {
  const next = tabPosition === "left" ? "top" : "left";
  invoke("set_tab_position", { position: next })
    .then(applyTabPosition)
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

libraryBtn.addEventListener("click", () => {
  if (libraryOpen) {
    closeLibrary();
  } else {
    openLibrary(activeLibraryTab);
  }
});

libraryCloseBtn.addEventListener("click", () => {
  closeLibrary();
});

libraryTabBookmarks.addEventListener("click", () => {
  activeLibraryTab = "bookmarks";
  renderLibrary();
});

libraryTabHistory.addEventListener("click", () => {
  activeLibraryTab = "history";
  renderLibrary();
});

historyClearBtn.addEventListener("click", () => {
  invoke("history_clear")
    .then(applyLibraryState)
    .catch(() => {});
});

input.addEventListener("input", () => {
  if (libraryOpen) {
    closeLibrary();
  }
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
invoke("get_tab_position")
  .then(applyTabPosition)
  .catch(() => {});
invoke("get_library_state")
  .then(applyLibraryState)
  .catch(() => {});
