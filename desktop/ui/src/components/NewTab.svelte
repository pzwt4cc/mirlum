<script>
  import { tick, untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, fly, slide } from "svelte/transition";
  import { easeOutExpo, motionDuration, pinForOutro, popover, unpinForIntro } from "../lib/motion.js";
  import Icon from "./Icon.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n";
  import { isContextMenuOpen, openContextMenu } from "../lib/contextMenu.svelte.ts";
  import {
    NEWTAB_SHORTCUTS_PRESETS,
    buildNewTabTiles,
    clampNewTabShortcutsLimit,
    entryTitle,
    hostFromUrl,
    isZoomModified,
    monogramChar,
    normalizeNewTabShortcutsMode,
    normalizeTileUrl,
  } from "../lib/utils.js";

  let {
    visible = false,
    incognito = false,
    zoom = 1,
    tabs = [],
    library = { history: [], bookmarks: [], shortcuts: [] },
    suggestionsEnabled = true,
    shortcutsMode = "mixed",
    shortcutsLimit = 8,
    lang = "en",
    onOpenUrl = () => {},
    onLibraryUpdate = () => {},
    onUpdateSetting = () => {},
  } = $props();

  let searchValue = $state("");
  let searchWrapEl = $state(null);
  let suggestRef = $state(null);
  let suggestOpen = $state(false);
  let showForm = $state(false);
  let editingShortcutId = $state(null);
  let shortcutTitle = $state("");
  let shortcutUrl = $state("");
  let shortcutTitleEl = $state(null);
  let showCustomize = $state(false);

  let effectiveMode = $derived(normalizeNewTabShortcutsMode(shortcutsMode));
  let effectiveLimit = $derived(clampNewTabShortcutsLimit(shortcutsLimit));
  let showAddTile = $derived(effectiveMode !== "recent");
  let customShortcuts = $derived(Array.isArray(library.shortcuts) ? library.shortcuts : []);
  let tiles = $derived(
    buildNewTabTiles(customShortcuts, library.history, effectiveMode, effectiveLimit)
  );
  let modeOptions = $derived([
    { value: "custom", label: t("modeCustom", lang) },
    { value: "recent", label: t("modeRecent", lang) },
    { value: "mixed", label: t("modeMixed", lang) },
  ]);

  $effect(() => {
    if (!visible) {
      hideShortcutForm();
      showCustomize = false;
      untrack(() => suggestRef?.hide());
    }
  });

  export function hideSuggestions() {
    suggestRef?.hide();
  }

  export function handleEscape() {
    if (isContextMenuOpen()) {
      return false;
    }
    if (showCustomize) {
      showCustomize = false;
      return true;
    }
    if (showForm) {
      hideShortcutForm();
      return true;
    }
    if (suggestRef?.isOpen()) {
      suggestRef.hide();
      return true;
    }
    return false;
  }

  export function handleOutsideClick(target) {
    if (suggestRef?.isOpen() && searchWrapEl && !searchWrapEl.contains(target)) {
      suggestRef.hide();
    }
  }

  function handlePick(item, inNewTab) {
    searchValue = "";
    if (item.kind === "tab") {
      invoke("tab_switch", { id: item.tabId }).catch(() => {});
      return;
    }
    onOpenUrl(item.url, inNewTab);
  }

  async function openShortcutForm(shortcut = null) {
    if (shortcut && typeof shortcut.id === "number") {
      editingShortcutId = shortcut.id;
      shortcutTitle = shortcut.title || "";
      shortcutUrl = shortcut.url || "";
    } else {
      editingShortcutId = null;
      shortcutTitle = "";
      shortcutUrl = "";
    }
    showForm = true;
    await tick();
    shortcutTitleEl?.focus();
  }

  function hideShortcutForm() {
    showForm = false;
    editingShortcutId = null;
    shortcutTitle = "";
    shortcutUrl = "";
  }

  function submitShortcutForm(event) {
    event.preventDefault();
    const url = shortcutUrl.trim();
    if (!url) return;
    const req =
      editingShortcutId !== null
        ? invoke("shortcut_update", {
            id: editingShortcutId,
            title: shortcutTitle.trim(),
            url,
          })
        : invoke("shortcut_add", { title: shortcutTitle.trim(), url });
    req
      .then((snap) => {
        onLibraryUpdate(snap);
        hideShortcutForm();
      })
      .catch(() => {});
  }

  function removeShortcut(id) {
    if (editingShortcutId === id) hideShortcutForm();
    invoke("shortcut_remove", { id }).catch(() => {});
  }

  function openTileContextMenu(event, tile) {
    const items = [
      {
        label: t("openInNewTab", lang),
        icon: "external",
        action: () => onOpenUrl(tile.entry.url, true),
      },
    ];
    if (tile.isCustom && typeof tile.entry.id === "number") {
      items.push(
        {
          label: t("editShortcut", lang),
          icon: "pencil",
          action: () => openShortcutForm(tile.entry),
        },
        {
          label: t("removeShortcut", lang),
          icon: "trash",
          danger: true,
          action: () => removeShortcut(tile.entry.id),
        }
      );
    } else {
      items.push(
        {
          label: t("pinToCustom", lang),
          icon: "star",
          action: () => {
            invoke("shortcut_add", {
              title: entryTitle(tile.entry),
              url: tile.entry.url,
            })
              .then((snap) => onLibraryUpdate(snap))
              .catch(() => {});
          },
        },
        {
          label: t("removeFromRecent", lang),
          icon: "trash",
          danger: true,
          action: () => invoke("history_delete", { url: tile.entry.url }).catch(() => {}),
        }
      );
    }
    openContextMenu(event, items, { needsOverlay: false });
  }
</script>

{#snippet shortcutForm(inDrawer)}
  <form
    id="shortcut-form"
    class={["shortcut-form", inDrawer && "newtab-drawer-form"]}
    autocomplete="off"
    transition:popover={{ y: -8, startScale: 0.96, duration: 200 }}
    onsubmit={submitShortcutForm}
  >
    <input
      id="shortcut-title-input"
      class="shortcut-input"
      type="text"
      placeholder={t("shortcutTitlePlaceholder", lang)}
      maxlength="40"
      aria-label={t("shortcutTitle", lang)}
      bind:this={shortcutTitleEl}
      bind:value={shortcutTitle}
    />
    <input
      id="shortcut-url-input"
      class="shortcut-input"
      type="text"
      placeholder="https://example.com"
      spellcheck="false"
      aria-label={t("shortcutUrl", lang)}
      bind:value={shortcutUrl}
    />
    <div class="shortcut-form-actions">
      <button id="shortcut-cancel-btn" class="text-btn" type="button" onclick={hideShortcutForm}>{t("cancel", lang)}</button>
      <button class="text-btn primary-btn" type="submit">{editingShortcutId !== null ? t("save", lang) : t("add", lang)}</button>
    </div>
  </form>
{/snippet}

{#if visible}
<section
  id="newtab-page"
  class="newtab-page"
  aria-label={t("newTab", lang)}
  transition:popover={{ y: 8, startScale: 0.97, duration: 200 }}
  onintrostart={(e) => unpinForIntro(e.currentTarget)}
  onoutrostart={(e) => pinForOutro(e.currentTarget)}
>
  <div class="newtab-main">
  <div class="newtab-inner" style:zoom={isZoomModified(zoom) ? zoom : undefined}>
    <div class="newtab-brand-wrap">
      {#if incognito}
        <span class="newtab-incognito-icon" aria-hidden="true">
          <Icon name="incognito" />
        </span>
      {/if}
      <h1 class="newtab-brand">Mirlum</h1>
    </div>
    <form
      id="newtab-search-form"
      class="newtab-search-form"
      autocomplete="off"
      onsubmit={(event) => {
        event.preventDefault();
        const val = searchValue.trim();
        if (!val) return;
        searchValue = "";
        suggestRef?.hide();
        onOpenUrl(val, false);
      }}
    >
      <div class="newtab-search-wrap" bind:this={searchWrapEl}>
        <span class="address-icon" aria-hidden="true">
          <Icon name="search" />
        </span>
        <input
          id="newtab-search-input"
          class="address-input newtab-search-input"
          type="text"
          placeholder={t("addressPlaceholder", lang)}
          spellcheck="false"
          role="combobox"
          aria-label={t("addressPlaceholder", lang)}
          aria-autocomplete="list"
          aria-controls="newtab-suggestions"
          aria-expanded={suggestOpen}
          bind:value={searchValue}
          onfocus={() => suggestRef?.refresh(searchValue)}
          oninput={() => suggestRef?.refresh(searchValue)}
          onkeydown={(event) => suggestRef?.handleKeydown(event)}
          onblur={() => suggestRef?.hide()}
        />
        <Suggestions
          id="newtab-suggestions"
          cardId="newtab-suggestions-card"
          extraClass="newtab-suggestions"
          {tabs}
          enabled={suggestionsEnabled && visible}
          compact={false}
          isOverlay={false}
          {lang}
          bind:this={suggestRef}
          onStateChange={(st) => (suggestOpen = st.open)}
          onPick={handlePick}
        />
      </div>
    </form>

    {#if incognito}
      <div class="newtab-incognito-card" role="status">
        <p class="newtab-incognito-title">{t("incognitoMode", lang)}</p>
        <p class="newtab-incognito-desc">{t("incognitoDesc", lang)}</p>
      </div>
    {:else}
    <div id="newtab-grid" class="newtab-grid">
      {#each tiles as tile (normalizeTileUrl(tile.entry.url))}
        <div
          class="newtab-tile-wrap"
          animate:flip={{ duration: motionDuration(220), easing: easeOutExpo }}
          transition:popover={{ y: 6, startScale: 0.9, duration: 180 }}
        >
          <button
            class="newtab-tile"
            type="button"
            title={tile.entry.url}
            onclick={(event) => onOpenUrl(tile.entry.url, event.ctrlKey || event.metaKey)}
            oncontextmenu={(event) => openTileContextMenu(event, tile)}
          >
            <span class="newtab-tile-box">
              {#if monogramChar(tile.entry.url)}
                {monogramChar(tile.entry.url)}
              {:else}
                <Icon name="globe" />
              {/if}
            </span>
            <span class="newtab-tile-label">{entryTitle(tile.entry)}</span>
          </button>
          {#if tile.isCustom && typeof tile.entry.id === "number"}
            <button
              class="newtab-tile-remove"
              type="button"
              title={t("removeShortcut", lang)}
              aria-label={t("removeShortcut", lang)}
              onclick={(event) => {
                event.stopPropagation();
                removeShortcut(tile.entry.id);
              }}
            >
              <Icon name="close" />
            </button>
          {/if}
        </div>
      {/each}

      {#if showAddTile}
        <div class="newtab-tile-wrap" transition:popover={{ y: 6, startScale: 0.9, duration: 180 }}>
          <button class="newtab-tile" type="button" aria-label={t("addShortcut", lang)} onclick={() => openShortcutForm()}>
            <span class="newtab-tile-box">
              <Icon name="plus" />
            </span>
            <span class="newtab-tile-label">{t("add", lang)}</span>
          </button>
        </div>
      {/if}
    </div>

    {#if showForm && !showCustomize}
      {@render shortcutForm(false)}
    {/if}
    {/if}
  </div>

  {#if !incognito && !showCustomize}
    <button
      id="newtab-customize-btn"
      class="newtab-customize-btn"
      type="button"
      title={t("customizeNewTab", lang)}
      aria-label={t("customizeNewTab", lang)}
      aria-expanded="false"
      aria-controls="newtab-customize-drawer"
      transition:popover={{ y: 4, startScale: 0.92, duration: 160 }}
      onclick={() => (showCustomize = true)}
    >
      <Icon name="pencil" />
    </button>
  {/if}
  </div>
</section>
{/if}

{#if visible && !incognito && showCustomize}
  <aside
    id="newtab-customize-drawer"
    class="newtab-customize-drawer"
    aria-label={t("customizeNewTab", lang)}
    transition:fly={{ x: 24, duration: motionDuration(220), easing: easeOutExpo }}
  >
    <div class="newtab-drawer-header">
      <h2 class="newtab-drawer-title">{t("customizeNewTab", lang)}</h2>
      <button
        id="newtab-drawer-close-btn"
        class="icon-btn"
        type="button"
        title={t("close", lang)}
        aria-label={t("close", lang)}
        onclick={() => (showCustomize = false)}
      >
        <Icon name="close" />
      </button>
    </div>

    <div class="newtab-drawer-body">
      <div class="newtab-customize-group">
        <span class="newtab-customize-label">{t("shortcutsSource", lang)}</span>
        <div class="newtab-mode-list" role="radiogroup" aria-label={t("shortcutsSource", lang)}>
          {#each modeOptions as opt (opt.value)}
            <button
              class={["newtab-mode-option", effectiveMode === opt.value && "active"]}
              type="button"
              role="radio"
              aria-checked={effectiveMode === opt.value}
              onclick={() => {
                if (opt.value === "recent" && showForm) hideShortcutForm();
                onUpdateSetting({ new_tab_shortcuts_mode: opt.value });
              }}
            >
              <span>{opt.label}</span>
              {#if effectiveMode === opt.value}
                <Icon name="check" />
              {/if}
            </button>
          {/each}
        </div>
      </div>

      <div class="newtab-customize-group">
        <span class="newtab-customize-label">{t("shortcutsCount", lang)}</span>
        <div class="segmented" role="group" aria-label={t("shortcutsCount", lang)}>
          {#each NEWTAB_SHORTCUTS_PRESETS as count (count)}
            <button
              class={["segmented-btn", effectiveLimit === count && "active"]}
              type="button"
              aria-pressed={effectiveLimit === count}
              onclick={() => onUpdateSetting({ new_tab_shortcuts_limit: count })}
            >{count}</button>
          {/each}
        </div>
      </div>

      {#if showAddTile}
        <div class="newtab-customize-group" transition:slide={{ duration: motionDuration(200), easing: easeOutExpo }}>
          <div class="newtab-drawer-section-head">
            <span class="newtab-customize-label">{t("customShortcuts", lang)}</span>
          </div>

          {#if showForm}
            {@render shortcutForm(true)}
          {:else}
            <button
              id="newtab-drawer-add-btn"
              class="newtab-drawer-add-btn"
              type="button"
              in:fade={{ duration: motionDuration(160) }}
              onclick={() => openShortcutForm()}
            >
              <Icon name="plus" />
              <span>{t("addShortcut", lang)}</span>
            </button>
          {/if}

          {#if customShortcuts.length > 0}
            <div class="newtab-shortcut-list">
              {#each customShortcuts as item (item.id)}
                <div
                  class="newtab-shortcut-row"
                  animate:flip={{ duration: motionDuration(200), easing: easeOutExpo }}
                  transition:popover={{ y: -4, startScale: 0.96, duration: 170 }}
                >
                  <span class="newtab-shortcut-monogram">
                    {#if monogramChar(item.url)}
                      {monogramChar(item.url)}
                    {:else}
                      <Icon name="globe" />
                    {/if}
                  </span>
                  <div class="newtab-shortcut-meta">
                    <span class="newtab-shortcut-name">{entryTitle(item)}</span>
                    <span class="newtab-shortcut-url">{hostFromUrl(item.url)}</span>
                  </div>
                  <div class="newtab-shortcut-actions">
                    <button
                      class="icon-btn"
                      type="button"
                      title={t("editShortcut", lang)}
                      aria-label={t("editShortcut", lang)}
                      onclick={() => openShortcutForm(item)}
                    >
                      <Icon name="pencil" />
                    </button>
                    <button
                      class="icon-btn"
                      type="button"
                      title={t("removeShortcut", lang)}
                      aria-label={t("removeShortcut", lang)}
                      onclick={() => removeShortcut(item.id)}
                    >
                      <Icon name="trash" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {:else}
            <p class="newtab-drawer-empty" in:fade={{ duration: motionDuration(150) }}>{t("noCustomShortcuts", lang)}</p>
          {/if}
        </div>
      {/if}
    </div>
  </aside>
{/if}
