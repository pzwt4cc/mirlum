<script>
  import { tick, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { openContextMenu } from "../lib/contextMenu.svelte.ts";
  import {
    NEWTAB_SHORTCUTS_PRESETS,
    buildNewTabTiles,
    clampNewTabShortcutsLimit,
    entryTitle,
    monogramChar,
    normalizeNewTabShortcutsMode,
    normalizeTileUrl,
  } from "../lib/utils.js";

  let {
    visible = false,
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
  let customizeWrapEl = $state(null);

  let effectiveMode = $derived(normalizeNewTabShortcutsMode(shortcutsMode));
  let effectiveLimit = $derived(clampNewTabShortcutsLimit(shortcutsLimit));
  let showAddTile = $derived(effectiveMode !== "recent");
  let tiles = $derived(
    buildNewTabTiles(library.shortcuts, library.history, effectiveMode, effectiveLimit)
  );

  $effect(() => {
    if (!visible) {
      showForm = false;
      showCustomize = false;
      editingShortcutId = null;
      shortcutTitle = "";
      shortcutUrl = "";
      untrack(() => suggestRef?.hide());
    }
  });

  $effect(() => {
    if (effectiveMode === "recent" && showForm && editingShortcutId === null) {
      showForm = false;
      shortcutTitle = "";
      shortcutUrl = "";
    }
  });

  export function hideSuggestions() {
    suggestRef?.hide();
  }

  export function isSuggestionsOpen() {
    return Boolean(suggestRef?.isOpen());
  }

  export function handleEscape() {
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
    if (showCustomize && customizeWrapEl && !customizeWrapEl.contains(target)) {
      showCustomize = false;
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
    showCustomize = false;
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
          action: () => invoke("shortcut_remove", { id: tile.entry.id }).catch(() => {}),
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

<section id="newtab-page" class="newtab-page" aria-label={t("newTab", lang)} hidden={!visible} style:zoom={Math.abs(zoom - 1) > 0.005 ? zoom : undefined}>
  <div class="newtab-inner">
    <h1 class="newtab-brand">Mirlum</h1>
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
          history={library.history}
          enabled={suggestionsEnabled && visible}
          requireQuery={true}
          compact={false}
          isOverlay={false}
          {lang}
          bind:this={suggestRef}
          onStateChange={(st) => (suggestOpen = st.open)}
          onPick={handlePick}
        />
      </div>
    </form>

    <div id="newtab-grid" class="newtab-grid">
      {#each tiles as tile (normalizeTileUrl(tile.entry.url))}
        <div class="newtab-tile-wrap">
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
                invoke("shortcut_remove", { id: tile.entry.id }).catch(() => {});
              }}
            >
              <Icon name="close" />
            </button>
          {/if}
        </div>
      {/each}

      {#if showAddTile}
        <div class="newtab-tile-wrap">
          <button class="newtab-tile" type="button" aria-label={t("addShortcut", lang)} onclick={() => openShortcutForm()}>
            <span class="newtab-tile-box">
              <Icon name="plus" />
            </span>
            <span class="newtab-tile-label">{t("add", lang)}</span>
          </button>
        </div>
      {/if}
    </div>

    {#if showForm}
      <form
        id="shortcut-form"
        class="shortcut-form"
        autocomplete="off"
        onsubmit={(event) => {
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
        }}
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
    {/if}
  </div>

  <div class="newtab-customize-wrap" bind:this={customizeWrapEl}>
    {#if showCustomize}
      <div
        id="newtab-customize-popover"
        class="newtab-customize-popover"
        role="dialog"
        aria-label={t("customizeNewTab", lang)}
      >
        <div class="newtab-customize-group">
          <span class="newtab-customize-label">{t("shortcutsSource", lang)}</span>
          <div class="segmented" role="group" aria-label={t("shortcutsSource", lang)}>
            <button
              class={["segmented-btn", effectiveMode === "custom" && "active"]}
              type="button"
              aria-pressed={effectiveMode === "custom"}
              onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "custom" })}
            >{t("modeCustom", lang)}</button>
            <button
              class={["segmented-btn", effectiveMode === "recent" && "active"]}
              type="button"
              aria-pressed={effectiveMode === "recent"}
              onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "recent" })}
            >{t("modeRecent", lang)}</button>
            <button
              class={["segmented-btn", effectiveMode === "mixed" && "active"]}
              type="button"
              aria-pressed={effectiveMode === "mixed"}
              onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "mixed" })}
            >{t("modeMixed", lang)}</button>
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
      </div>
    {/if}
    <button
      id="newtab-customize-btn"
      class="newtab-customize-btn"
      type="button"
      title={t("customizeNewTab", lang)}
      aria-label={t("customizeNewTab", lang)}
      aria-expanded={showCustomize}
      aria-controls="newtab-customize-popover"
      onclick={() => (showCustomize = !showCustomize)}
    >
      <Icon name="pencil" />
    </button>
  </div>
</section>
