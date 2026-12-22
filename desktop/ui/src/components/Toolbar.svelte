<script>
  import { onMount, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import WindowControls from "./WindowControls.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import {
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    internalPageForUrl,
    isBlankUrl,
    isHttpUrl,
  } from "../lib/utils.js";

  let {
    nav = { url: "", loading: false, can_go_back: false, can_go_forward: false, zoom: 1 },
    tabs = [],
    history = [],
    bookmarks = [],
    downloads = [],
    settings = { tab_position: "top", adblock_enabled: true, address_suggestions_mode: "full" },
    activeInternalPage = "",
    activeTabId = null,
    windowControlsMode = "full",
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
  } = $props();

  let addressInputEl = $state(null);
  let addressWrapEl = $state(null);
  let zoomControlEl = $state(null);
  let suggestRef = $state(null);
  let inputValue = $state("");
  let focused = $state(false);
  let suggestOpen = $state(false);
  let zoomPopupOpen = $state(false);
  let zoomFlash = $state(false);
  let prevTabId = null;
  let prevZoom = null;
  let flashTimer = null;

  let isInternal = $derived(internalPageForUrl(nav.url) !== "" || isBlankUrl(nav.url));
  let zoomPercent = $derived(Math.round((nav.zoom ?? 1) * 100));
  let zoomChanged = $derived(Math.abs((nav.zoom ?? 1) - 1) > 0.005);
  let showZoomBadge = $derived(zoomChanged || zoomFlash || zoomPopupOpen);
  let canBookmark = $derived(isHttpUrl(nav.url));
  let bookmarked = $derived(canBookmark && bookmarks.some((b) => b.url === nav.url));
  let hasActiveDownload = $derived(downloads.some((d) => d.status === "downloading"));
  let isLibrary = $derived(activeInternalPage === INTERNAL_HISTORY || activeInternalPage === "mirlum://bookmarks");
  let isSettings = $derived(activeInternalPage === INTERNAL_SETTINGS);
  let isDownloads = $derived(activeInternalPage === INTERNAL_DOWNLOADS);
  let isLeft = $derived(settings.tab_position === "left");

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

  $effect(() => {
    if (!focused) {
      inputValue = nav.url || "";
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

  export function handleOutsideClick(target) {
    if (suggestRef?.isOpen() && addressWrapEl && !addressWrapEl.contains(target)) {
      suggestRef.hide();
    }
    if (zoomPopupOpen && zoomControlEl && !zoomControlEl.contains(target)) {
      setZoomPopupOpen(false);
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

<header class="toolbar" data-tauri-drag-region={isLeft ? "" : undefined}>
  <div class="nav-controls">
    <button id="back-btn" class="icon-btn" type="button" aria-label="Back" title="Back" disabled={isInternal || !nav.can_go_back} onclick={() => invoke("go_back").catch(() => {})}>
      <Icon name="chevronLeft" />
    </button>
    <button id="forward-btn" class="icon-btn" type="button" aria-label="Forward" title="Forward" disabled={isInternal || !nav.can_go_forward} onclick={() => invoke("go_forward").catch(() => {})}>
      <Icon name="chevronRight" />
    </button>
    <button
      id="reload-btn"
      class="icon-btn"
      type="button"
      aria-label={nav.loading ? "Stop loading" : "Reload"}
      title={nav.loading ? "Stop" : "Reload"}
      disabled={isInternal || !(nav.url || "").length}
      onclick={() => {
        if (nav.loading) invoke("stop_loading").catch(() => {});
        else invoke("reload").catch(() => {});
      }}
    >
      <Icon name={nav.loading ? "close" : "reload"} />
    </button>
  </div>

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
        class="address-input"
        class:has-zoom={showZoomBadge}
        type="text"
        placeholder="Search or enter address"
        spellcheck="false"
        aria-label="Address"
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
      {#if showZoomBadge}
        <div class="zoom-control" bind:this={zoomControlEl}>
          <button
            id="zoom-badge"
            class="zoom-badge"
            class:active={zoomPopupOpen}
            type="button"
            title="Page zoom controls"
            aria-label={`Page zoom ${zoomPercent}%`}
            aria-expanded={zoomPopupOpen}
            onmousedown={(event) => event.preventDefault()}
            onclick={() => setZoomPopupOpen(!zoomPopupOpen)}
          >{zoomPercent}%</button>
          {#if zoomPopupOpen}
            <div id="zoom-popup" class="zoom-popup" role="dialog" aria-label="Zoom controls">
              <button
                id="zoom-out-btn"
                class="zoom-popup-btn"
                type="button"
                title="Zoom out"
                aria-label="Zoom out"
                onmousedown={(event) => event.preventDefault()}
                onclick={() => onZoomStep(-1)}
              >&minus;</button>
              <button
                id="zoom-reset-btn"
                class="zoom-popup-value"
                type="button"
                title="Reset zoom to 100%"
                aria-label={`Reset zoom from ${zoomPercent}% to 100%`}
                onmousedown={(event) => event.preventDefault()}
                onclick={() => onResetZoom()}
              >{zoomPercent}%</button>
              <button
                id="zoom-in-btn"
                class="zoom-popup-btn"
                type="button"
                title="Zoom in"
                aria-label="Zoom in"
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
        enabled={true}
        requireQuery={false}
        compact={settings.address_suggestions_mode === "compact"}
        isOverlay={true}
        bind:this={suggestRef}
        onStateChange={(st) => {
          suggestOpen = st.open;
          onSuggestionsState(st);
        }}
        onPick={handlePick}
      />
    </div>
  </form>

  <div class="toolbar-actions">
    <button id="new-folder-btn" class="icon-btn" type="button" aria-label="New folder" title="New folder" onclick={onNewFolder}>
      <Icon name="folderPlus" />
    </button>
    <button
      id="tab-position-btn"
      class="icon-btn"
      class:active={isLeft}
      type="button"
      aria-label={isLeft ? "Switch to top tabs" : "Switch to sidebar tabs"}
      title={isLeft ? "Top tabs" : "Sidebar tabs"}
      aria-pressed={isLeft}
      onclick={onToggleTabPosition}
    >
      <Icon name="sidebar" />
    </button>
    <button
      id="adblock-btn"
      class="icon-btn"
      class:active={settings.adblock_enabled}
      type="button"
      aria-label="Toggle ad blocker"
      title={settings.adblock_enabled ? "Ad blocker on" : "Ad blocker off"}
      aria-pressed={settings.adblock_enabled}
      onclick={onToggleAdblock}
    >
      <Icon name="shield" />
    </button>
    <button
      id="bookmark-btn"
      class="icon-btn"
      class:active={bookmarked}
      type="button"
      aria-label="Toggle bookmark"
      title={bookmarked ? "Remove bookmark" : "Bookmark"}
      aria-pressed={bookmarked}
      disabled={!canBookmark}
      onclick={onToggleBookmark}
    >
      <Icon name="star" />
    </button>
    <button
      id="downloads-btn"
      class="icon-btn"
      class:active={isDownloads}
      class:has-badge={hasActiveDownload}
      type="button"
      aria-label="Downloads"
      title="Downloads"
      aria-expanded={isDownloads}
      aria-controls="downloads-panel"
      onclick={() => onOpenInternal(INTERNAL_DOWNLOADS)}
    >
      <Icon name="download" />
    </button>
    <button
      id="library-btn"
      class="icon-btn"
      class:active={isLibrary}
      type="button"
      aria-label="History and bookmarks"
      title="History and bookmarks"
      aria-expanded={isLibrary}
      aria-controls="library-panel"
      onclick={() => onOpenInternal(INTERNAL_HISTORY)}
    >
      <Icon name="clock" />
    </button>
    <button
      id="settings-btn"
      class="icon-btn"
      class:active={isSettings}
      type="button"
      aria-label="Settings"
      title="Settings"
      aria-expanded={isSettings}
      aria-controls="settings-panel"
      onclick={() => onOpenInternal(INTERNAL_SETTINGS)}
    >
      <Icon name="settings" />
    </button>
  </div>

  {#if isLeft}
    <WindowControls mode={windowControlsMode} />
  {/if}

  <div class="progress-track" aria-hidden="true">
    <div id="progress-bar" class="progress-bar" class:active={nav.loading}></div>
  </div>
</header>
