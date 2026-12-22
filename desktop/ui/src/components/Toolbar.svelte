<script>
  import { onMount, tick, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import ChromeItem from "./ChromeItem.svelte";
  import WindowControls from "./WindowControls.svelte";
  import DownloadsPopup from "./DownloadsPopup.svelte";
  import { invoke, listen } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { fade } from "svelte/transition";
  import { motionDuration, popover } from "../lib/motion.js";
  import { closeContextMenu, openContextMenu } from "../lib/contextMenu.svelte.ts";
  import {
    CUSTOMIZE_OVERLAY_HEIGHT,
    DOWNLOADS_POPUP_OVERLAY_HEIGHT,
    HISTORY_POPUP_OVERLAY_HEIGHT,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    POPUP_GAP,
    POPUP_SHADOW_PAD,
    TOOLBAR_DRAG_MIME,
    buildChromeContextMenu,
    buildLayoutEntries,
    chromeItemMeta,
    clearTbDrag,
    entryTitle,
    hiddenChromeKeys,
    isChromeDrag,
    matchesHistoryQuery,
    moveChromeItem,
    removeChromeItem,
    resolveChromeTarget,
    resolveToolbarBottom,
    tbDrag,
  } from "../lib/utils.js";

  const NATIVE_CLOSE_GUARD_MS = 180;
  const HISTORY_POPUP_WIDTH = 300;
  const DOWNLOADS_POPUP_WIDTH = 320;

  let {
    nav = { url: "", loading: false, can_go_back: false, can_go_forward: false, zoom: 1 },
    tabs = [],
    history = [],
    bookmarks = [],
    downloads = [],
    settings = {
      tab_position: "top",
      adblock_enabled: true,
      address_suggestions_mode: "full",
      downloads_button_mode: "always",
      history_open_mode: "tab",
      theme: "dark",
    },
    activeInternalPage = "",
    activeTabId = null,
    windowControlsMode = "full",
    lang = "en",
    tabBarLayout = ["tabs", "new-tab"],
    tabBarRightLayout = [],
    toolbarLayout = [],
    customizing = false,
    onOpenUrl = () => {},
    onOpenInternal = () => {},
    onCreateNewTab = () => {},
    onNewFolder = () => {},
    onToggleTabPosition = () => {},
    onToggleAdblock = () => {},
    onToggleBookmark = () => {},
    onZoomStep = () => {},
    onResetZoom = () => {},
    onZoomPopupChange = () => {},
    onSuggestionsState = () => {},
    onCustomizeStart = () => {},
    onCustomizeDone = () => {},
    onUpdateLayouts = () => {},
    onUpdateSetting = () => {},
    onResetLayouts = () => {},
    onHistoryPopupChange = () => {},
    onHistoryPopupOutroEnd = () => {},
    onDownloadsPopupChange = () => {},
    onDownloadsPopupOutroEnd = () => {},
    onCustomizeOverlayHeight = () => {},
    onZoomPopupOutroEnd = () => {},
  } = $props();

  let toolbarEl = $state(null);
  let urlbarItemRef = $state(null);
  let historyPopupEl = $state(null);
  let historySearchEl = $state(null);
  let historyPopupOpen = $state(false);
  let historyPopupLeft = $state(8);
  let historyPopupTop = $state(0);
  let historyQuery = $state("");
  let downloadsPopupEl = $state(null);
  let downloadsPopupOpen = $state(false);
  let downloadsPopupLeft = $state(8);
  let downloadsPopupTop = $state(0);
  let nativeHistorySupported = $state(null);
  let nativeDownloadsSupported = $state(null);
  let nativeHistoryVisible = false;
  let nativeHistoryPending = false;
  let nativeHistoryGen = 0;
  let lastHistoryCloseAt = 0;
  let lastHistoryRect = null;
  let lastHistorySync = null;
  let nativeDownloadsVisible = false;
  let nativeDownloadsPending = false;
  let nativeDownloadsGen = 0;
  let lastDownloadsCloseAt = 0;
  let lastDownloadsRect = null;
  let lastDownloadsSync = null;
  let customizeBarEl = $state(null);
  let dragFromIndex = $state(null);
  let dragPaletteKey = $state(null);
  let dropIndex = $state(null);
  let dropSide = $state("before");
  let dropAtEnd = $state(false);
  let paletteDragOver = $state(false);

  let isLeft = $derived(settings.tab_position === "left");
  let theme = $derived(settings.theme === "light" ? "light" : "dark");
  let isEmpty = $derived(toolbarLayout.length === 0);
  let isCollapsed = $derived(!isLeft && !customizing && isEmpty);
  let downloadsAutoHidden = $derived(settings.downloads_button_mode === "auto" && downloads.length === 0);
  let displayLayout = $derived(
    isLeft && !customizing && !toolbarLayout.includes("urlbar")
      ? ["urlbar", ...toolbarLayout]
      : toolbarLayout
  );
  let layoutEntries = $derived(buildLayoutEntries(displayLayout));
  let hiddenKeys = $derived(hiddenChromeKeys(tabBarLayout, tabBarRightLayout, toolbarLayout));
  let historyPopupItems = $derived.by(() => {
    if (!historyPopupOpen || nativeHistorySupported !== false) return [];
    const q = historyQuery.trim().toLowerCase();
    const list = q
      ? history.filter((entry) => matchesHistoryQuery(entry, q))
      : history;
    return list.slice(0, 25);
  });
  const tr = (key) => t(key, lang);
  let chromeItemProps = $derived({
    nav,
    tabs,
    history,
    bookmarks,
    downloads,
    settings,
    activeInternalPage,
    activeTabId,
    lang,
    customizing,
    historyPopupOpen,
    downloadsPopupOpen,
    onOpenUrl,
    onOpenInternal,
    onCreateNewTab,
    onNewFolder,
    onToggleTabPosition,
    onToggleAdblock,
    onToggleBookmark,
    onZoomStep,
    onResetZoom,
    onZoomPopupChange,
    onZoomPopupOutroEnd,
    onSuggestionsState,
    onToggleHistoryPopup: toggleHistoryPopup,
    onToggleDownloadsPopup: toggleDownloadsPopup,
  });

  function formatBytes(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
    if (bytes < 1024) return `${Math.round(bytes)} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  function downloadStatusLine(dl) {
    if (dl.status === "downloading") {
      const pct = `${Math.round(Math.max(0, Math.min(1, dl.progress || 0)) * 100)}%`;
      if (dl.total > 0) return `${pct} · ${formatBytes(dl.received)} / ${formatBytes(dl.total)}`;
      if (dl.received > 0) return `${pct} · ${formatBytes(dl.received)}`;
      return pct;
    }
    const base =
      dl.status === "done"
        ? t("dlDone", lang)
        : dl.status === "canceled"
          ? t("dlCanceled", lang)
          : dl.status === "failed"
            ? t("dlFailed", lang)
            : dl.status;
    if (dl.status === "done" && dl.total > 0) return `${base} · ${formatBytes(dl.total)}`;
    return base;
  }

  function buildNativeDownloadItems() {
    return downloads.slice(0, 8).map((dl) => ({
      id: dl.id,
      filename: dl.filename || "",
      status: dl.status || "",
      status_label: downloadStatusLine(dl),
      progress: Math.round(Math.max(0, Math.min(1, dl.progress || 0)) * 100),
      has_path: Boolean(dl.path),
    }));
  }

  function buildNativeDownloadLabels() {
    return {
      title: t("downloads", lang),
      open_folder: t("openFolder", lang),
      empty: t("noDownloads", lang),
      show_all: t("showAllDownloads", lang),
      cancel: t("cancel", lang),
      open_file: t("openFile", lang),
      show_in_folder: t("showInFolder", lang),
    };
  }

  function buildNativeHistoryItems() {
    return history.map((entry) => ({
      title: entryTitle(entry),
      url: entry.url || "",
    }));
  }

  function buildNativeHistoryLabels() {
    return {
      search_placeholder: t("searchPlaceholder", lang),
      empty: t("noHistory", lang),
      no_matches: t("noMatchingEntries", lang),
      open_all: t("openFullHistory", lang),
    };
  }

  function measurePopupOverlay(el, maxOverlay) {
    if (!el) return maxOverlay;
    const h = el.offsetHeight || el.getBoundingClientRect().height;
    return Math.min(maxOverlay, Math.ceil(POPUP_GAP + h + POPUP_SHADOW_PAD));
  }

  function hideNativeHistoryPopup() {
    const shouldHide = nativeHistoryVisible || nativeHistoryPending;
    nativeHistoryGen += 1;
    nativeHistoryPending = false;
    nativeHistoryVisible = false;
    if (shouldHide) {
      invoke("hide_history_popup").catch(() => {});
    }
  }

  function hideNativeDownloadsPopup() {
    const shouldHide = nativeDownloadsVisible || nativeDownloadsPending;
    nativeDownloadsGen += 1;
    nativeDownloadsPending = false;
    nativeDownloadsVisible = false;
    if (shouldHide) {
      invoke("hide_downloads_popup").catch(() => {});
    }
  }

  function showNativeHistoryPopup() {
    if (nativeHistorySupported === false || !historyPopupOpen || customizing) return;
    const x = historyPopupLeft;
    const y = historyPopupTop;
    const gen = ++nativeHistoryGen;
    nativeHistoryPending = true;
    lastHistorySync = { history, theme, lang };
    invoke("show_history_popup", {
      items: buildNativeHistoryItems(),
      labels: buildNativeHistoryLabels(),
      x,
      y,
      width: HISTORY_POPUP_WIDTH,
      theme,
      popupGen: gen,
    })
      .then((ok) => {
        if (gen !== nativeHistoryGen) {
          if (ok && (!historyPopupOpen || customizing)) {
            invoke("hide_history_popup").catch(() => {});
          }
          return;
        }
        nativeHistoryPending = false;
        if (ok) {
          nativeHistorySupported = true;
          nativeHistoryVisible = true;
          onHistoryPopupChange(true, 0);
        } else {
          nativeHistorySupported = false;
          nativeHistoryVisible = false;
          if (historyPopupOpen) {
            onHistoryPopupChange(true, HISTORY_POPUP_OVERLAY_HEIGHT);
            tick().then(() => {
              if (historyPopupOpen) historySearchEl?.focus();
            });
          }
        }
      })
      .catch(() => {
        if (gen !== nativeHistoryGen) return;
        nativeHistoryPending = false;
        nativeHistorySupported = false;
        nativeHistoryVisible = false;
        if (historyPopupOpen) {
          onHistoryPopupChange(true, HISTORY_POPUP_OVERLAY_HEIGHT);
          tick().then(() => {
            if (historyPopupOpen) historySearchEl?.focus();
          });
        }
      });
  }

  function showNativeDownloadsPopup() {
    if (nativeDownloadsSupported === false || !downloadsPopupOpen || customizing) return;
    const x = downloadsPopupLeft;
    const y = downloadsPopupTop;
    const gen = ++nativeDownloadsGen;
    nativeDownloadsPending = true;
    lastDownloadsSync = { downloads, theme, lang };
    invoke("show_downloads_popup", {
      items: buildNativeDownloadItems(),
      labels: buildNativeDownloadLabels(),
      x,
      y,
      width: DOWNLOADS_POPUP_WIDTH,
      theme,
      popupGen: gen,
    })
      .then((ok) => {
        if (gen !== nativeDownloadsGen) {
          if (ok && (!downloadsPopupOpen || customizing)) {
            invoke("hide_downloads_popup").catch(() => {});
          }
          return;
        }
        nativeDownloadsPending = false;
        if (ok) {
          nativeDownloadsSupported = true;
          nativeDownloadsVisible = true;
          onDownloadsPopupChange(true, 0);
        } else {
          nativeDownloadsSupported = false;
          nativeDownloadsVisible = false;
          if (downloadsPopupOpen) {
            onDownloadsPopupChange(true, DOWNLOADS_POPUP_OVERLAY_HEIGHT);
          }
        }
      })
      .catch(() => {
        if (gen !== nativeDownloadsGen) return;
        nativeDownloadsPending = false;
        nativeDownloadsSupported = false;
        nativeDownloadsVisible = false;
        if (downloadsPopupOpen) {
          onDownloadsPopupChange(true, DOWNLOADS_POPUP_OVERLAY_HEIGHT);
        }
      });
  }

  function setHistoryPopupOpen(open) {
    if (historyPopupOpen === open) return;
    historyPopupOpen = open;
    if (open) {
      if (nativeHistorySupported !== false) {
        onHistoryPopupChange(true, 0);
        showNativeHistoryPopup();
      } else {
        onHistoryPopupChange(true, HISTORY_POPUP_OVERLAY_HEIGHT);
      }
    } else {
      lastHistoryRect = null;
      lastHistorySync = null;
      if (nativeHistorySupported !== false) {
        hideNativeHistoryPopup();
        onHistoryPopupChange(false, 0);
      } else {
        onHistoryPopupChange(false, 0);
      }
    }
  }

  function setDownloadsPopupOpen(open) {
    if (downloadsPopupOpen === open) return;
    downloadsPopupOpen = open;
    if (open) {
      if (nativeDownloadsSupported !== false) {
        onDownloadsPopupChange(true, 0);
        showNativeDownloadsPopup();
      } else {
        onDownloadsPopupChange(true, DOWNLOADS_POPUP_OVERLAY_HEIGHT);
      }
    } else {
      lastDownloadsRect = null;
      lastDownloadsSync = null;
      if (nativeDownloadsSupported !== false) {
        hideNativeDownloadsPopup();
        onDownloadsPopupChange(false, 0);
      } else {
        onDownloadsPopupChange(false, 0);
      }
    }
  }

  function resolvePopupTop() {
    return resolveToolbarBottom() + POPUP_GAP;
  }

  function resolvePopupLeft(rect, width) {
    const minLeft = isLeft ? 236 : 8;
    const maxLeft = Math.max(minLeft, window.innerWidth - (width + 8));
    const rawLeft = rect ? rect.right - width : maxLeft;
    return Math.round(Math.max(minLeft, Math.min(rawLeft, maxLeft)));
  }

  export async function toggleHistoryPopup(rect = null) {
    if (historyPopupOpen) {
      setHistoryPopupOpen(false);
      return;
    }
    if (Date.now() - lastHistoryCloseAt < NATIVE_CLOSE_GUARD_MS) {
      return;
    }
    setDownloadsPopupOpen(false);
    urlbarItemRef?.hideSuggestions();
    urlbarItemRef?.closeZoomPopup();
    closeContextMenu();
    lastHistoryRect = rect;
    historyPopupLeft = resolvePopupLeft(rect, HISTORY_POPUP_WIDTH);
    historyPopupTop = resolvePopupTop();
    historyQuery = "";
    setHistoryPopupOpen(true);
    if (nativeHistorySupported === false) {
      await tick();
      if (historyPopupOpen) {
        historySearchEl?.focus();
      }
    }
  }

  export function toggleDownloadsPopup(rect = null) {
    if (downloadsPopupOpen) {
      setDownloadsPopupOpen(false);
      return;
    }
    if (Date.now() - lastDownloadsCloseAt < NATIVE_CLOSE_GUARD_MS) {
      return;
    }
    setHistoryPopupOpen(false);
    urlbarItemRef?.hideSuggestions();
    urlbarItemRef?.closeZoomPopup();
    closeContextMenu();
    lastDownloadsRect = rect;
    downloadsPopupLeft = resolvePopupLeft(rect, DOWNLOADS_POPUP_WIDTH);
    downloadsPopupTop = resolvePopupTop();
    setDownloadsPopupOpen(true);
  }

  function clearDragState() {
    dragFromIndex = null;
    dragPaletteKey = null;
    dropIndex = null;
    dropSide = "before";
    dropAtEnd = false;
    paletteDragOver = false;
  }

  function removeItemAt(index) {
    const next = removeChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, "toolbar", index);
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function appendPaletteKey(key) {
    const next = moveChromeItem(
      tabBarLayout,
      tabBarRightLayout,
      toolbarLayout,
      { kind: "palette", zone: null, index: null, key },
      "toolbar",
      toolbarLayout.length
    );
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function startItemDrag(index, key, event) {
    if (!customizing) {
      event.preventDefault();
      return;
    }
    dragFromIndex = index;
    dragPaletteKey = null;
    tbDrag.kind = "item";
    tbDrag.zone = "toolbar";
    tbDrag.index = index;
    tbDrag.key = key;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(TOOLBAR_DRAG_MIME, `toolbar:${index}`);
    }
  }

  function startPaletteDrag(key, event) {
    if (!customizing) {
      event.preventDefault();
      return;
    }
    dragPaletteKey = key;
    dragFromIndex = null;
    tbDrag.kind = "palette";
    tbDrag.zone = null;
    tbDrag.index = null;
    tbDrag.key = key;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "copyMove";
      event.dataTransfer.setData(TOOLBAR_DRAG_MIME, `palette:${key}`);
    }
  }

  function endAnyDrag() {
    clearDragState();
    clearTbDrag();
  }

  function onItemDragOver(index, event) {
    if (!customizing || !isChromeDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    dropAtEnd = false;
    dropIndex = index;
    dropSide = event.clientX < rect.left + rect.width / 2 ? "before" : "after";
  }

  function onItemDragLeave(index, event) {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    if (dropIndex === index) dropIndex = null;
  }

  function onItemDrop(index, event) {
    if (!customizing || !isChromeDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const toIndex = dropSide === "after" ? index + 1 : index;
    const drag = { ...tbDrag };
    clearDragState();
    clearTbDrag();
    const next = moveChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, drag, "toolbar", toIndex);
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function onToolbarDragOver(event) {
    if (!customizing || !isChromeDrag(event)) return;
    event.preventDefault();
    dropIndex = null;
    dropAtEnd = true;
  }

  function onToolbarDragLeave(event) {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    dropAtEnd = false;
  }

  function onToolbarDrop(event) {
    if (!customizing || !isChromeDrag(event)) return;
    event.preventDefault();
    const drag = { ...tbDrag };
    clearDragState();
    clearTbDrag();
    const next = moveChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, drag, "toolbar", toolbarLayout.length);
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function onPaletteDragOver(event) {
    if (!customizing || tbDrag.kind !== "item") return;
    if (tbDrag.key === "tabs" || tbDrag.key === "urlbar") return;
    event.preventDefault();
    paletteDragOver = true;
  }

  function onPaletteDrop(event) {
    if (!customizing || tbDrag.kind !== "item") return;
    if (tbDrag.key === "tabs" || tbDrag.key === "urlbar") return;
    event.preventDefault();
    const zone = tbDrag.zone;
    const index = tbDrag.index;
    clearDragState();
    clearTbDrag();
    if (zone && index !== null) {
      const next = removeChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, zone, index);
      onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
    }
  }

  function handleToolbarContextMenu(event) {
    const el = event.target instanceof Element ? event.target : null;
    if (el?.closest("input, textarea, [contenteditable='true'], .window-controls, .zoom-popup, .suggestions, .history-popup, .downloads-popup")) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    urlbarItemRef?.hideSuggestions();
    urlbarItemRef?.closeZoomPopup();
    setHistoryPopupOpen(false);
    setDownloadsPopupOpen(false);
    const x = event.clientX;
    const y = Math.round((toolbarEl?.getBoundingClientRect().bottom ?? (isLeft ? 44 : 80)) - 2);
    let hitKey = null;
    let hitIndex = null;
    if (!customizing) {
      const hit = resolveChromeTarget(el, toolbarEl, toolbarLayout);
      if (hit) {
        hitKey = hit.key;
        hitIndex = hit.index;
      }
    } else {
      const itemEl = el?.closest(".tb-edit-item");
      if (itemEl) {
        hitKey = itemEl.getAttribute("data-tb-key");
        const rawIdx = Number(itemEl.getAttribute("data-tb-index"));
        hitIndex = Number.isFinite(rawIdx) ? rawIdx : null;
      }
    }
    const items = buildChromeContextMenu({
      key: hitKey,
      index: hitIndex,
      isEditing: customizing,
      settings,
      tr,
      onCustomizeStart,
      onCustomizeDone,
      onRemove: removeItemAt,
      onReset: onResetLayouts,
      onUpdateSetting,
    });
    openContextMenu({ x, y }, items, { needsOverlay: true });
  }

  $effect(() => {
    if (!historyPopupOpen) return;
    const curTheme = theme;
    const curLang = lang;
    const curHist = history;
    if (nativeHistorySupported === true) {
      if (
        lastHistorySync &&
        lastHistorySync.history === curHist &&
        lastHistorySync.theme === curTheme &&
        lastHistorySync.lang === curLang
      ) {
        return;
      }
      untrack(() => {
        if (lastHistoryRect) historyPopupLeft = resolvePopupLeft(lastHistoryRect, HISTORY_POPUP_WIDTH);
        historyPopupTop = resolvePopupTop();
        showNativeHistoryPopup();
      });
      return;
    }
    if (nativeHistorySupported !== false) return;
    const _count = historyPopupItems.length;
    tick().then(() => {
      if (historyPopupOpen && historyPopupEl) {
        onHistoryPopupChange(true, measurePopupOverlay(historyPopupEl, HISTORY_POPUP_OVERLAY_HEIGHT));
      }
    });
  });

  $effect(() => {
    if (!downloadsPopupOpen) return;
    const curList = downloads;
    const curTheme = theme;
    const curLang = lang;
    if (nativeDownloadsSupported === true) {
      if (
        lastDownloadsSync &&
        lastDownloadsSync.downloads === curList &&
        lastDownloadsSync.theme === curTheme &&
        lastDownloadsSync.lang === curLang
      ) {
        return;
      }
      untrack(() => {
        if (lastDownloadsRect) downloadsPopupLeft = resolvePopupLeft(lastDownloadsRect, DOWNLOADS_POPUP_WIDTH);
        downloadsPopupTop = resolvePopupTop();
        showNativeDownloadsPopup();
      });
      return;
    }
    if (nativeDownloadsSupported !== false) return;
    tick().then(() => {
      if (downloadsPopupOpen && downloadsPopupEl) {
        onDownloadsPopupChange(true, measurePopupOverlay(downloadsPopupEl, DOWNLOADS_POPUP_OVERLAY_HEIGHT));
      }
    });
  });

  $effect(() => {
    if (customizing) {
      const _hiddenCount = hiddenKeys.length;
      untrack(() => {
        urlbarItemRef?.hideSuggestions();
        urlbarItemRef?.closeZoomPopup();
        setHistoryPopupOpen(false);
        setDownloadsPopupOpen(false);
        closeContextMenu();
      });
      tick().then(() => {
        if (customizing && customizeBarEl) {
          const rawH = customizeBarEl.offsetHeight || customizeBarEl.getBoundingClientRect().height;
          onCustomizeOverlayHeight(Math.min(CUSTOMIZE_OVERLAY_HEIGHT, Math.ceil(rawH + 16)));
        }
      });
    } else {
      untrack(() => {
        clearDragState();
        onCustomizeOverlayHeight(0);
      });
    }
  });

  onMount(() => {
    const unlisteners = [];
    const sub = (name, fn) => {
      listen(name, fn).then((un) => unlisteners.push(un)).catch(() => {});
    };

    sub("downloads-popup-action", ({ payload }) => {
      if (!payload) return;
      if (payload.action === "open_folder") {
        invoke("downloads_open_dir").catch(() => {});
      } else if (payload.action === "open" && typeof payload.id === "number") {
        invoke("download_open", { id: payload.id }).catch(() => {});
      } else if (payload.action === "reveal" && typeof payload.id === "number") {
        invoke("download_reveal", { id: payload.id }).catch(() => {});
      } else if (payload.action === "cancel" && typeof payload.id === "number") {
        invoke("download_cancel", { id: payload.id }).catch(() => {});
      } else if (payload.action === "show_all") {
        setDownloadsPopupOpen(false);
        onOpenInternal(INTERNAL_DOWNLOADS);
      }
    });

    sub("downloads-popup-closed", ({ payload }) => {
      if (typeof payload === "number" && payload !== nativeDownloadsGen) return;
      if (!nativeDownloadsVisible && !downloadsPopupOpen) return;
      if (nativeDownloadsVisible) lastDownloadsCloseAt = Date.now();
      nativeDownloadsVisible = false;
      nativeDownloadsPending = false;
      lastDownloadsRect = null;
      lastDownloadsSync = null;
      if (downloadsPopupOpen) {
        downloadsPopupOpen = false;
        onDownloadsPopupChange(false, 0);
      }
    });

    sub("history-popup-pick", ({ payload }) => {
      if (!payload?.url) return;
      setHistoryPopupOpen(false);
      onOpenUrl(payload.url, Boolean(payload.new_tab));
    });

    sub("history-popup-open-all", () => {
      setHistoryPopupOpen(false);
      onOpenInternal(INTERNAL_HISTORY);
    });

    sub("history-popup-closed", ({ payload }) => {
      if (typeof payload === "number" && payload !== nativeHistoryGen) return;
      if (!nativeHistoryVisible && !historyPopupOpen) return;
      if (nativeHistoryVisible) lastHistoryCloseAt = Date.now();
      nativeHistoryVisible = false;
      nativeHistoryPending = false;
      lastHistoryRect = null;
      lastHistorySync = null;
      if (historyPopupOpen) {
        historyPopupOpen = false;
        onHistoryPopupChange(false, 0);
      }
    });

    return () => {
      hideNativeHistoryPopup();
      hideNativeDownloadsPopup();
      for (const un of unlisteners) un();
    };
  });

  export function focus() {
    urlbarItemRef?.focus();
  }

  export function hideSuggestions() {
    urlbarItemRef?.hideSuggestions();
  }

  export function isSuggestionsOpen() {
    return Boolean(urlbarItemRef?.isSuggestionsOpen());
  }

  export function closeZoomPopup() {
    return Boolean(urlbarItemRef?.closeZoomPopup());
  }

  export function closeHistoryPopup() {
    if (!historyPopupOpen) return false;
    setHistoryPopupOpen(false);
    return true;
  }

  export function closeDownloadsPopup() {
    if (!downloadsPopupOpen) return false;
    setDownloadsPopupOpen(false);
    return true;
  }

  export function handleOutsideClick(target) {
    urlbarItemRef?.handleOutsideClick(target);
    if (
      nativeHistorySupported === false &&
      historyPopupOpen &&
      historyPopupEl &&
      !historyPopupEl.contains(target) &&
      !target?.closest?.("#library-btn")
    ) {
      setHistoryPopupOpen(false);
    }
    if (
      nativeDownloadsSupported === false &&
      downloadsPopupOpen &&
      downloadsPopupEl &&
      !downloadsPopupEl.contains(target) &&
      !target?.closest?.("#downloads-btn")
    ) {
      setDownloadsPopupOpen(false);
    }
  }
</script>

<header
  class={[
    "toolbar",
    customizing && "customizing",
    isCollapsed && "collapsed",
    customizing && isEmpty && "is-empty",
    customizing && dropAtEnd && "drop-end",
  ]}
  role="toolbar"
  tabindex="-1"
  aria-label={t("toolbarLayout", lang)}
  data-tauri-drag-region={isLeft && !customizing ? "" : undefined}
  bind:this={toolbarEl}
  oncontextmenu={handleToolbarContextMenu}
  ondragover={onToolbarDragOver}
  ondragleave={onToolbarDragLeave}
  ondrop={onToolbarDrop}
>
  {#if customizing}
    {#if isEmpty}
      <div class={["tb-empty-drop", dropAtEnd && "drag-over"]} role="presentation">
        {t("dropToolbarEmpty", lang)}
      </div>
    {:else}
      {#each layoutEntries as entry (entry.uid)}
        <div
          class={[
            "tb-edit-item",
            entry.key === "urlbar" && "is-urlbar",
            entry.key === "spacer" && "is-spacer",
            entry.key === "downloads" && downloadsAutoHidden && "tb-auto-hidden",
            dragFromIndex === entry.index && "dragging",
            dropIndex === entry.index && dropSide === "before" && "drop-before",
            dropIndex === entry.index && dropSide === "after" && "drop-after",
          ]}
          data-tb-key={entry.key}
          data-tb-index={entry.index}
          data-tb-zone="toolbar"
          title={entry.key === "downloads" && downloadsAutoHidden ? t("autoHiddenHint", lang) : undefined}
          role="listitem"
          draggable="true"
          ondragstart={(event) => startItemDrag(entry.index, entry.key, event)}
          ondragover={(event) => onItemDragOver(entry.index, event)}
          ondragleave={(event) => onItemDragLeave(entry.index, event)}
          ondrop={(event) => onItemDrop(entry.index, event)}
          ondragend={endAnyDrag}
        >
          {#if entry.key === "urlbar"}
            <ChromeItem
              bind:this={urlbarItemRef}
              itemKey="urlbar"
              zone="toolbar"
              {...chromeItemProps}
            />
          {:else}
            <ChromeItem
              itemKey={entry.key}
              zone="toolbar"
              {...chromeItemProps}
            />
          {/if}
          {#if entry.key !== "urlbar"}
            <button
              class="tb-remove-btn"
              type="button"
              tabindex="-1"
              title={t("removeFromToolbar", lang)}
              aria-label={`${t("removeFromToolbar", lang)}: ${chromeItemMeta(entry.key, tr).label}`}
              onclick={(event) => {
                event.stopPropagation();
                removeItemAt(entry.index);
              }}
            >
              <Icon name="close" />
            </button>
          {/if}
        </div>
      {/each}
    {/if}
  {:else if !isCollapsed}
    {#each layoutEntries as entry (entry.uid)}
      {#if entry.key === "urlbar"}
        <ChromeItem
          bind:this={urlbarItemRef}
          itemKey="urlbar"
          zone="toolbar"
          {...chromeItemProps}
        />
      {:else if !(entry.key === "downloads" && downloadsAutoHidden)}
        <ChromeItem
          itemKey={entry.key}
          zone="toolbar"
          {...chromeItemProps}
        />
      {/if}
    {/each}
  {/if}

  {#if isLeft}
    <WindowControls mode={windowControlsMode} {lang} />
  {/if}

  <div class="progress-track" aria-hidden="true">
    <div id="progress-bar" class={["progress-bar", nav.loading && "active"]}></div>
  </div>
</header>

{#if historyPopupOpen && !customizing && nativeHistorySupported === false}
  <div
    id="history-popup"
    class="history-popup"
    role="dialog"
    aria-label={t("history", lang)}
    style:left={`${historyPopupLeft}px`}
    style:top={`${historyPopupTop}px`}
    bind:this={historyPopupEl}
    transition:popover={{ y: -8, startScale: 0.95, duration: 180 }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
    onoutroend={() => { if (!historyPopupOpen) onHistoryPopupOutroEnd(); }}
  >
    <div class="history-popup-head">
      <input
        id="history-popup-search"
        class="history-popup-search"
        type="search"
        placeholder={t("searchPlaceholder", lang)}
        spellcheck="false"
        aria-label={t("filterLibrary", lang)}
        bind:this={historySearchEl}
        bind:value={historyQuery}
        onkeydown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            event.stopPropagation();
            setHistoryPopupOpen(false);
          }
        }}
      />
    </div>
    <div class="history-popup-list">
      {#if historyPopupItems.length === 0}
        <p class="history-popup-empty" in:fade={{ duration: motionDuration(140) }}>
          {historyQuery.trim() ? t("noMatchingEntries", lang) : t("noHistory", lang)}
        </p>
      {:else}
        {#each historyPopupItems as entry (entry.url)}
          <button
            class="history-popup-row"
            type="button"
            title={entry.url}
            onclick={(event) => {
              setHistoryPopupOpen(false);
              onOpenUrl(entry.url, event.ctrlKey || event.metaKey);
            }}
          >
            <span class="history-popup-title">{entryTitle(entry)}</span>
            <span class="history-popup-url">{entry.url}</span>
          </button>
        {/each}
      {/if}
    </div>
    <div class="history-popup-foot">
      <button
        id="history-popup-open-all"
        class="text-btn history-popup-all-btn"
        type="button"
        onclick={() => {
          setHistoryPopupOpen(false);
          onOpenInternal(INTERNAL_HISTORY);
        }}
      >{t("openFullHistory", lang)}</button>
    </div>
  </div>
{/if}

<DownloadsPopup
  open={downloadsPopupOpen && !customizing && nativeDownloadsSupported === false}
  {downloads}
  {lang}
  left={downloadsPopupLeft}
  top={downloadsPopupTop}
  bind:popupEl={downloadsPopupEl}
  onClose={() => setDownloadsPopupOpen(false)}
  onShowAll={() => {
    setDownloadsPopupOpen(false);
    onOpenInternal(INTERNAL_DOWNLOADS);
  }}
  onOutroEnd={() => {
    if (!downloadsPopupOpen) onDownloadsPopupOutroEnd();
  }}
/>

{#if customizing}
  <div
    id="toolbar-customize-bar"
    class="customize-bar"
    role="region"
    aria-label={t("customizeToolbar", lang)}
    bind:this={customizeBarEl}
    transition:popover={{ y: -8, startScale: 0.98, duration: 170 }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
  >
    <div
      class={["customize-palette", paletteDragOver && "drag-over"]}
      role="list"
      aria-label={t("availableItems", lang)}
      ondragover={onPaletteDragOver}
      ondragleave={(event) => {
        if (event.currentTarget.contains(event.relatedTarget)) return;
        paletteDragOver = false;
      }}
      ondrop={onPaletteDrop}
    >
      {#if hiddenKeys.length === 0}
        <span class="customize-hint">{t("dropToHide", lang)}</span>
      {:else}
        {#each hiddenKeys as key (key)}
          <button
            class={["customize-chip", dragPaletteKey === key && "dragging"]}
            type="button"
            draggable="true"
            title={t("addToToolbar", lang)}
            data-palette-key={key}
            ondragstart={(event) => startPaletteDrag(key, event)}
            ondragend={endAnyDrag}
            onclick={() => appendPaletteKey(key)}
          >
            <Icon name={chromeItemMeta(key, tr).icon} />
            <span>{chromeItemMeta(key, tr).label}</span>
          </button>
        {/each}
      {/if}
    </div>
    <div class="customize-actions">
      <button
        id="tb-reset-btn"
        class="text-btn"
        type="button"
        onclick={onResetLayouts}
      >{t("resetDefaults", lang)}</button>
      <button
        id="tb-done-btn"
        class="text-btn primary-btn"
        type="button"
        onclick={onCustomizeDone}
      >{t("done", lang)}</button>
    </div>
  </div>
{/if}
