<script>
  import { onMount, tick, untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, fly } from "svelte/transition";
  import { createOverlayHold, easeOutExpo, motionDuration, pinForOutro, popover, unpinForIntro } from "./lib/motion.js";
  import Icon from "./components/Icon.svelte";
  import TabBar from "./components/TabBar.svelte";
  import Toolbar from "./components/Toolbar.svelte";
  import BookmarksBar from "./components/BookmarksBar.svelte";
  import NewTab from "./components/NewTab.svelte";
  import SettingsModal from "./components/SettingsModal.svelte";
  import ContextMenu from "./components/ContextMenu.svelte";
  import { closeContextMenu, contextMenuState, openContextMenu } from "./lib/contextMenu.svelte.ts";
  import { invoke, listen } from "./lib/api.js";
  import { normalizeLang, t } from "./lib/i18n";
  import {
    activeTabIdStore,
    dataStatusStore,
    downloadsStore,
    filterStatusStore,
    foldersStore,
    libraryStore,
    navStore,
    settingsStore,
    tabsStore,
  } from "./lib/stores.js";
  import {
    FIND_BAR_HEIGHT,
    INTERNAL_BOOKMARKS,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    MENU_OVERLAY_HEIGHT,
    CUSTOMIZE_OVERLAY_HEIGHT,
    HISTORY_POPUP_OVERLAY_HEIGHT,
    DOWNLOADS_POPUP_OVERLAY_HEIGHT,
    ZOOM_POPUP_OVERLAY_HEIGHT,
    entryTitle,
    DEFAULT_TAB_BAR_LAYOUT,
    DEFAULT_TAB_BAR_RIGHT_LAYOUT,
    DEFAULT_TOOLBAR_LAYOUT,
    internalPageForUrl,
    sanitizeChromeLayouts,
    isBlankUrl,
    isHttpUrl,
    isZoomModified,
    matchesHistoryQuery,
    normalizeBookmarksBarMode,
    normalizeTheme,
  } from "./lib/utils.js";

  let tabBarRef = $state(null);
  let toolbarRef = $state(null);
  let bookmarksBarRef = $state(null);
  let newTabRef = $state(null);
  let settingsRef = $state(null);
  let findInputEl = $state(null);

  let findOpen = $state(false);
  let findQuery = $state("");
  let findCount = $state(null);
  let librarySearch = $state("");
  let activeLibraryTab = $derived(activeInternalPage === INTERNAL_BOOKMARKS ? "bookmarks" : "history");
  let lastOverlayHeight = 0;
  let lastBottomOverlayHeight = 0;
  let escapeHandledAt = 0;
  let suggestOverlayHeight = 0;
  let inputCtxGen = 0;
  let startupFocusDone = false;
  let focusTimer = null;
  let menuOpen = $state(false);
  let zoomPopupOpen = $state(false);
  let zoomOverlayActive = $state(false);
  let zoomOverlayHeight = $state(0);
  let historyPopupOpen = $state(false);
  let historyOverlayActive = $state(false);
  let historyOverlayHeight = $state(0);
  let downloadsPopupOpen = $state(false);
  let downloadsOverlayActive = $state(false);
  let downloadsOverlayHeight = $state(0);
  let findOverlayPos = $state(null);
  let customizingToolbar = $state(false);
  let customizeOverlayActive = $state(false);
  let customizeOverlayHeight = $state(CUSTOMIZE_OVERLAY_HEIGHT);
  let bookmarksOverflowOverlayHeight = 0;

  const findOverlayHold = createOverlayHold(() => {
    if (!findOpen) {
      findOverlayPos = null;
      syncOverlayHeight();
    }
  });
  const zoomOverlayHold = createOverlayHold(() => {
    if (!zoomPopupOpen) {
      zoomOverlayActive = false;
      syncOverlayHeight();
    }
  });
  const historyOverlayHold = createOverlayHold(() => {
    if (!historyPopupOpen) {
      historyOverlayActive = false;
      syncOverlayHeight();
    }
  });
  const downloadsOverlayHold = createOverlayHold(() => {
    if (!downloadsPopupOpen) {
      downloadsOverlayActive = false;
      syncOverlayHeight();
    }
  });
  const customizeOverlayHold = createOverlayHold(() => {
    if (!customizingToolbar) {
      customizeOverlayActive = false;
      syncOverlayHeight();
    }
  });
  let windowControlsMode = $state("full");
  let incognito = $state(false);
  let wheelAccum = 0;
  let wheelLastAt = 0;

  let tabs = $derived($tabsStore);
  let folders = $derived($foldersStore);
  let activeTabId = $derived($activeTabIdStore);
  let nav = $derived($navStore);
  let settings = $derived($settingsStore);
  let library = $derived($libraryStore);
  let downloads = $derived($downloadsStore);
  let filterStatus = $derived($filterStatusStore);
  let dataStatus = $derived($dataStatusStore);

  let activeTab = $derived(tabs.find((t) => t.id === activeTabId) || null);
  let activeInternalPage = $derived(internalPageForUrl(nav.url));
  let isNewTab = $derived(Boolean(activeTab && isBlankUrl(nav.url)));
  let isLibrary = $derived(activeInternalPage === INTERNAL_HISTORY || activeInternalPage === INTERNAL_BOOKMARKS);
  let isSettings = $derived(activeInternalPage === INTERNAL_SETTINGS);
  let isDownloads = $derived(activeInternalPage === INTERNAL_DOWNLOADS);
  let pageZoom = $derived(nav.zoom ?? 1);
  let lang = $derived(normalizeLang(settings.language));
  let theme = $derived(normalizeTheme(settings.theme));
  let findBarPosition = $derived(settings.find_bar_position === "bottom" ? "bottom" : "top");
  let bookmarksBarMode = $derived(normalizeBookmarksBarMode(settings.bookmarks_bar_mode));
  let showBookmarksBar = $derived(
    bookmarksBarMode === "always" || (bookmarksBarMode === "new_tab" && isNewTab)
  );
  let chromeLayouts = $derived(sanitizeChromeLayouts(settings.tab_bar_layout, settings.tab_bar_right_layout, settings.toolbar_layout));
  let tabBarLayout = $derived(chromeLayouts.tab_bar_layout);
  let tabBarRightLayout = $derived(chromeLayouts.tab_bar_right_layout);
  let toolbarLayout = $derived(chromeLayouts.toolbar_layout);
  let sidebarCollapsed = $derived(settings.tab_position === "left" && Boolean(settings.sidebar_collapsed));
  let toolbarCollapsed = $derived(settings.tab_position === "top" && !customizingToolbar && toolbarLayout.length === 0);
  let urlbarRef = $derived(settings.tab_position === "top" && tabBarLayout.includes("urlbar") ? tabBarRef : toolbarRef);

  let filteredLibrary = $derived.by(() => {
    if (!isLibrary) return [];
    const source = activeLibraryTab === "bookmarks" ? library.bookmarks : library.history;
    const needle = librarySearch.trim().toLowerCase();
    if (!needle) return source;
    return source.filter((entry) => matchesHistoryQuery(entry, needle));
  });

  let hasFinishedDownloads = $derived(downloads.some((d) => d.status !== "downloading"));

  function downloadStatusLabel(dl) {
    if (dl.status === "downloading") return `${Math.round((dl.progress || 0) * 100)}%`;
    if (dl.status === "done") return t("dlDone", lang);
    if (dl.status === "canceled") return t("dlCanceled", lang);
    if (dl.status === "failed") return t("dlFailed", lang);
    return dl.status;
  }

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.lang = lang;
    document.documentElement.dataset.smoothScroll = settings.smooth_scrolling !== false ? "on" : "off";
    if (incognito) {
      document.documentElement.dataset.incognito = "true";
    } else {
      delete document.documentElement.dataset.incognito;
    }
  });

  $effect(() => {
    void contextMenuState.overlayHeight;
    untrack(syncOverlayHeight);
  });

  function handleZoomPopupChange(open, h = ZOOM_POPUP_OVERLAY_HEIGHT) {
    zoomPopupOpen = open;
    const nextH = typeof h === "number" ? Math.max(0, h) : ZOOM_POPUP_OVERLAY_HEIGHT;
    if (open) {
      zoomOverlayHeight = nextH;
      if (nextH > 0) {
        zoomOverlayHold.hold();
        zoomOverlayActive = true;
      } else {
        zoomOverlayHold.cancel();
        zoomOverlayActive = false;
      }
      syncOverlayHeight();
    } else if (zoomOverlayActive && zoomOverlayHeight > 0) {
      zoomOverlayHold.release(160);
    } else {
      zoomOverlayHold.cancel();
      zoomOverlayHeight = 0;
      zoomOverlayActive = false;
      syncOverlayHeight();
    }
  }

  function handleHistoryPopupChange(open, h = HISTORY_POPUP_OVERLAY_HEIGHT) {
    historyPopupOpen = open;
    const nextH = typeof h === "number" ? Math.max(0, h) : HISTORY_POPUP_OVERLAY_HEIGHT;
    if (open) {
      historyOverlayHeight = nextH;
      if (nextH > 0) {
        historyOverlayHold.hold();
        historyOverlayActive = true;
      } else {
        historyOverlayHold.cancel();
        historyOverlayActive = false;
      }
      syncOverlayHeight();
    } else if (historyOverlayActive && historyOverlayHeight > 0) {
      historyOverlayHold.release(180);
    } else {
      historyOverlayHold.cancel();
      historyOverlayHeight = 0;
      historyOverlayActive = false;
      syncOverlayHeight();
    }
  }

  function handleDownloadsPopupChange(open, h = DOWNLOADS_POPUP_OVERLAY_HEIGHT) {
    downloadsPopupOpen = open;
    const nextH = typeof h === "number" ? Math.max(0, h) : DOWNLOADS_POPUP_OVERLAY_HEIGHT;
    if (open) {
      downloadsOverlayHeight = nextH;
      if (nextH > 0) {
        downloadsOverlayHold.hold();
        downloadsOverlayActive = true;
      } else {
        downloadsOverlayHold.cancel();
        downloadsOverlayActive = false;
      }
      syncOverlayHeight();
    } else if (downloadsOverlayActive && downloadsOverlayHeight > 0) {
      downloadsOverlayHold.release(180);
    } else {
      downloadsOverlayHold.cancel();
      downloadsOverlayHeight = 0;
      downloadsOverlayActive = false;
      syncOverlayHeight();
    }
  }

  function syncOverlayHeight() {
    let height = 0;
    const bottomHeight =
      (findOpen && findBarPosition === "bottom") || findOverlayPos === "bottom"
        ? FIND_BAR_HEIGHT
        : 0;
    const ctxH = contextMenuState.overlayHeight;
    if (suggestOverlayHeight > 0) height = Math.max(height, suggestOverlayHeight);
    if (historyOverlayActive) height = Math.max(height, historyOverlayHeight);
    if (downloadsOverlayActive) height = Math.max(height, downloadsOverlayHeight);
    if (customizeOverlayActive) height = Math.max(height, customizeOverlayHeight);
    if (bookmarksOverflowOverlayHeight > 0) height = Math.max(height, bookmarksOverflowOverlayHeight);
    if (ctxH > 0) height = Math.max(height, ctxH);
    if (menuOpen && settings.tab_position === "top") height = Math.max(height, MENU_OVERLAY_HEIGHT);
    if (zoomOverlayActive && zoomOverlayHeight > 0) height = Math.max(height, zoomOverlayHeight);
    if ((findOpen && findBarPosition === "top") || findOverlayPos === "top") {
      height = Math.max(height, FIND_BAR_HEIGHT);
    }
    if (height !== lastOverlayHeight || bottomHeight !== lastBottomOverlayHeight) {
      lastOverlayHeight = height;
      lastBottomOverlayHeight = bottomHeight;
      invoke("set_ui_overlay", { height, bottomHeight }).catch(() => {});
    }
  }

  function applySettings(next) {
    if (!next) return;
    const prevPos = settings.tab_position;
    const prevSidebarCollapsed = Boolean(settings.sidebar_collapsed);
    const prevFindPos = settings.find_bar_position;
    const prevBookmarksMode = settings.bookmarks_bar_mode;
    settingsStore.set({ ...settings, ...next });
    if (next.tab_position && next.tab_position !== prevPos) {
      tabBarRef?.hideMenus();
      toolbarRef?.closeHistoryPopup();
      toolbarRef?.closeDownloadsPopup();
      syncOverlayHeight();
    } else if (
      typeof next.sidebar_collapsed === "boolean" &&
      next.sidebar_collapsed !== prevSidebarCollapsed
    ) {
      tabBarRef?.hideMenus();
      toolbarRef?.closeHistoryPopup();
      toolbarRef?.closeDownloadsPopup();
      urlbarRef?.closeZoomPopup();
      hideAllSuggestions();
    } else if (next.find_bar_position && next.find_bar_position !== prevFindPos) {
      if (findOpen) findOverlayPos = next.find_bar_position === "bottom" ? "bottom" : "top";
      syncOverlayHeight();
    } else if (next.bookmarks_bar_mode && next.bookmarks_bar_mode !== prevBookmarksMode) {
      toolbarRef?.closeHistoryPopup();
      toolbarRef?.closeDownloadsPopup();
      urlbarRef?.closeZoomPopup();
      hideAllSuggestions();
    }
    if (next.newtab_suggestions_enabled === false) {
      newTabRef?.hideSuggestions();
    }
  }

  function updateSetting(patch) {
    invoke("update_settings", { patch })
      .then(applySettings)
      .catch(() => {});
  }

  function toggleBookmarksBar() {
    updateSetting({
      bookmarks_bar_mode: bookmarksBarMode === "always" ? "hidden" : "always",
    });
  }

  function toggleSidebar() {
    if (settings.tab_position !== "left") return;
    updateSetting({ sidebar_collapsed: !settings.sidebar_collapsed });
  }

  function openIncognitoWindow() {
    invoke("open_incognito_window").catch(() => {});
  }

  function updateLayouts(tab_bar_layout, tab_bar_right_layout, toolbar_layout) {
    const clean = sanitizeChromeLayouts(tab_bar_layout, tab_bar_right_layout, toolbar_layout);
    updateSetting(clean);
  }

  function resetLayouts() {
    updateSetting({
      tab_bar_layout: [...DEFAULT_TAB_BAR_LAYOUT],
      tab_bar_right_layout: [...DEFAULT_TAB_BAR_RIGHT_LAYOUT],
      toolbar_layout: [...DEFAULT_TOOLBAR_LAYOUT],
    });
  }

  function setCustomizingToolbar(active) {
    if (customizingToolbar === active) return;
    if (!active) tabBarRef?.clearDragIndicator();
    customizingToolbar = active;
    if (active) {
      customizeOverlayHold.hold();
      customizeOverlayActive = true;
    } else {
      customizeOverlayHold.release(170);
    }
    invoke("set_customizing_toolbar", { active }).catch(() => {});
    syncOverlayHeight();
  }

  function applyLibraryState(snapshot) {
    if (!snapshot) return;
    libraryStore.set({
      history: Array.isArray(snapshot.history) ? snapshot.history : [],
      bookmarks: Array.isArray(snapshot.bookmarks) ? snapshot.bookmarks : [],
      shortcuts: Array.isArray(snapshot.shortcuts) ? snapshot.shortcuts : [],
    });
  }

  function applyNavState(payload) {
    if (!payload) return;
    navStore.update((prev) => ({
      url: payload.url || "",
      title: typeof payload.title === "string" ? payload.title : prev.title,
      loading: Boolean(payload.loading),
      can_go_back: Boolean(payload.can_go_back),
      can_go_forward: Boolean(payload.can_go_forward),
      zoom: typeof payload.zoom === "number" && Number.isFinite(payload.zoom) ? payload.zoom : prev.zoom,
    }));
  }

  function applyTabsSnapshot(snapshot) {
    if (!snapshot || !Array.isArray(snapshot.tabs)) return;
    const prevActive = activeTabId;
    const nextActive = snapshot.active_tab_id;
    tabsStore.set(snapshot.tabs);
    foldersStore.set(Array.isArray(snapshot.folders) ? snapshot.folders : []);
    activeTabIdStore.set(nextActive);
    if (prevActive !== null && nextActive !== prevActive && findOpen) {
      closeFindBar();
    }
    const tab = snapshot.tabs.find((t) => t.id === nextActive);
    if (tab) applyNavState(tab);
    if (!startupFocusDone && prevActive === null && tab) {
      startupFocusDone = true;
      if (isBlankUrl(tab.url)) focusAddressSoon();
    }
  }

  function shouldAutoFocusAddress() {
    if (!isNewTab || findOpen || customizingToolbar || contextMenuState.open) return false;
    const active = document.activeElement;
    if (active && active !== document.body && active !== document.documentElement && active.id !== "address-input") {
      if (active.matches("input, textarea, [contenteditable='true']")) return false;
    }
    return true;
  }

  async function focusAddressSoon() {
    if (focusTimer) clearTimeout(focusTimer);
    await tick();
    if (shouldAutoFocusAddress()) urlbarRef?.focus();
    focusTimer = setTimeout(() => {
      focusTimer = null;
      if (shouldAutoFocusAddress()) urlbarRef?.focus();
    }, 90);
  }

  function hideAllSuggestions() {
    toolbarRef?.hideSuggestions();
    tabBarRef?.hideSuggestions();
    newTabRef?.hideSuggestions();
  }

  function openUrl(url, inNewTab) {
    hideAllSuggestions();
    if (inNewTab) {
      invoke("tab_create", { url }).catch(() => {});
      return;
    }
    navStore.update((prev) => ({ ...prev, loading: true }));
    invoke("navigate", { url }).catch(() => {
      navStore.update((prev) => ({ ...prev, loading: false }));
    });
  }

  function openInternalTab(targetUrl) {
    hideAllSuggestions();
    const isLib = targetUrl === INTERNAL_HISTORY || targetUrl === INTERNAL_BOOKMARKS;
    const existing = tabs.find((tab) => {
      const page = internalPageForUrl(tab.url);
      return isLib ? page === INTERNAL_HISTORY || page === INTERNAL_BOOKMARKS : page === targetUrl;
    });
    if (existing) {
      if (existing.id !== activeTabId) {
        invoke("tab_switch", { id: existing.id }).catch(() => {});
      }
      return;
    }
    invoke("tab_create", { url: targetUrl }).catch(() => {});
  }

  function createNewTab() {
    invoke("tab_create", { url: null })
      .then(() => focusAddressSoon())
      .catch(() => {});
  }

  async function openFindBar() {
    if (internalPageForUrl(nav.url) !== "") return;
    hideAllSuggestions();
    const wasOpen = findOpen;
    findOverlayHold.hold();
    findOpen = true;
    findOverlayPos = findBarPosition;
    syncOverlayHeight();
    await tick();
    findInputEl?.focus();
    findInputEl?.select();
    if (!wasOpen && findQuery) {
      invoke("find_in_page", { query: findQuery }).catch(() => {});
    }
  }

  function closeFindBar() {
    if (!findOpen) return;
    findOpen = false;
    findCount = null;
    invoke("find_finish").catch(() => {});
    findOverlayHold.release(200);
  }

  function handleEscape() {
    const now = Date.now();
    if (now - escapeHandledAt < 50) return false;
    escapeHandledAt = now;
    if (closeContextMenu()) {
      return true;
    }
    if (settingsRef?.handleEscape()) return true;
    if (newTabRef?.handleEscape()) return true;
    if (bookmarksBarRef?.handleEscape()) return true;
    if (tabBarRef?.handleEscape()) return true;
    if (toolbarRef?.closeDownloadsPopup()) {
      return true;
    }
    if (toolbarRef?.closeHistoryPopup()) {
      return true;
    }
    if (customizingToolbar) {
      setCustomizingToolbar(false);
      return true;
    }
    if (urlbarRef?.closeZoomPopup()) {
      return true;
    }
    if (urlbarRef?.isSuggestionsOpen()) {
      hideAllSuggestions();
      return true;
    }
    if (findOpen) {
      closeFindBar();
      return true;
    }
    if (nav.loading) {
      invoke("stop_loading").catch(() => {});
      return true;
    }
    return false;
  }

  function onGlobalKeydown(event) {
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
      if (activeTabId !== null) invoke("tab_close", { id: activeTabId }).catch(() => {});
    } else if (ctrl && !event.shiftKey && (key === "l" || key === "д")) {
      event.preventDefault();
      urlbarRef?.focus();
    } else if (ctrl && !event.shiftKey && (event.code === "KeyF" || (!event.code && (key === "f" || key === "а")))) {
      event.preventDefault();
      openFindBar();
    } else if (ctrl && event.shiftKey && (event.code === "KeyB" || (!event.code && (key === "b" || key === "и")))) {
      event.preventDefault();
      toggleBookmarksBar();
    } else if (
      ctrl &&
      !event.shiftKey &&
      settings.tab_position === "left" &&
      (event.code === "KeyS" || (!event.code && (key === "s" || key === "ы")))
    ) {
      event.preventDefault();
      toggleSidebar();
    } else if (ctrl && event.shiftKey && (event.code === "KeyN" || (!event.code && (key === "n" || key === "т")))) {
      event.preventDefault();
      openIncognitoWindow();
    } else if (
      (ctrl && event.shiftKey && (key === "i" || key === "ш")) ||
      (!event.ctrlKey && !event.altKey && !event.shiftKey && event.key === "F12")
    ) {
      event.preventDefault();
      invoke("toggle_devtools").catch(() => {});
    } else if (ctrl && !event.shiftKey && (event.key === "," || key === "б")) {
      event.preventDefault();
      openInternalTab(INTERNAL_SETTINGS);
    } else if (
      (ctrl && !event.shiftKey && (key === "r" || key === "к")) ||
      (!event.ctrlKey && !event.altKey && !event.shiftKey && event.key === "F5")
    ) {
      event.preventDefault();
      if (isHttpUrl(nav.url)) {
        navStore.update((prev) => ({ ...prev, loading: true }));
      }
      invoke("reload").catch(() => navStore.update((prev) => ({ ...prev, loading: false })));
    } else if (alt && event.key === "ArrowLeft") {
      event.preventDefault();
      invoke("go_back").catch(() => {});
    } else if (alt && event.key === "ArrowRight") {
      event.preventDefault();
      invoke("go_forward").catch(() => {});
    } else if (ctrl && !event.shiftKey && event.key >= "1" && event.key <= "9") {
      event.preventDefault();
      invoke("tab_select_index", { index: Number(event.key) - 1 }).catch(() => {});
    } else if (ctrl && (event.key === "+" || event.key === "=" || event.code === "NumpadAdd")) {
      event.preventDefault();
      invoke("zoom_adjust", { delta: 1 }).catch(() => {});
    } else if (ctrl && (event.key === "-" || event.code === "NumpadSubtract")) {
      event.preventDefault();
      invoke("zoom_adjust", { delta: -1 }).catch(() => {});
    } else if (ctrl && !event.shiftKey && (event.key === "0" || event.code === "Numpad0")) {
      event.preventDefault();
      invoke("zoom_adjust", { delta: 0 }).catch(() => {});
    }
  }

  function onGlobalWheel(event) {
    if (!event.ctrlKey || event.altKey || event.deltaY === 0) return;
    event.preventDefault();
    const now = Date.now();
    if (now - wheelLastAt > 180) wheelAccum = 0;
    wheelLastAt = now;
    if ((wheelAccum > 0 && event.deltaY < 0) || (wheelAccum < 0 && event.deltaY > 0)) {
      wheelAccum = 0;
    }
    wheelAccum += event.deltaY;
    if (Math.abs(wheelAccum) >= 40) {
      const delta = wheelAccum < 0 ? 1 : -1;
      wheelAccum = 0;
      invoke("zoom_adjust", { delta }).catch(() => {});
    }
  }

  function onGlobalMousedownCapture(event) {
    if (windowControlsMode !== "close-only" || event.button !== 0 || event.detail < 2) return;
    if (!(event.target instanceof HTMLElement)) return;
    const attr = event.target.getAttribute("data-tauri-drag-region");
    if (attr === "" || attr === "true") {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }



  async function readClipboardText() {
    try {
      const text = await invoke("clipboard_read_text");
      return typeof text === "string" ? text : "";
    } catch {
      try {
        return await navigator.clipboard.readText();
      } catch {
        return "";
      }
    }
  }

  async function writeClipboardText(text) {
    try {
      await invoke("clipboard_write_text", { text });
    } catch {
      try {
        await navigator.clipboard.writeText(text);
      } catch {}
    }
  }

  function replaceSelectionText(menu, text) {
    const el = menu.el;
    if (!el || !el.isConnected) return;
    el.focus();
    if (menu.isEditable) {
      if (text) document.execCommand("insertText", false, text);
      else document.execCommand("delete", false);
      return;
    }
    if (typeof el.setRangeText === "function") {
      el.setRangeText(text, menu.start, menu.end, text ? "end" : "start");
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }
  }

  function restoreInputFocus(menu) {
    const el = menu?.el;
    if (!el || !el.isConnected) return;
    el.focus();
    if (!menu.isEditable && typeof el.setSelectionRange === "function") {
      try {
        el.setSelectionRange(menu.start, menu.end);
      } catch {}
    }
  }

  async function runInputCtxAction(menu, action) {
    if (!menu || !menu.el?.isConnected) return;
    if (action === "cut") {
      if (!menu.hasSelection || menu.readOnly) return;
      await writeClipboardText(menu.selectedText);
      replaceSelectionText(menu, "");
    } else if (action === "copy") {
      if (!menu.hasSelection) return;
      await writeClipboardText(menu.selectedText);
      restoreInputFocus(menu);
    } else if (action === "paste") {
      if (menu.readOnly) return;
      const text = await readClipboardText();
      if (text) replaceSelectionText(menu, text);
      else restoreInputFocus(menu);
    } else if (action === "paste-go") {
      const text = (await readClipboardText()).trim();
      if (!text) return;
      menu.el.blur();
      openUrl(text, false);
    } else if (action === "select-all") {
      menu.el.focus();
      if (menu.isEditable) {
        const range = document.createRange();
        range.selectNodeContents(menu.el);
        const sel = window.getSelection();
        sel?.removeAllRanges();
        sel?.addRange(range);
      } else if (typeof menu.el.select === "function") {
        menu.el.select();
      }
    }
  }

  async function onGlobalContextmenu(event) {
    if (event.defaultPrevented) return;
    const rawTarget = event.target instanceof Element ? event.target : null;
    const el = rawTarget?.closest('input, textarea, [contenteditable="true"]');
    event.preventDefault();
    if (!el || el.disabled) {
      closeContextMenu();
      return;
    }
    if (el.id === "address-input" && customizingToolbar) return;
    event.stopPropagation();
    urlbarRef?.closeZoomPopup();
    hideAllSuggestions();
    toolbarRef?.closeHistoryPopup();
    toolbarRef?.closeDownloadsPopup();
    tabBarRef?.hideMenus();

    const isEditable = el.getAttribute("contenteditable") === "true";
    const isAddressBar = el.id === "address-input";
    const isFindInput = el.id === "find-input";
    const readOnly = Boolean(el.readOnly);
    const pos = { x: event.clientX, y: event.clientY };
    let start = 0;
    let end = 0;
    let selectedText = "";
    if (isEditable) {
      selectedText = window.getSelection()?.toString() || "";
    } else if (typeof el.selectionStart === "number" && typeof el.selectionEnd === "number") {
      start = el.selectionStart;
      end = el.selectionEnd;
      selectedText = (el.value || "").slice(start, end);
    }
    const meta = {
      el,
      isEditable,
      readOnly,
      start,
      end,
      selectedText,
      hasSelection: selectedText.length > 0,
    };
    const gen = ++inputCtxGen;
    const clipText = readOnly && !isAddressBar ? "" : await readClipboardText();
    if (gen !== inputCtxGen || !el.isConnected) return;
    const items = [
      {
        id: "input-ctx-cut",
        label: t("cut", lang),
        disabled: !meta.hasSelection || readOnly,
        action: () => runInputCtxAction(meta, "cut"),
      },
      {
        id: "input-ctx-copy",
        label: t("copy", lang),
        disabled: !meta.hasSelection,
        action: () => runInputCtxAction(meta, "copy"),
      },
      {
        id: "input-ctx-paste",
        label: t("paste", lang),
        disabled: readOnly || clipText.length === 0,
        action: () => runInputCtxAction(meta, "paste"),
      },
    ];
    if (isAddressBar) {
      items.push({
        id: "input-ctx-paste-go",
        label: t("pasteAndGo", lang),
        disabled: clipText.trim().length === 0,
        action: () => runInputCtxAction(meta, "paste-go"),
      });
    }
    items.push(
      { type: "separator" },
      {
        id: "input-ctx-select-all",
        label: t("selectAll", lang),
        action: () => runInputCtxAction(meta, "select-all"),
      }
    );
    openContextMenu(pos, items, {
      preserveFocus: true,
      needsOverlay: isAddressBar || isFindInput || Boolean(el.closest(".bookmarks-bar")),
      onClose: () => restoreInputFocus(meta),
    });
  }

  function onGlobalClick(event) {
    tabBarRef?.handleOutsideClick(event.target);
    settingsRef?.handleOutsideClick(event.target);
    toolbarRef?.handleOutsideClick(event.target);
    newTabRef?.handleOutsideClick(event.target);
  }

  onMount(() => {
    let disposed = false;
    const unlisteners = [];
    const sub = (name, fn) => {
      listen(name, fn)
        .then((un) => {
          if (disposed) un();
          else unlisteners.push(un);
        })
        .catch(() => {});
    };

    sub("tabs-state", ({ payload }) => applyTabsSnapshot(payload));
    sub("nav-state", ({ payload }) => applyNavState(payload));
    sub("library-state", ({ payload }) => applyLibraryState(payload));
    sub("tab-position", ({ payload }) => applySettings({ tab_position: payload }));
    sub("settings-state", ({ payload }) => applySettings(payload));
    sub("filters-status", ({ payload }) => {
      if (!payload) return;
      filterStatusStore.set({ busy: Boolean(payload.busy), message: payload.message || "" });
      if (settingsRef?.getActiveCategory() === "data") {
        dataStatusStore.set(payload.message || "");
      }
    });
    sub("downloads-state", ({ payload }) => downloadsStore.set(Array.isArray(payload) ? payload : []));
    sub("focus-address", () => urlbarRef?.focus());
    sub("focus-find", () => openFindBar());
    sub("find-count", ({ payload }) => {
      if (!findOpen || !payload || payload.tab_id !== activeTabId) return;
      findCount = typeof payload.count === "number" ? payload.count : null;
    });
    sub("open-settings", () => openInternalTab(INTERNAL_SETTINGS));
    sub("toggle-bookmarks-bar", () => toggleBookmarksBar());
    sub("toggle-sidebar", () => toggleSidebar());
    sub("escape-pressed", () => handleEscape());

    document.addEventListener("keydown", onGlobalKeydown);
    document.addEventListener("mousedown", onGlobalMousedownCapture, true);
    document.addEventListener("click", onGlobalClick);
    document.addEventListener("contextmenu", onGlobalContextmenu);
    window.addEventListener("wheel", onGlobalWheel, { passive: false });

    invoke("get_incognito_mode")
      .then((value) => {
        incognito = Boolean(value);
      })
      .catch(() => {});
    invoke("get_window_controls_mode")
      .then((value) => {
        if (value === "close-only" || value === "full") windowControlsMode = value;
      })
      .catch(() => {});
    invoke("set_ui_overlay", { height: 0, bottomHeight: 0 }).catch(() => {});
    invoke("get_tabs_state").then(applyTabsSnapshot).catch(() => {});
    invoke("get_settings").then(applySettings).catch(() => {});
    invoke("get_library_state").then(applyLibraryState).catch(() => {});
    invoke("get_downloads").then((list) => downloadsStore.set(Array.isArray(list) ? list : [])).catch(() => {});

    return () => {
      disposed = true;
      document.removeEventListener("keydown", onGlobalKeydown);
      document.removeEventListener("mousedown", onGlobalMousedownCapture, true);
      document.removeEventListener("click", onGlobalClick);
      document.removeEventListener("contextmenu", onGlobalContextmenu);
      window.removeEventListener("wheel", onGlobalWheel);
      if (focusTimer) clearTimeout(focusTimer);
      findOverlayHold.cancel();
      zoomOverlayHold.cancel();
      historyOverlayHold.cancel();
      downloadsOverlayHold.cancel();
      customizeOverlayHold.cancel();
      for (const un of unlisteners) un();
    };
  });
</script>

<div
  id="chrome"
  class="chrome"
  data-tab-position={settings.tab_position}
  data-sidebar-collapsed={sidebarCollapsed ? "true" : undefined}
  data-incognito={incognito ? "true" : undefined}
  data-suggestions-mode={settings.address_suggestions_mode}
  data-toolbar-empty={toolbarCollapsed ? "true" : undefined}
  data-bookmarks-bar={showBookmarksBar ? "true" : undefined}
  data-find-position={findBarPosition}
>
  <TabBar
    {tabs}
    {folders}
    {activeTabId}
    tabPosition={settings.tab_position}
    {sidebarCollapsed}
    {incognito}
    {windowControlsMode}
    {lang}
    {nav}
    bookmarks={library.bookmarks}
    {downloads}
    {settings}
    {activeInternalPage}
    {tabBarLayout}
    {tabBarRightLayout}
    {toolbarLayout}
    customizing={customizingToolbar}
    {historyPopupOpen}
    {downloadsPopupOpen}
    bind:this={tabBarRef}
    onCustomizeStart={() => setCustomizingToolbar(true)}
    onCustomizeDone={() => setCustomizingToolbar(false)}
    onUpdateLayouts={updateLayouts}
    onUpdateSetting={updateSetting}
    onResetLayouts={resetLayouts}
    onOpenUrl={openUrl}
    onOpenInternal={openInternalTab}
    onCreateNewTab={createNewTab}
    onNewFolder={() => tabBarRef?.createNewFolder()}
    onToggleTabPosition={() => updateSetting({ tab_position: settings.tab_position === "left" ? "top" : "left" })}
    onToggleSidebar={toggleSidebar}
    onOpenIncognito={openIncognitoWindow}
    onToggleAdblock={() => updateSetting({ adblock_enabled: !settings.adblock_enabled })}
    onToggleBookmark={() => {
      if (!isHttpUrl(nav.url)) return;
      invoke("bookmark_toggle", { url: nav.url, title: nav.title || "" })
        .then(applyLibraryState)
        .catch(() => {});
    }}
    onZoomStep={(delta) => invoke("zoom_adjust", { delta }).catch(() => {})}
    onResetZoom={() => {
      if (activeTabId !== null) invoke("tab_reset_zoom", { tabId: activeTabId }).catch(() => {});
    }}
    onZoomPopupChange={handleZoomPopupChange}
    onZoomPopupOutroEnd={() => zoomOverlayHold.now()}
    onSuggestionsState={(st) => {
      suggestOverlayHeight = st.height;
      syncOverlayHeight();
    }}
    onToggleHistoryPopup={(rect, zone) => toolbarRef?.toggleHistoryPopup(rect, zone)}
    onToggleDownloadsPopup={(rect, zone) => toolbarRef?.toggleDownloadsPopup(rect, zone)}
    onLibraryUpdate={applyLibraryState}
    onFocusAddress={() => urlbarRef?.focus()}
    onMenuChange={(open) => {
      menuOpen = open;
      syncOverlayHeight();
    }}
  />

  <Toolbar
    {nav}
    {tabs}
    history={library.history}
    bookmarks={library.bookmarks}
    {downloads}
    {settings}
    {activeInternalPage}
    {activeTabId}
    {incognito}
    {windowControlsMode}
    {lang}
    {tabBarLayout}
    {tabBarRightLayout}
    {toolbarLayout}
    customizing={customizingToolbar}
    bind:this={toolbarRef}
    onOpenUrl={openUrl}
    onOpenInternal={openInternalTab}
    onCreateNewTab={createNewTab}
    onNewFolder={() => tabBarRef?.createNewFolder()}
    onToggleTabPosition={() => updateSetting({ tab_position: settings.tab_position === "left" ? "top" : "left" })}
    onToggleAdblock={() => updateSetting({ adblock_enabled: !settings.adblock_enabled })}
    onToggleBookmark={() => {
      if (!isHttpUrl(nav.url)) return;
      invoke("bookmark_toggle", { url: nav.url, title: nav.title || "" })
        .then(applyLibraryState)
        .catch(() => {});
    }}
    onZoomStep={(delta) => invoke("zoom_adjust", { delta }).catch(() => {})}
    onResetZoom={() => {
      if (activeTabId !== null) invoke("tab_reset_zoom", { tabId: activeTabId }).catch(() => {});
    }}
    onZoomPopupChange={handleZoomPopupChange}
    onZoomPopupOutroEnd={() => zoomOverlayHold.now()}
    onSuggestionsState={(st) => {
      suggestOverlayHeight = st.height;
      syncOverlayHeight();
    }}
    onCustomizeStart={() => setCustomizingToolbar(true)}
    onCustomizeDone={() => setCustomizingToolbar(false)}
    onUpdateLayouts={updateLayouts}
    onUpdateSetting={updateSetting}
    onResetLayouts={resetLayouts}
    onOpenIncognito={openIncognitoWindow}
    onHistoryPopupChange={handleHistoryPopupChange}
    onHistoryPopupOutroEnd={() => historyOverlayHold.now()}
    onDownloadsPopupChange={handleDownloadsPopupChange}
    onDownloadsPopupOutroEnd={() => downloadsOverlayHold.now()}
    onCustomizeOverlayHeight={(h) => {
      customizeOverlayHeight = h > 0 ? h : CUSTOMIZE_OVERLAY_HEIGHT;
      if (customizeOverlayActive) syncOverlayHeight();
    }}
  />

  <BookmarksBar
    visible={showBookmarksBar}
    bookmarks={library.bookmarks}
    {tabs}
    {lang}
    {theme}
    needsMenuOverlay={true}
    canBookmarkCurrent={isHttpUrl(nav.url) && !library.bookmarks.some((b) => b.url === nav.url)}
    bind:this={bookmarksBarRef}
    onOpenUrl={openUrl}
    onAddCurrentBookmark={() => {
      if (!isHttpUrl(nav.url) || library.bookmarks.some((b) => b.url === nav.url)) return;
      invoke("bookmark_toggle", { url: nav.url, title: nav.title || "" })
        .then(applyLibraryState)
        .catch(() => {});
    }}
    onRenameBookmark={(url, title) =>
      invoke("bookmark_rename", { url, title }).then(applyLibraryState)
    }
    onReorderBookmark={(url, toIndex) =>
      invoke("bookmark_reorder", { url, toIndex }).then(applyLibraryState)
    }
    onRemoveBookmark={(url) => {
      invoke("bookmark_remove", { url }).then(applyLibraryState).catch(() => {});
    }}
    onHideBookmarksBar={() => updateSetting({ bookmarks_bar_mode: "hidden" })}
    onOverflowOverlayChange={(h) => {
      if (bookmarksOverflowOverlayHeight !== h) {
        bookmarksOverflowOverlayHeight = h;
        syncOverlayHeight();
      }
    }}
  />

  {#if findOpen}
  <div
    id="find-bar"
    class="find-bar"
    role="search"
    aria-label={t("findInPage", lang)}
    transition:fly={{ y: findBarPosition === "bottom" ? 10 : -10, duration: motionDuration(200), easing: easeOutExpo }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
    onoutroend={() => { if (!findOpen) findOverlayHold.now(); }}
  >
    {#if findCount !== null && findQuery}
    <span class={["find-count", findCount === 0 && "empty"]} transition:fade={{ duration: motionDuration(140) }}>
      {findCount === 0 ? "0" : findCount >= 1000 ? "1000+" : findCount}
    </span>
    {/if}
    <input
      id="find-input"
      class="find-input"
      type="text"
      placeholder={t("findPlaceholder", lang)}
      spellcheck="false"
      aria-label={t("findText", lang)}
      bind:this={findInputEl}
      bind:value={findQuery}
      oninput={() => {
        if (!findQuery) findCount = null;
        invoke("find_in_page", { query: findQuery }).catch(() => {});
      }}
      onkeydown={(event) => {
        if (event.key === "Enter" && !event.isComposing) {
          event.preventDefault();
          invoke(event.shiftKey ? "find_previous" : "find_next").catch(() => {});
        } else if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          closeFindBar();
        }
      }}
    />
    <button id="find-prev-btn" class="icon-btn" type="button" aria-label={t("prevMatch", lang)} title={t("prevMatch", lang)} onclick={() => invoke("find_previous").catch(() => {})}>
      <Icon name="chevronUp" />
    </button>
    <button id="find-next-btn" class="icon-btn" type="button" aria-label={t("nextMatch", lang)} title={t("nextMatch", lang)} onclick={() => invoke("find_next").catch(() => {})}>
      <Icon name="chevronDown" />
    </button>
    <button
      id="find-pos-btn"
      class="icon-btn"
      type="button"
      aria-label={findBarPosition === "bottom" ? t("moveFindBarTop", lang) : t("moveFindBarBottom", lang)}
      title={findBarPosition === "bottom" ? t("moveFindBarTop", lang) : t("moveFindBarBottom", lang)}
      onclick={() => updateSetting({ find_bar_position: findBarPosition === "bottom" ? "top" : "bottom" })}
    >
      <Icon name={findBarPosition === "bottom" ? "dockTop" : "dockBottom"} />
    </button>
    <button id="find-close-btn" class="icon-btn" type="button" aria-label={t("close", lang)} title={t("close", lang)} onclick={closeFindBar}>
      <Icon name="close" />
    </button>
  </div>
  {/if}

  <NewTab
    visible={isNewTab}
    {incognito}
    zoom={pageZoom}
    {tabs}
    {library}
    suggestionsEnabled={settings.newtab_suggestions_enabled}
    shortcutsMode={settings.new_tab_shortcuts_mode}
    shortcutsLimit={settings.new_tab_shortcuts_limit}
    {lang}
    bind:this={newTabRef}
    onOpenUrl={openUrl}
    onLibraryUpdate={applyLibraryState}
    onUpdateSetting={updateSetting}
  />

  {#if isLibrary}
  <section
    id="library-panel"
    class="library-panel"
    aria-label={t("historyAndBookmarks", lang)}
    style:zoom={isZoomModified(pageZoom) ? pageZoom : undefined}
    transition:popover={{ y: 10, startScale: 0.96, duration: 220 }}
    onintrostart={(e) => unpinForIntro(e.currentTarget)}
    onoutrostart={(e) => pinForOutro(e.currentTarget)}
  >
    <div class="library-header">
      <div class="library-tabs" role="tablist" aria-label="Library sections">
        <button
          id="library-tab-bookmarks"
          class={["library-tab", activeLibraryTab === "bookmarks" && "active"]}
          type="button"
          role="tab"
          aria-selected={activeLibraryTab === "bookmarks"}
          onclick={() => invoke("navigate", { url: INTERNAL_BOOKMARKS }).catch(() => {})}
        >{t("bookmarks", lang)}</button>
        <button
          id="library-tab-history"
          class={["library-tab", activeLibraryTab === "history" && "active"]}
          type="button"
          role="tab"
          aria-selected={activeLibraryTab === "history"}
          onclick={() => invoke("navigate", { url: INTERNAL_HISTORY }).catch(() => {})}
        >{t("history", lang)}</button>
      </div>
      <div class="library-header-actions">
        <input id="library-search" class="library-search" type="search" placeholder={t("searchPlaceholder", lang)} spellcheck="false" aria-label={t("filterLibrary", lang)} bind:value={librarySearch} />
        {#if activeLibraryTab !== "bookmarks" && library.history.length > 0}
        <button
          id="history-clear-today-btn"
          class="text-btn"
          type="button"
          transition:fade={{ duration: motionDuration(140) }}
          onclick={() => invoke("history_clear_today").then(applyLibraryState).catch(() => {})}
        >{t("clearToday", lang)}</button>
        <button
          id="history-clear-btn"
          class="text-btn"
          type="button"
          transition:fade={{ duration: motionDuration(140) }}
          onclick={() => invoke("history_clear").then(applyLibraryState).catch(() => {})}
        >{t("clearAll", lang)}</button>
        {/if}
      </div>
    </div>

    <div id="library-list" class="library-list" role="list">
      {#if filteredLibrary.length === 0}
        <p id="library-empty" class="library-empty" in:fade={{ duration: motionDuration(140) }}>
          {librarySearch.trim() ? t("noMatchingEntries", lang) : activeLibraryTab === "bookmarks" ? t("noBookmarks", lang) : t("noHistory", lang)}
        </p>
      {:else}
        {#each filteredLibrary as entry (entry.url)}
          <div
            class="library-row"
            role="button"
            tabindex="0"
            title={entry.url}
            onclick={(event) => openUrl(entry.url, event.ctrlKey || event.metaKey)}
            onkeydown={(event) => {
              if (event.key === "Enter" || event.key === " ") {
                event.preventDefault();
                openUrl(entry.url, event.ctrlKey || event.metaKey);
              }
            }}
          >
            <div class="entry-text">
              <span class="entry-title">{entryTitle(entry)}</span>
              <span class="entry-url">{entry.url}</span>
            </div>
            <div class="row-actions">
              <button
                class="icon-btn row-action-btn"
                type="button"
                title={t("openInNewTab", lang)}
                aria-label={t("openInNewTab", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  openUrl(entry.url, true);
                }}
              >
                <Icon name="external" />
              </button>
              <button
                class="icon-btn row-action-btn"
                type="button"
                title={activeLibraryTab === "bookmarks" ? t("removeBookmark", lang) : t("deleteFromHistory", lang)}
                aria-label={activeLibraryTab === "bookmarks" ? t("removeBookmark", lang) : t("deleteFromHistory", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  invoke(activeLibraryTab === "bookmarks" ? "bookmark_remove" : "history_delete", { url: entry.url }).catch(() => {});
                }}
              >
                <Icon name="close" />
              </button>
            </div>
          </div>
        {/each}
      {/if}
    </div>
  </section>
  {/if}

  {#if isDownloads}
  <section
    id="downloads-panel"
    class="library-panel"
    aria-label={t("downloads", lang)}
    style:zoom={isZoomModified(pageZoom) ? pageZoom : undefined}
    transition:popover={{ y: 10, startScale: 0.96, duration: 220 }}
    onintrostart={(e) => unpinForIntro(e.currentTarget)}
    onoutrostart={(e) => pinForOutro(e.currentTarget)}
  >
    <div class="library-header">
      <span class="settings-title">{t("downloads", lang)}</span>
      <div class="library-header-actions">
        {#if hasFinishedDownloads}
          <button id="downloads-clear-btn" class="text-btn" type="button" transition:fade={{ duration: motionDuration(140) }} onclick={() => invoke("downloads_clear_finished").catch(() => {})}>{t("clearFinished", lang)}</button>
        {/if}
        <button id="downloads-open-btn" class="text-btn" type="button" onclick={() => invoke("downloads_open_dir").catch(() => {})}>{t("openFolder", lang)}</button>
      </div>
    </div>
    <div id="downloads-list" class="library-list" role="list">
      {#if downloads.length === 0}
        <p id="downloads-empty" class="library-empty" in:fade={{ duration: motionDuration(140) }}>{t("noDownloads", lang)}</p>
      {:else}
        {#each downloads as dl (dl.id)}
          <div
            class="library-row"
            role="listitem"
            animate:flip={{ duration: motionDuration(180), easing: easeOutExpo }}
            transition:popover={{ y: -4, startScale: 0.98, duration: 160 }}
          >
            <div class="entry-text">
              <span class="entry-title">{dl.filename}</span>
              <span class="entry-url">{downloadStatusLabel(dl)}</span>
              {#if dl.status === "downloading"}
                <div class="download-progress">
                  <div class="download-progress-fill" style:transform={`scaleX(${Math.max(0, Math.min(1, dl.progress || 0))})`}></div>
                </div>
              {/if}
            </div>
            <div class="row-actions">
              {#if dl.status === "downloading"}
                <button class="text-btn" type="button" onclick={() => invoke("download_cancel", { id: dl.id }).catch(() => {})}>{t("cancel", lang)}</button>
              {:else}
                {#if dl.status === "done"}
                  <button class="text-btn" type="button" onclick={() => invoke("download_open", { id: dl.id }).catch(() => {})}>{t("openFile", lang)}</button>
                {/if}
                <button
                  class="icon-btn row-action-btn"
                  type="button"
                  title={t("showInFolder", lang)}
                  aria-label={t("showInFolder", lang)}
                  onclick={() => invoke("download_reveal", { id: dl.id }).catch(() => {})}
                >
                  <Icon name="folder" />
                </button>
              {/if}
            </div>
          </div>
        {/each}
      {/if}
    </div>
  </section>
  {/if}

  <SettingsModal
    visible={isSettings}
    {incognito}
    zoom={pageZoom}
    {settings}
    {filterStatus}
    {dataStatus}
    bind:this={settingsRef}
    onUpdateSetting={updateSetting}
    onHistoryCleared={applyLibraryState}
    onDataStatus={(msg) => dataStatusStore.set(msg)}
    onFilterStatus={(st) => filterStatusStore.set(st)}
    onCustomizeToolbar={() => setCustomizingToolbar(true)}
    onOpenIncognito={openIncognitoWindow}
  />


  <ContextMenu />
</div>
