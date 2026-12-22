<script>
  import { onMount, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import { isContextMenuOpen } from "../lib/contextMenu.svelte.ts";
  import { t } from "../lib/i18n.js";
  import { fade } from "svelte/transition";
  import { motionDuration, popover } from "../lib/motion.js";
  import {
    INTERNAL_BOOKMARKS,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    POPUP_GAP,
    internalPageForUrl,
    isBlankUrl,
    isHttpUrl,
    isZoomModified,
    resolveHeaderBottom,
  } from "../lib/utils.js";

  let {
    itemKey = "",
    zone = "toolbar",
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
    },
    activeInternalPage = "",
    activeTabId = null,
    lang = "en",
    customizing = false,
    historyPopupOpen = false,
    downloadsPopupOpen = false,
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
    onZoomPopupOutroEnd = () => {},
    onSuggestionsState = () => {},
    onToggleHistoryPopup = () => {},
    onToggleDownloadsPopup = () => {},
  } = $props();

  let addressInputEl = $state(null);
  let addressWrapEl = $state(null);
  let zoomControlEl = $state(null);
  let zoomPopupEl = $state(null);
  let zoomPopupTop = $state(0);
  let zoomPopupRight = $state(8);
  let suggestRef = $state(null);
  let historyBtnEl = $state(null);
  let downloadsBtnEl = $state(null);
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
  let zoomChanged = $derived(isZoomModified(nav.zoom));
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
  let isLibrary = $derived(activeInternalPage === INTERNAL_HISTORY || activeInternalPage === INTERNAL_BOOKMARKS);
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
    if (open) {
      zoomPopupTop = resolveHeaderBottom() + POPUP_GAP;
      const wrapRect = addressWrapEl?.getBoundingClientRect();
      const maxRight = Math.max(8, window.innerWidth - (isLeft ? 236 : 8) - 124);
      const rawRight = wrapRect ? window.innerWidth - wrapRect.right : 8;
      zoomPopupRight = Math.round(Math.max(8, Math.min(rawRight, maxRight)));
    }
    zoomPopupOpen = open;
    onZoomPopupChange(open);
  }

  function handlePick(item, inNewTab) {
    addressInputEl?.blur();
    if (item.kind === "tab") {
      invoke("tab_switch", { id: item.tabId }).catch(() => {});
      return;
    }
    onOpenUrl(item.url, inNewTab);
  }

  $effect(() => {
    if (itemKey === "urlbar" && !focused) {
      inputValue = nav.url || "";
    }
  });

  $effect(() => {
    if (itemKey !== "urlbar") return;
    if (customizing) {
      untrack(() => {
        suggestRef?.hide();
        setZoomPopupOpen(false);
      });
    }
  });

  $effect(() => {
    if (itemKey !== "urlbar") return;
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
    if (itemKey !== "urlbar") return;
    addressInputEl?.focus();
    addressInputEl?.select();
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
    if (zoomPopupOpen && !zoomControlEl?.contains(target) && !zoomPopupEl?.contains(target)) {
      setZoomPopupOpen(false);
    }
  }
</script>

{#if itemKey === "back"}
  <button id="back-btn" class="icon-btn" type="button" aria-label={t("back", lang)} title={t("back", lang)} disabled={isInternal || !nav.can_go_back} onclick={() => invoke("go_back").catch(() => {})}>
    <Icon name="chevronLeft" />
  </button>
{:else if itemKey === "forward"}
  <button id="forward-btn" class="icon-btn" type="button" aria-label={t("forward", lang)} title={t("forward", lang)} disabled={isInternal || !nav.can_go_forward} onclick={() => invoke("go_forward").catch(() => {})}>
    <Icon name="chevronRight" />
  </button>
{:else if itemKey === "reload"}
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
{:else if itemKey === "urlbar"}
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
        }}
        oninput={() => {
          const query = inputValue.trim();
          if (!query || query === (nav.url || "").trim()) {
            suggestRef?.hide();
            return;
          }
          suggestRef?.refresh(inputValue);
        }}
        onkeydown={(event) => suggestRef?.handleKeydown(event)}
        onblur={() => {
          if (isContextMenuOpen()) return;
          focused = false;
          suggestRef?.hide();
          inputValue = nav.url || "";
        }}
      />
      {#if showZoomBadge && !customizing}
        <div class="zoom-control" bind:this={zoomControlEl} transition:popover={{ x: 4, y: 0, startScale: 0.9, duration: 160 }}>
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
        </div>
        {#if zoomPopupOpen}
          <div
            id="zoom-popup"
            class="zoom-popup"
            role="dialog"
            aria-label={t("zoomControls", lang)}
            style:top={`${zoomPopupTop}px`}
            style:right={`${zoomPopupRight}px`}
            bind:this={zoomPopupEl}
            transition:popover={{ y: -8, startScale: 0.95, duration: 160 }}
            onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
            onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
            onoutroend={() => { if (!zoomPopupOpen) onZoomPopupOutroEnd(); }}
          >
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
      {/if}
      <Suggestions
        id="suggestions"
        cardId="suggestions-card"
        {tabs}
        {history}
        enabled={!customizing}
        requireQuery={true}
        compact={settings.address_suggestions_mode === "compact"}
        isOverlay={true}
        {isLeft}
        theme={settings.theme === "light" ? "light" : "dark"}
        anchorEl={addressWrapEl}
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
{:else if itemKey === "new-folder"}
  <button id="new-folder-btn" class="icon-btn" type="button" aria-label={t("newFolder", lang)} title={t("newFolder", lang)} onclick={onNewFolder}>
    <Icon name="folderPlus" />
  </button>
{:else if itemKey === "tab-position"}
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
{:else if itemKey === "adblock"}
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
{:else if itemKey === "bookmark"}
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
{:else if itemKey === "downloads"}
  <button
    id="downloads-btn"
    class={["icon-btn", (isDownloads || downloadsPopupOpen) && "active", hasActiveDownload && "has-badge"]}
    type="button"
    aria-label={t("downloads", lang)}
    title={t("downloads", lang)}
    aria-expanded={downloadsPopupOpen}
    aria-controls="downloads-popup"
    bind:this={downloadsBtnEl}
    onclick={() => onToggleDownloadsPopup(downloadsBtnEl?.getBoundingClientRect() || null, zone)}
  >
    <Icon name="download" />
    {#if hasActiveDownload}
      <span class="downloads-btn-progress" aria-hidden="true" transition:fade={{ duration: motionDuration(150) }}>
        <span class="downloads-btn-progress-fill" style:transform={`scaleX(${Math.max(0.08, activeDownloadProgress)})`}></span>
      </span>
    {/if}
  </button>
{:else if itemKey === "history"}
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
      if (settings.history_open_mode === "popup") {
        onToggleHistoryPopup(historyBtnEl?.getBoundingClientRect() || null, zone);
      } else {
        onOpenInternal(INTERNAL_HISTORY);
      }
    }}
  >
    <Icon name="clock" />
  </button>
{:else if itemKey === "settings"}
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
{:else if itemKey === "new-tab"}
  <button
    id="new-tab-btn"
    class="icon-btn new-tab-btn"
    type="button"
    aria-label={t("newTab", lang)}
    title={t("newTab", lang)}
    onclick={() => onCreateNewTab()}
  >
    <Icon name="plus" />
  </button>
{:else if itemKey === "spacer"}
  <div
    class={["tb-spacer", customizing && "tb-spacer-edit", zone === "tab-bar" && "in-tabbar"]}
    data-tauri-drag-region={zone === "tab-bar" && !customizing ? "" : undefined}
    title={customizing ? t("tbSpacer", lang) : undefined}
    aria-hidden="true"
  ></div>
{/if}
