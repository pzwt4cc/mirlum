<script>
  import { onMount, tick, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import WindowControls from "./WindowControls.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import {
    DEFAULT_TOOLBAR_LAYOUT,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    MAX_TOOLBAR_SPACERS,
    TOOLBAR_SINGLETON_KEYS,
    entryTitle,
    internalPageForUrl,
    isBlankUrl,
    isHttpUrl,
    sanitizeToolbarLayout,
  } from "../lib/utils.js";

  const DRAG_MIME = "application/x-mirlum-toolbar";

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
      toolbar_layout: DEFAULT_TOOLBAR_LAYOUT,
      downloads_button_mode: "always",
      history_open_mode: "tab",
    },
    activeInternalPage = "",
    activeTabId = null,
    windowControlsMode = "full",
    lang = "en",
    customizing = false,
    onOpenUrl = () => {},
    onOpenInternal = () => {},
    onNewFolder = () => {},
    onToggleTabPosition = () => {},
    onToggleAdblock = () => {},
    onToggleBookmark = () => {},
    onZoomStep = () => {},
    onResetZoom = () => {},
    onZoomPopupChange = () => {},
    onSuggestionsState = () => {},
    onToolbarMenuChange = () => {},
    onCustomizeStart = () => {},
    onCustomizeDone = () => {},
    onUpdateLayout = () => {},
    onUpdateSetting = () => {},
    onHistoryPopupChange = () => {},
  } = $props();

  let addressInputEl = $state(null);
  let addressWrapEl = $state(null);
  let zoomControlEl = $state(null);
  let suggestRef = $state(null);
  let toolbarEl = $state(null);
  let ctxMenuEl = $state(null);
  let historyPopupEl = $state(null);
  let historySearchEl = $state(null);
  let historyBtnEl = $state(null);
  let historyPopupOpen = $state(false);
  let historyPopupLeft = $state(8);
  let historyQuery = $state("");
  let inputValue = $state("");
  let focused = $state(false);
  let suggestOpen = $state(false);
  let zoomPopupOpen = $state(false);
  let zoomFlash = $state(false);
  let ctxMenu = $state(null);
  let dragFromIndex = $state(null);
  let dragPaletteKey = $state(null);
  let dropIndex = $state(null);
  let dropSide = $state("before");
  let paletteDragOver = $state(false);
  let prevTabId = null;
  let prevZoom = null;
  let flashTimer = null;

  let isInternal = $derived(internalPageForUrl(nav.url) !== "" || isBlankUrl(nav.url));
  let zoomPercent = $derived(Math.round((nav.zoom ?? 1) * 100));
  let zoomChanged = $derived(Math.abs((nav.zoom ?? 1) - 1) > 0.005);
  let showZoomBadge = $derived(zoomChanged || zoomFlash || zoomPopupOpen);
  let canBookmark = $derived(isHttpUrl(nav.url));
  let bookmarked = $derived(canBookmark && bookmarks.some((b) => b.url === nav.url));
  let activeDownloads = $derived(downloads.filter((d) => d.status === "downloading"));
  let hasActiveDownload = $derived(activeDownloads.length > 0);
  let activeDownloadProgress = $derived.by(() => {
    if (activeDownloads.length === 0) return 0;
    const sum = activeDownloads.reduce((acc, d) => acc + Math.max(0, Math.min(1, d.progress || 0)), 0);
    return sum / activeDownloads.length;
  });
  let isLibrary = $derived(activeInternalPage === INTERNAL_HISTORY || activeInternalPage === "mirlum://bookmarks");
  let isSettings = $derived(activeInternalPage === INTERNAL_SETTINGS);
  let isDownloads = $derived(activeInternalPage === INTERNAL_DOWNLOADS);
  let isLeft = $derived(settings.tab_position === "left");
  let downloadsAutoHidden = $derived(settings.downloads_button_mode === "auto" && downloads.length === 0);
  let historyPopupItems = $derived.by(() => {
    const q = historyQuery.trim().toLowerCase();
    const list = q
      ? history.filter(
          (entry) =>
            (entry.title || "").toLowerCase().includes(q) ||
            (entry.url || "").toLowerCase().includes(q)
        )
      : history;
    return list.slice(0, 25);
  });

  let layout = $derived(sanitizeToolbarLayout(settings.toolbar_layout));
  let layoutEntries = $derived.by(() => {
    let spacerCount = 0;
    return layout.map((key, index) => ({
      key,
      index,
      uid: key === "spacer" ? `spacer-${spacerCount++}` : key,
    }));
  });
  let spacerCount = $derived(layout.filter((k) => k === "spacer").length);
  let hiddenKeys = $derived.by(() => {
    const present = new Set(layout);
    const items = TOOLBAR_SINGLETON_KEYS.filter((k) => k !== "urlbar" && !present.has(k));
    if (spacerCount < MAX_TOOLBAR_SPACERS) items.push("spacer");
    return items;
  });

  function clearFlashTimer() {
    if (flashTimer !== null) {
      clearTimeout(flashTimer);
      flashTimer = null;
    }
  }

  function setZoomPopupOpen(open) {
    if (zoomPopupOpen === open) return;
    zoomPopupOpen = open;
    onZoomPopupChange(open);
  }

  const BTN_TO_KEY = {
    "back-btn": "back",
    "forward-btn": "forward",
    "reload-btn": "reload",
    "new-folder-btn": "new-folder",
    "tab-position-btn": "tab-position",
    "adblock-btn": "adblock",
    "bookmark-btn": "bookmark",
    "downloads-btn": "downloads",
    "library-btn": "history",
    "settings-btn": "settings",
  };

  function resolveNormalTarget(el) {
    const btn = el?.closest("button");
    if (btn && BTN_TO_KEY[btn.id]) {
      const key = BTN_TO_KEY[btn.id];
      const idx = layout.indexOf(key);
      if (idx >= 0) return { key, index: idx };
    }
    const sp = el?.closest(".tb-spacer");
    if (sp && toolbarEl) {
      const all = Array.from(toolbarEl.querySelectorAll(".tb-spacer"));
      const nth = all.indexOf(sp);
      if (nth >= 0) {
        let seen = 0;
        for (let i = 0; i < layout.length; i++) {
          if (layout[i] === "spacer") {
            if (seen === nth) return { key: "spacer", index: i };
            seen += 1;
          }
        }
      }
    }
    return null;
  }

  function menuOverlayHeightFor(menu) {
    if (!menu) return 0;
    if (menu.kind === "item" && (menu.key === "downloads" || menu.key === "history")) {
      return 180;
    }
    if (menu.kind === "item" && menu.key !== "urlbar") {
      return 96;
    }
    return menu.customizing ? 96 : 56;
  }

  function setCtxMenu(next) {
    const height = menuOverlayHeightFor(next);
    if (Boolean(ctxMenu) !== Boolean(next) || menuOverlayHeightFor(ctxMenu) !== height) {
      onToolbarMenuChange(Boolean(next), height);
    }
    ctxMenu = next;
  }

  function setHistoryPopupOpen(open) {
    if (historyPopupOpen === open) return;
    historyPopupOpen = open;
    onHistoryPopupChange(open);
  }

  async function toggleHistoryPopup() {
    if (historyPopupOpen) {
      setHistoryPopupOpen(false);
      return;
    }
    hideSuggestions();
    setZoomPopupOpen(false);
    setCtxMenu(null);
    const rect = historyBtnEl?.getBoundingClientRect();
    const minLeft = isLeft ? 236 : 8;
    const rawLeft = rect ? rect.right - 300 : window.innerWidth - 308;
    historyPopupLeft = Math.max(minLeft, Math.min(rawLeft, window.innerWidth - 308));
    historyQuery = "";
    setHistoryPopupOpen(true);
    await tick();
    historySearchEl?.focus();
  }

  function clearDragState() {
    dragFromIndex = null;
    dragPaletteKey = null;
    dropIndex = null;
    dropSide = "before";
    paletteDragOver = false;
  }

  function itemMeta(key) {
    switch (key) {
      case "back":
        return { label: t("back", lang), icon: "chevronLeft" };
      case "forward":
        return { label: t("forward", lang), icon: "chevronRight" };
      case "reload":
        return { label: t("reload", lang), icon: "reload" };
      case "urlbar":
        return { label: t("tbUrlbar", lang), icon: "search" };
      case "new-folder":
        return { label: t("newFolder", lang), icon: "folderPlus" };
      case "tab-position":
        return { label: t("tbTabPosition", lang), icon: "sidebar" };
      case "adblock":
        return { label: t("tbAdblock", lang), icon: "shield" };
      case "bookmark":
        return { label: t("bookmark", lang), icon: "star" };
      case "downloads":
        return { label: t("downloads", lang), icon: "download" };
      case "history":
        return { label: t("history", lang), icon: "clock" };
      case "settings":
        return { label: t("settings", lang), icon: "settings" };
      case "spacer":
        return { label: t("tbSpacer", lang), icon: "arrowRight" };
      default:
        return { label: key, icon: "compass" };
    }
  }

  function commitLayout(next) {
    onUpdateLayout(sanitizeToolbarLayout(next));
  }

  function removeItemAt(index) {
    const key = layout[index];
    if (!key || key === "urlbar") return;
    const next = [...layout];
    next.splice(index, 1);
    commitLayout(next);
  }

  function appendPaletteKey(key) {
    if (key === "spacer") {
      if (spacerCount >= MAX_TOOLBAR_SPACERS) return;
      commitLayout([...layout, "spacer"]);
      return;
    }
    if (layout.includes(key)) return;
    commitLayout([...layout, key]);
  }

  function startItemDrag(index, event) {
    if (!customizing) {
      event.preventDefault();
      return;
    }
    dragFromIndex = index;
    dragPaletteKey = null;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(DRAG_MIME, `i:${index}`);
    }
  }

  function startPaletteDrag(key, event) {
    if (!customizing) {
      event.preventDefault();
      return;
    }
    dragPaletteKey = key;
    dragFromIndex = null;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "copyMove";
      event.dataTransfer.setData(DRAG_MIME, `p:${key}`);
    }
  }

  function isToolbarDrag(event) {
    if (dragFromIndex !== null || dragPaletteKey !== null) return true;
    const types = event.dataTransfer?.types;
    return Boolean(types && Array.from(types).includes(DRAG_MIME));
  }

  function onItemDragOver(index, event) {
    if (!customizing || !isToolbarDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    dropIndex = index;
    dropSide = event.clientX < rect.left + rect.width / 2 ? "before" : "after";
  }

  function onItemDrop(index, event) {
    if (!customizing || !isToolbarDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const side = dropSide;
    const from = dragFromIndex;
    const pKey = dragPaletteKey;
    clearDragState();

    if (from !== null) {
      const next = [...layout];
      const [moved] = next.splice(from, 1);
      if (!moved) return;
      let insertAt = side === "after" ? index + 1 : index;
      if (from < insertAt) insertAt -= 1;
      insertAt = Math.max(0, Math.min(next.length, insertAt));
      if (insertAt === from) return;
      next.splice(insertAt, 0, moved);
      commitLayout(next);
    } else if (pKey) {
      if (pKey === "spacer" && spacerCount >= MAX_TOOLBAR_SPACERS) return;
      if (pKey !== "spacer" && layout.includes(pKey)) return;
      const next = [...layout];
      const insertAt = Math.max(0, Math.min(next.length, side === "after" ? index + 1 : index));
      next.splice(insertAt, 0, pKey);
      commitLayout(next);
    }
  }

  function onPaletteDragOver(event) {
    if (!customizing || dragFromIndex === null) return;
    if (layout[dragFromIndex] === "urlbar") return;
    event.preventDefault();
    paletteDragOver = true;
  }

  function onPaletteDrop(event) {
    if (!customizing || dragFromIndex === null) return;
    event.preventDefault();
    const from = dragFromIndex;
    clearDragState();
    removeItemAt(from);
  }

  function handleToolbarContextMenu(event) {
    const el = event.target instanceof Element ? event.target : null;
    if (el?.closest("input, textarea, [contenteditable='true'], .window-controls, .zoom-popup, .suggestions, .history-popup")) {
      return;
    }
    event.preventDefault();
    hideSuggestions();
    closeZoomPopup();
    setHistoryPopupOpen(false);
    const x = Math.max(8, Math.min(event.clientX, window.innerWidth - 248));
    const y = isLeft ? 42 : 78;
    if (!customizing) {
      const hit = resolveNormalTarget(el);
      if (hit) {
        setCtxMenu({ x, y, kind: "item", key: hit.key, index: hit.index, customizing: false });
      } else {
        setCtxMenu({ x, y, kind: "empty", key: null, index: null, customizing: false });
      }
      return;
    }
    const itemEl = el?.closest(".tb-edit-item");
    if (itemEl) {
      const key = itemEl.getAttribute("data-tb-key");
      const index = Number(itemEl.getAttribute("data-tb-index"));
      setCtxMenu({
        x,
        y,
        kind: "item",
        key,
        index: Number.isFinite(index) ? index : null,
        customizing: true,
      });
    } else {
      setCtxMenu({ x, y, kind: "empty", key: null, index: null, customizing: true });
    }
  }

  $effect(() => {
    if (!focused) {
      inputValue = nav.url || "";
    }
  });

  $effect(() => {
    if (customizing) {
      untrack(() => {
        suggestRef?.hide();
        setZoomPopupOpen(false);
        setHistoryPopupOpen(false);
        setCtxMenu(null);
      });
    } else {
      untrack(() => clearDragState());
    }
  });

  $effect(() => {
    const z = nav.zoom ?? 1;
    const tid = activeTabId;
    untrack(() => {
      if (prevTabId !== tid) {
        clearFlashTimer();
        zoomFlash = false;
        setZoomPopupOpen(false);
        prevTabId = tid;
        prevZoom = z;
        return;
      }
      if (prevZoom !== null && Math.abs(z - prevZoom) > 0.001) {
        prevZoom = z;
        zoomFlash = true;
        clearFlashTimer();
        flashTimer = setTimeout(() => {
          flashTimer = null;
          zoomFlash = false;
        }, 1000);
      } else {
        prevZoom = z;
      }
    });
  });

  onMount(() => () => clearFlashTimer());

  export function focus() {
    addressInputEl?.focus();
    addressInputEl?.select();
    suggestRef?.refresh(addressInputEl?.value ?? inputValue);
  }

  export function hideSuggestions() {
    suggestRef?.hide();
  }

  export function isSuggestionsOpen() {
    return Boolean(suggestRef?.isOpen());
  }

  export function closeZoomPopup() {
    if (!zoomPopupOpen) return false;
    setZoomPopupOpen(false);
    return true;
  }

  export function closeContextMenu() {
    if (!ctxMenu) return false;
    setCtxMenu(null);
    return true;
  }

  export function closeHistoryPopup() {
    if (!historyPopupOpen) return false;
    setHistoryPopupOpen(false);
    return true;
  }

  export function handleOutsideClick(target) {
    if (suggestRef?.isOpen() && addressWrapEl && !addressWrapEl.contains(target)) {
      suggestRef.hide();
    }
    if (zoomPopupOpen && zoomControlEl && !zoomControlEl.contains(target)) {
      setZoomPopupOpen(false);
    }
    if (ctxMenu && ctxMenuEl && !ctxMenuEl.contains(target)) {
      setCtxMenu(null);
    }
    if (
      historyPopupOpen &&
      historyPopupEl &&
      !historyPopupEl.contains(target) &&
      (!historyBtnEl || !historyBtnEl.contains(target))
    ) {
      setHistoryPopupOpen(false);
    }
  }

  function handlePick(item, inNewTab) {
    addressInputEl?.blur();
    if (item.kind === "tab") {
      invoke("tab_switch", { id: item.tabId }).catch(() => {});
      return;
    }
    onOpenUrl(item.url, inNewTab);
  }
</script>

{#snippet renderItem(key)}
  {#if key === "back"}
    <button id="back-btn" class="icon-btn" type="button" aria-label={t("back", lang)} title={t("back", lang)} disabled={isInternal || !nav.can_go_back} onclick={() => invoke("go_back").catch(() => {})}>
      <Icon name="chevronLeft" />
    </button>
  {:else if key === "forward"}
    <button id="forward-btn" class="icon-btn" type="button" aria-label={t("forward", lang)} title={t("forward", lang)} disabled={isInternal || !nav.can_go_forward} onclick={() => invoke("go_forward").catch(() => {})}>
      <Icon name="chevronRight" />
    </button>
  {:else if key === "reload"}
    <button
      id="reload-btn"
      class="icon-btn"
      type="button"
      aria-label={nav.loading ? t("stopLoading", lang) : t("reload", lang)}
      title={nav.loading ? t("stop", lang) : t("reload", lang)}
      disabled={isInternal || !(nav.url || "").length}
      onclick={() => {
        if (nav.loading) invoke("stop_loading").catch(() => {});
        else invoke("reload").catch(() => {});
      }}
    >
      <Icon name={nav.loading ? "close" : "reload"} />
    </button>
  {:else if key === "urlbar"}
    <form
      id="address-form"
      class="address-form"
      autocomplete="off"
      onsubmit={(event) => {
        event.preventDefault();
        const val = inputValue.trim();
        if (!val) return;
        suggestRef?.hide();
        addressInputEl?.blur();
        onOpenUrl(val, false);
      }}
    >
      <div class="address-wrap" bind:this={addressWrapEl}>
        <span class="address-icon" aria-hidden="true">
          <Icon name="search" />
        </span>
        <input
          id="address-input"
          class={["address-input", showZoomBadge && "has-zoom"]}
          type="text"
          placeholder={t("addressPlaceholder", lang)}
          spellcheck="false"
          role="combobox"
          aria-label={t("address", lang)}
          aria-autocomplete="list"
          aria-controls="suggestions"
          aria-expanded={suggestOpen}
          bind:this={addressInputEl}
          bind:value={inputValue}
          onfocus={() => {
            focused = true;
            suggestRef?.refresh(inputValue);
          }}
          oninput={() => suggestRef?.refresh(inputValue)}
          onkeydown={(event) => suggestRef?.handleKeydown(event)}
          onblur={() => {
            focused = false;
            suggestRef?.hide();
            inputValue = nav.url || "";
          }}
        />
        {#if showZoomBadge && !customizing}
          <div class="zoom-control" bind:this={zoomControlEl}>
            <button
              id="zoom-badge"
              class={["zoom-badge", zoomPopupOpen && "active"]}
              type="button"
              title={t("pageZoomControls", lang)}
              aria-label={`${t("zoomControls", lang)} ${zoomPercent}%`}
              aria-expanded={zoomPopupOpen}
              onmousedown={(event) => event.preventDefault()}
              onclick={() => setZoomPopupOpen(!zoomPopupOpen)}
            >{zoomPercent}%</button>
            {#if zoomPopupOpen}
              <div id="zoom-popup" class="zoom-popup" role="dialog" aria-label={t("zoomControls", lang)}>
                <button
                  id="zoom-out-btn"
                  class="zoom-popup-btn"
                  type="button"
                  title={t("zoomOut", lang)}
                  aria-label={t("zoomOut", lang)}
                  onmousedown={(event) => event.preventDefault()}
                  onclick={() => onZoomStep(-1)}
                >&minus;</button>
                <button
                  id="zoom-reset-btn"
                  class="zoom-popup-value"
                  type="button"
                  title={t("resetZoom", lang)}
                  aria-label={`${t("resetZoom", lang)} (${zoomPercent}%)`}
                  onmousedown={(event) => event.preventDefault()}
                  onclick={() => onResetZoom()}
                >{zoomPercent}%</button>
                <button
                  id="zoom-in-btn"
                  class="zoom-popup-btn"
                  type="button"
                  title={t("zoomIn", lang)}
                  aria-label={t("zoomIn", lang)}
                  onmousedown={(event) => event.preventDefault()}
                  onclick={() => onZoomStep(1)}
                >+</button>
              </div>
            {/if}
          </div>
        {/if}
        <Suggestions
          id="suggestions"
          cardId="suggestions-card"
          {tabs}
          {history}
          enabled={!customizing}
          requireQuery={false}
          compact={settings.address_suggestions_mode === "compact"}
          isOverlay={true}
          {lang}
          bind:this={suggestRef}
          onStateChange={(st) => {
            suggestOpen = st.open;
            onSuggestionsState(st);
          }}
          onPick={handlePick}
        />
      </div>
    </form>
  {:else if key === "new-folder"}
    <button id="new-folder-btn" class="icon-btn" type="button" aria-label={t("newFolder", lang)} title={t("newFolder", lang)} onclick={onNewFolder}>
      <Icon name="folderPlus" />
    </button>
  {:else if key === "tab-position"}
    <button
      id="tab-position-btn"
      class={["icon-btn", isLeft && "active"]}
      type="button"
      aria-label={isLeft ? t("switchToTopTabs", lang) : t("switchToSidebarTabs", lang)}
      title={isLeft ? t("topTabs", lang) : t("sidebarTabs", lang)}
      aria-pressed={isLeft}
      onclick={onToggleTabPosition}
    >
      <Icon name="sidebar" />
    </button>
  {:else if key === "adblock"}
    <button
      id="adblock-btn"
      class={["icon-btn", settings.adblock_enabled && "active"]}
      type="button"
      aria-label={t("toggleAdblocker", lang)}
      title={settings.adblock_enabled ? t("adblockerOn", lang) : t("adblockerOff", lang)}
      aria-pressed={settings.adblock_enabled}
      onclick={onToggleAdblock}
    >
      <Icon name="shield" />
    </button>
  {:else if key === "bookmark"}
    <button
      id="bookmark-btn"
      class={["icon-btn", bookmarked && "active"]}
      type="button"
      aria-label={t("toggleBookmark", lang)}
      title={bookmarked ? t("removeBookmark", lang) : t("bookmark", lang)}
      aria-pressed={bookmarked}
      disabled={!canBookmark}
      onclick={onToggleBookmark}
    >
      <Icon name="star" />
    </button>
  {:else if key === "downloads"}
    <button
      id="downloads-btn"
      class={["icon-btn", isDownloads && "active", hasActiveDownload && "has-badge"]}
      type="button"
      aria-label={t("downloads", lang)}
      title={t("downloads", lang)}
      aria-expanded={isDownloads}
      aria-controls="downloads-panel"
      onclick={() => onOpenInternal(INTERNAL_DOWNLOADS)}
    >
      <Icon name="download" />
      {#if hasActiveDownload}
        <span class="downloads-btn-progress" aria-hidden="true">
          <span class="downloads-btn-progress-fill" style:transform={`scaleX(${Math.max(0.08, activeDownloadProgress)})`}></span>
        </span>
      {/if}
    </button>
  {:else if key === "history"}
    <button
      id="library-btn"
      class={["icon-btn", (isLibrary || historyPopupOpen) && "active"]}
      type="button"
      aria-label={t("historyAndBookmarks", lang)}
      title={t("historyAndBookmarks", lang)}
      aria-expanded={settings.history_open_mode === "popup" ? historyPopupOpen : isLibrary}
      aria-controls={settings.history_open_mode === "popup" ? "history-popup" : "library-panel"}
      bind:this={historyBtnEl}
      onclick={() => {
        if (settings.history_open_mode === "popup") toggleHistoryPopup();
        else onOpenInternal(INTERNAL_HISTORY);
      }}
    >
      <Icon name="clock" />
    </button>
  {:else if key === "settings"}
    <button
      id="settings-btn"
      class={["icon-btn", isSettings && "active"]}
      type="button"
      aria-label={t("settings", lang)}
      title={t("settings", lang)}
      aria-expanded={isSettings}
      aria-controls="settings-panel"
      onclick={() => onOpenInternal(INTERNAL_SETTINGS)}
    >
      <Icon name="settings" />
    </button>
  {:else if key === "spacer"}
    <div class={["tb-spacer", customizing && "tb-spacer-edit"]} title={customizing ? t("tbSpacer", lang) : undefined} aria-hidden="true"></div>
  {/if}
{/snippet}

<header
  class={["toolbar", customizing && "customizing"]}
  role="toolbar"
  tabindex="-1"
  aria-label={t("toolbarLayout", lang)}
  data-tauri-drag-region={isLeft && !customizing ? "" : undefined}
  bind:this={toolbarEl}
  oncontextmenu={handleToolbarContextMenu}
>
  {#if customizing}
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
        title={entry.key === "downloads" && downloadsAutoHidden ? t("autoHiddenHint", lang) : undefined}
        role="listitem"
        draggable="true"
        ondragstart={(event) => startItemDrag(entry.index, event)}
        ondragover={(event) => onItemDragOver(entry.index, event)}
        ondrop={(event) => onItemDrop(entry.index, event)}
        ondragend={clearDragState}
      >
        {@render renderItem(entry.key)}
        {#if entry.key !== "urlbar"}
          <button
            class="tb-remove-btn"
            type="button"
            tabindex="-1"
            title={t("removeFromToolbar", lang)}
            aria-label={`${t("removeFromToolbar", lang)}: ${itemMeta(entry.key).label}`}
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
  {:else}
    {#each layoutEntries as entry (entry.uid)}
      {#if !(entry.key === "downloads" && downloadsAutoHidden)}
        {@render renderItem(entry.key)}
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

{#if ctxMenu}
  <div
    id="toolbar-ctx-menu"
    class="popover-menu"
    role="menu"
    style:left={`${ctxMenu.x}px`}
    style:top={`${ctxMenu.y}px`}
    bind:this={ctxMenuEl}
  >
    {#if ctxMenu.kind === "item" && ctxMenu.key !== "urlbar"}
      <button
        id="toolbar-ctx-remove"
        class="ctx-item"
        type="button"
        role="menuitem"
        onclick={() => {
          const idx = ctxMenu.index;
          setCtxMenu(null);
          if (idx !== null) removeItemAt(idx);
        }}
      >
        <Icon name="close" />
        <span>{t("removeFromToolbar", lang)}</span>
      </button>
      {#if ctxMenu.key === "downloads"}
        <button
          id="toolbar-ctx-dl-always"
          class="ctx-item"
          type="button"
          role="menuitemradio"
          aria-checked={settings.downloads_button_mode !== "auto"}
          onclick={() => {
            setCtxMenu(null);
            onUpdateSetting({ downloads_button_mode: "always" });
          }}
        >
          <span class="ctx-check">{#if settings.downloads_button_mode !== "auto"}<Icon name="check" />{/if}</span>
          <span>{t("downloadsAlways", lang)}</span>
        </button>
        <button
          id="toolbar-ctx-dl-auto"
          class="ctx-item"
          type="button"
          role="menuitemradio"
          aria-checked={settings.downloads_button_mode === "auto"}
          onclick={() => {
            setCtxMenu(null);
            onUpdateSetting({ downloads_button_mode: "auto" });
          }}
        >
          <span class="ctx-check">{#if settings.downloads_button_mode === "auto"}<Icon name="check" />{/if}</span>
          <span>{t("downloadsAuto", lang)}</span>
        </button>
      {:else if ctxMenu.key === "history"}
        <button
          id="toolbar-ctx-history-popup"
          class="ctx-item"
          type="button"
          role="menuitemradio"
          aria-checked={settings.history_open_mode === "popup"}
          onclick={() => {
            setCtxMenu(null);
            onUpdateSetting({ history_open_mode: "popup" });
          }}
        >
          <span class="ctx-check">{#if settings.history_open_mode === "popup"}<Icon name="check" />{/if}</span>
          <span>{t("historyModePopup", lang)}</span>
        </button>
        <button
          id="toolbar-ctx-history-tab"
          class="ctx-item"
          type="button"
          role="menuitemradio"
          aria-checked={settings.history_open_mode !== "popup"}
          onclick={() => {
            setCtxMenu(null);
            onUpdateSetting({ history_open_mode: "tab" });
          }}
        >
          <span class="ctx-check">{#if settings.history_open_mode !== "popup"}<Icon name="check" />{/if}</span>
          <span>{t("historyModeTab", lang)}</span>
        </button>
      {/if}
      <div class="ctx-divider" role="separator"></div>
      {#if ctxMenu.customizing}
        <button
          id="toolbar-ctx-done"
          class="ctx-item"
          type="button"
          role="menuitem"
          onclick={() => {
            setCtxMenu(null);
            onCustomizeDone();
          }}
        >
          <Icon name="check" />
          <span>{t("done", lang)}</span>
        </button>
      {:else}
        <button
          id="toolbar-ctx-customize"
          class="ctx-item"
          type="button"
          role="menuitem"
          onclick={() => {
            setCtxMenu(null);
            onCustomizeStart();
          }}
        >
          <Icon name="pencil" />
          <span>{t("customizeToolbar", lang)}</span>
        </button>
      {/if}
    {:else if ctxMenu.customizing}
      <button
        id="toolbar-ctx-reset"
        class="ctx-item"
        type="button"
        role="menuitem"
        onclick={() => {
          setCtxMenu(null);
          commitLayout([...DEFAULT_TOOLBAR_LAYOUT]);
        }}
      >
        <Icon name="reload" />
        <span>{t("resetDefaults", lang)}</span>
      </button>
      <button
        id="toolbar-ctx-done"
        class="ctx-item"
        type="button"
        role="menuitem"
        onclick={() => {
          setCtxMenu(null);
          onCustomizeDone();
        }}
      >
        <Icon name="check" />
        <span>{t("done", lang)}</span>
      </button>
    {:else}
      <button
        id="toolbar-ctx-customize"
        class="ctx-item"
        type="button"
        role="menuitem"
        onclick={() => {
          setCtxMenu(null);
          onCustomizeStart();
        }}
      >
        <Icon name="pencil" />
        <span>{t("customizeToolbar", lang)}</span>
      </button>
    {/if}
  </div>
{/if}

{#if historyPopupOpen && !customizing}
  <div
    id="history-popup"
    class="history-popup"
    role="dialog"
    aria-label={t("history", lang)}
    style:left={`${historyPopupLeft}px`}
    style:top={`${isLeft ? 46 : 82}px`}
    bind:this={historyPopupEl}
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
        <p class="history-popup-empty">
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

{#if customizing}
  <div
    id="toolbar-customize-bar"
    class="customize-bar"
    role="region"
    aria-label={t("customizeToolbar", lang)}
  >
    <div
      class={["customize-palette", paletteDragOver && "drag-over"]}
      role="list"
      aria-label={t("availableItems", lang)}
      ondragover={onPaletteDragOver}
      ondragleave={() => (paletteDragOver = false)}
      ondrop={onPaletteDrop}
    >
      {#if hiddenKeys.length === 0}
        <span class="customize-hint">{t("dropToHide", lang)}</span>
      {:else}
        {#each hiddenKeys as key (key)}
          <button
            class="customize-chip"
            type="button"
            draggable="true"
            title={t("addToToolbar", lang)}
            data-palette-key={key}
            ondragstart={(event) => startPaletteDrag(key, event)}
            ondragend={clearDragState}
            onclick={() => appendPaletteKey(key)}
          >
            <Icon name={itemMeta(key).icon} />
            <span>{itemMeta(key).label}</span>
          </button>
        {/each}
      {/if}
    </div>
    <div class="customize-actions">
      <button
        id="tb-reset-btn"
        class="text-btn"
        type="button"
        onclick={() => commitLayout([...DEFAULT_TOOLBAR_LAYOUT])}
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
