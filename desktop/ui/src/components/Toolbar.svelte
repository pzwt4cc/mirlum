<script>
  import { onMount, untrack } from "svelte";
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
  } = $props();

  let addressInputEl = $state(null);
  let addressWrapEl = $state(null);
  let zoomControlEl = $state(null);
  let suggestRef = $state(null);
  let ctxMenuEl = $state(null);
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

  function setCtxMenu(next) {
    if (Boolean(ctxMenu) !== Boolean(next)) {
      onToolbarMenuChange(Boolean(next));
    }
    ctxMenu = next;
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
    if (el?.closest("input, textarea, [contenteditable='true'], .window-controls, .zoom-popup, .suggestions")) {
      return;
    }
    event.preventDefault();
    hideSuggestions();
    closeZoomPopup();
    const x = Math.max(8, Math.min(event.clientX, window.innerWidth - 204));
    const y = isLeft ? 42 : 78;
    setCtxMenu({ x, y });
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
      class={["icon-btn", isLibrary && "active"]}
      type="button"
      aria-label={t("historyAndBookmarks", lang)}
      title={t("historyAndBookmarks", lang)}
      aria-expanded={isLibrary}
      aria-controls="library-panel"
      onclick={() => onOpenInternal(INTERNAL_HISTORY)}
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
    <div class={["tb-spacer", customizing && "tb-spacer-edit"]} aria-hidden="true">
      {#if customizing}
        <span class="tb-spacer-label">{t("tbSpacer", lang)}</span>
      {/if}
    </div>
  {/if}
{/snippet}

<header
  class={["toolbar", customizing && "customizing"]}
  role="toolbar"
  tabindex="-1"
  aria-label={t("toolbarLayout", lang)}
  data-tauri-drag-region={isLeft && !customizing ? "" : undefined}
  oncontextmenu={handleToolbarContextMenu}
>
  {#if customizing}
    {#each layoutEntries as entry (entry.uid)}
      <div
        class={[
          "tb-edit-item",
          entry.key === "urlbar" && "is-urlbar",
          entry.key === "spacer" && "is-spacer",
          dragFromIndex === entry.index && "dragging",
          dropIndex === entry.index && dropSide === "before" && "drop-before",
          dropIndex === entry.index && dropSide === "after" && "drop-after",
        ]}
        data-tb-key={entry.key}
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
      {@render renderItem(entry.key)}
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
    <button
      id="toolbar-ctx-settings"
      class="ctx-item"
      type="button"
      role="menuitem"
      onclick={() => {
        setCtxMenu(null);
        onOpenInternal(INTERNAL_SETTINGS);
      }}
    >
      <Icon name="settings" />
      <span>{t("settings", lang)}</span>
    </button>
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
