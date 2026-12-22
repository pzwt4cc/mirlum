<script>
  import {tick, untrack} from "svelte";
  import Icon from "./Icon.svelte";
  import Suggestions from "./Suggestions.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { openContextMenu } from "../lib/contextMenu.svelte.ts";
  import { MAX_NEWTAB_TILES, entryTitle, monogramChar } from "../lib/utils.js";

  let {
    visible = false,
    zoom = 1,
    tabs = [],
    library = { history: [], bookmarks: [], shortcuts: [] },
    suggestionsEnabled = true,
    lang = "en",
    onOpenUrl = () => {},
    onLibraryUpdate = () => {},
  } = $props();

  let searchValue = $state("");
  let searchWrapEl = $state(null);
  let suggestRef = $state(null);
  let suggestOpen = $state(false);
  let showForm = $state(false);
  let shortcutTitle = $state("");
  let shortcutUrl = $state("");
  let shortcutTitleEl = $state(null);

  let tiles = $derived.by(() => {
    const out = [];
    const seen = new Set();
    for (const s of Array.isArray(library.shortcuts) ? library.shortcuts : []) {
      if (out.length >= MAX_NEWTAB_TILES) break;
      if (!seen.has(s.url)) {
        seen.add(s.url);
        out.push({ entry: s, removable: true });
      }
    }
    for (const b of Array.isArray(library.bookmarks) ? library.bookmarks : []) {
      if (out.length >= MAX_NEWTAB_TILES) break;
      if (!seen.has(b.url)) {
        seen.add(b.url);
        out.push({ entry: b, removable: false });
      }
    }
    const sorted = [...(Array.isArray(library.history) ? library.history : [])].sort(
      (a, b) => (b.visit_count || 1) - (a.visit_count || 1)
    );
    for (const h of sorted) {
      if (out.length >= MAX_NEWTAB_TILES) break;
      if (!seen.has(h.url)) {
        seen.add(h.url);
        out.push({ entry: h, removable: false });
      }
    }
    return out;
  });

  $effect(() => {
    if (!visible) {
      showForm = false;
      shortcutTitle = "";
      shortcutUrl = "";
      untrack(() => suggestRef?.hide());
    }
  });

  export function hideSuggestions() {
    suggestRef?.hide();
  }

  export function isSuggestionsOpen() {
    return Boolean(suggestRef?.isOpen());
  }

  export function handleEscape() {
    if (showForm) {
      showForm = false;
      shortcutTitle = "";
      shortcutUrl = "";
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

  async function openShortcutForm() {
    showForm = true;
    await tick();
    shortcutTitleEl?.focus();
  }

  function hideShortcutForm() {
    showForm = false;
    shortcutTitle = "";
    shortcutUrl = "";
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
      {#each tiles as tile (tile.entry.url)}
        <div class="newtab-tile-wrap">
          <button
            class="newtab-tile"
            type="button"
            title={tile.entry.url}
            onclick={(event) => onOpenUrl(tile.entry.url, event.ctrlKey || event.metaKey)}
            oncontextmenu={(event) => {
              if (tile.removable && typeof tile.entry.id === "number") {
                openContextMenu(
                  event,
                  [
                    {
                      label: t("removeShortcut", lang),
                      icon: "trash",
                      danger: true,
                      action: () => invoke("shortcut_remove", { id: tile.entry.id }).catch(() => {}),
                    },
                  ],
                  { needsOverlay: false }
                );
              }
            }}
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
          {#if tile.removable && typeof tile.entry.id === "number"}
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

      <div class="newtab-tile-wrap">
        <button class="newtab-tile" type="button" aria-label={t("addShortcut", lang)} onclick={openShortcutForm}>
          <span class="newtab-tile-box">
            <Icon name="plus" />
          </span>
          <span class="newtab-tile-label">{t("add", lang)}</span>
        </button>
      </div>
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
          invoke("shortcut_add", { title: shortcutTitle.trim(), url })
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
          <button class="text-btn primary-btn" type="submit">{t("add", lang)}</button>
        </div>
      </form>
    {/if}
  </div>
</section>
