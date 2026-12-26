<script>
  import Icon from "./Icon.svelte";
  import { fade } from "svelte/transition";
  import { motionDuration, pinForOutro, popover, unpinForIntro } from "../lib/motion.js";
  import Dropdown from "./Dropdown.svelte";
  import { invoke } from "../lib/api.js";
  import { LANGUAGES, t } from "../lib/i18n";
  import {
    NEWTAB_SHORTCUTS_PRESETS,
    SEARCH_ENGINES,
    clampNewTabShortcutsLimit,
    isZoomModified,
    normalizeBookmarksBarMode,
    normalizeNewTabShortcutsMode,
    normalizeTheme,
  } from "../lib/utils.js";

  let {
    visible = false,
    incognito = false,
    zoom = 1,
    settings = {
      tab_position: "top",
      search_engine: "duckduckgo",
      startup_mode: "clean",
      restore_session: false,
      home_page: "",
      adblock_enabled: true,
      address_suggestions_mode: "full",
      newtab_suggestions_enabled: true,
      language: "en",
      theme: "dark",
      downloads_button_mode: "always",
      history_open_mode: "tab",
      new_tab_shortcuts_mode: "mixed",
      new_tab_shortcuts_limit: 8,
      smooth_scrolling: true,
      bookmarks_bar_mode: "always",
    },
    filterStatus = { busy: false, message: "" },
    dataStatus = "",
    onUpdateSetting = () => {},
    onHistoryCleared = () => {},
    onDataStatus = () => {},
    onFilterStatus = () => {},
    onCustomizeToolbar = () => {},
    onOpenIncognito = () => {},
  } = $props();

  let lang = $derived(settings.language || "en");
  let theme = $derived(normalizeTheme(settings.theme));
  let startupMode = $derived(settings.startup_mode === "restore" ? "restore" : "clean");
  let bookmarksBarMode = $derived(normalizeBookmarksBarMode(settings.bookmarks_bar_mode));
  let shortcutsMode = $derived(normalizeNewTabShortcutsMode(settings.new_tab_shortcuts_mode));
  let shortcutsLimit = $derived(clampNewTabShortcutsLimit(settings.new_tab_shortcuts_limit));
  let categories = $derived([
    { id: "startup", label: t("catStartup", lang), icon: "clock" },
    { id: "tabs", label: t("catTabs", lang), icon: "folder" },
    { id: "appearance", label: t("catAppearance", lang), icon: "sidebar" },
    { id: "adblock", label: t("catAdblock", lang), icon: "shield" },
    { id: "data", label: t("catLanguageData", lang), icon: "database" },
  ]);

  let activeCategory = $state("startup");
  let engineDropdown = $state(null);
  let langDropdown = $state(null);
  let browserDropdown = $state(null);
  let detectedBrowsers = $state([]);
  let selectedBrowserId = $state("");
  let importBusy = $state(false);
  let importStatus = $state("");
  let importStatusError = $state(false);
  let browserOptions = $derived(
    detectedBrowsers.map((item) => ({
      value: item.id,
      label: `${item.browser} (${item.profile})`,
    }))
  );
  let homePageValue = $state("");
  let homePageFocused = $state(false);
  let customFilters = $state("");
  let filterLists = $state([]);
  let confirmHistory = $state(false);
  let confirmFilters = $state(false);
  let wasVisible = false;
  let wasFilterBusy = false;

  $effect(() => {
    if (!homePageFocused) {
      homePageValue = settings.home_page || "";
    }
  });

  $effect(() => {
    if (visible && !wasVisible) {
      loadFilterListsInfo();
      loadDetectedBrowsers();
      invoke("get_custom_filters")
        .then((text) => {
          customFilters = typeof text === "string" ? text : "";
        })
        .catch(() => {});
    }
    if (!visible && wasVisible) {
      engineDropdown?.close();
      langDropdown?.close();
      browserDropdown?.close();
      confirmHistory = false;
      confirmFilters = false;
    }
    wasVisible = visible;
  });

  $effect(() => {
    const busy = Boolean(filterStatus.busy);
    if (visible && wasFilterBusy && !busy) {
      loadFilterListsInfo();
    }
    wasFilterBusy = busy;
  });

  function loadFilterListsInfo() {
    invoke("get_filter_lists_info")
      .then((lists) => {
        filterLists = Array.isArray(lists) ? lists : [];
      })
      .catch(() => {});
  }

  function loadDetectedBrowsers() {
    invoke("import_detect_browsers")
      .then((list) => {
        const items = Array.isArray(list) ? list : [];
        detectedBrowsers = items;
        if (!items.some((item) => item.id === selectedBrowserId)) {
          selectedBrowserId = items[0]?.id || "";
        }
      })
      .catch(() => {
        detectedBrowsers = [];
        selectedBrowserId = "";
      });
  }

  function setImportResult(message, isError = false) {
    importStatus = message;
    importStatusError = isError;
  }

  function formatBookmarksStatus(res) {
    return t("importBookmarksStatus", lang)
      .replace("{added}", String(res?.added ?? 0))
      .replace("{skipped}", String(res?.skipped ?? 0));
  }

  async function handleImportBookmarks() {
    if (importBusy) return;
    importBusy = true;
    try {
      const res = await invoke("import_bookmarks_from_file", {});
      if (!res?.canceled) {
        setImportResult(formatBookmarksStatus(res), false);
      }
    } catch (err) {
      setImportResult(t("importError", lang).replace("{error}", String(err)), true);
    } finally {
      importBusy = false;
    }
  }

  async function handleExportBookmarks() {
    if (importBusy) return;
    importBusy = true;
    try {
      const res = await invoke("export_bookmarks_html", {});
      if (!res?.canceled) {
        setImportResult(
          t("exportBookmarksStatus", lang).replace("{count}", String(res?.exported ?? 0)),
          false
        );
      }
    } catch (err) {
      setImportResult(t("importError", lang).replace("{error}", String(err)), true);
    } finally {
      importBusy = false;
    }
  }

  async function handleImportFromBrowser() {
    if (importBusy || !selectedBrowserId) return;
    importBusy = true;
    try {
      const res = await invoke("import_bookmarks_from_browser", {
        profileId: selectedBrowserId,
      });
      if (!res?.canceled) {
        setImportResult(formatBookmarksStatus(res), false);
      }
    } catch (err) {
      setImportResult(t("importError", lang).replace("{error}", String(err)), true);
    } finally {
      importBusy = false;
    }
  }

  async function handleImportCookies() {
    if (importBusy || incognito) return;
    importBusy = true;
    try {
      const res = await invoke("import_cookies_from_file", {});
      if (!res?.canceled) {
        const failed = res?.failed ?? 0;
        const template = failed > 0 ? t("importCookiesStatusFailed", lang) : t("importCookiesStatus", lang);
        const msg = template
          .replace("{imported}", String(res?.imported ?? 0))
          .replace("{skipped}", String(res?.skipped ?? 0))
          .replace("{failed}", String(failed));
        setImportResult(msg, failed > 0 && (res?.imported ?? 0) === 0);
      }
    } catch (err) {
      setImportResult(t("importError", lang).replace("{error}", String(err)), true);
    } finally {
      importBusy = false;
    }
  }

  function setCategory(id) {
    activeCategory = id;
    engineDropdown?.close();
    langDropdown?.close();
    browserDropdown?.close();
    confirmHistory = false;
    confirmFilters = false;
  }

  export function getActiveCategory() {
    return activeCategory;
  }

  export function handleEscape() {
    if (langDropdown?.isOpen()) {
      langDropdown.close();
      return true;
    }
    if (engineDropdown?.isOpen()) {
      engineDropdown.close();
      return true;
    }
    if (browserDropdown?.isOpen()) {
      browserDropdown.close();
      return true;
    }
    if (confirmHistory || confirmFilters) {
      confirmHistory = false;
      confirmFilters = false;
      return true;
    }
    return false;
  }

  export function handleOutsideClick(target) {
    if (langDropdown?.isOpen() && !langDropdown.contains(target)) {
      langDropdown.close();
    }
    if (engineDropdown?.isOpen() && !engineDropdown.contains(target)) {
      engineDropdown.close();
    }
    if (browserDropdown?.isOpen() && !browserDropdown.contains(target)) {
      browserDropdown.close();
    }
  }
</script>

{#if visible}
<section
  id="settings-panel"
  class="settings-panel"
  aria-label={t("settings", lang)}
  style:zoom={isZoomModified(zoom) ? zoom : undefined}
  transition:popover={{ y: 10, startScale: 0.96, duration: 220 }}
  onintrostart={(e) => unpinForIntro(e.currentTarget)}
  onoutrostart={(e) => pinForOutro(e.currentTarget)}
>
  <div class="settings-shell">
    <div class="settings-nav" role="tablist" aria-label={t("settingsCategories", lang)}>
      <span class="settings-title">{t("settings", lang)}</span>
      {#each categories as cat}
        <button
          class={["settings-nav-btn", activeCategory === cat.id && "active"]}
          type="button"
          role="tab"
          aria-selected={activeCategory === cat.id}
          data-settings-tab={cat.id}
          onclick={() => setCategory(cat.id)}
        >
          <Icon name={cat.icon} />
          <span>{cat.label}</span>
        </button>
      {/each}
    </div>

    <div class="settings-content">
      <div class="settings-sections-grid">
      {#if activeCategory === "startup"}
      <div class="settings-section" role="tabpanel" data-settings-pane="startup" transition:popover={{ y: 6, startScale: 1, duration: 170 }}>
        <h2 class="settings-section-title">{t("catStartup", lang)}</h2>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupStartup", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("startupMode", lang)}</span>
                <span class="settings-item-desc">{t("startupModeDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("startupMode", lang)}>
                <button
                  id="settings-startup-clean"
                  class={["segmented-btn", startupMode === "clean" && "active"]}
                  type="button"
                  aria-pressed={startupMode === "clean"}
                  onclick={() => onUpdateSetting({ startup_mode: "clean" })}
                >{t("startupClean", lang)}</button>
                <button
                  id="settings-startup-restore"
                  class={["segmented-btn", startupMode === "restore" && "active"]}
                  type="button"
                  aria-pressed={startupMode === "restore"}
                  onclick={() => onUpdateSetting({ startup_mode: "restore" })}
                >{t("startupRestore", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <label class="settings-item-label" for="home-page-input">{t("homePage", lang)}</label>
                <span class="settings-item-desc">{t("homePageDesc", lang)}</span>
              </div>
              <input
                id="home-page-input"
                class="settings-input"
                type="text"
                placeholder={t("homePagePlaceholder", lang)}
                spellcheck="false"
                bind:value={homePageValue}
                onfocus={() => (homePageFocused = true)}
                onblur={() => (homePageFocused = false)}
                onchange={() => onUpdateSetting({ home_page: homePageValue.trim() })}
              />
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("privateBrowsing", lang)}</span>
                <span class="settings-item-desc">{t("privateBrowsingDesc", lang)}</span>
              </div>
              <button
                id="settings-open-incognito-btn"
                class="text-btn"
                type="button"
                onclick={onOpenIncognito}
              >{t("newIncognitoWindow", lang)}</button>
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupSearch", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span id="search-engine-label" class="settings-item-label">{t("searchEngine", lang)}</span>
                <span class="settings-item-desc">{t("searchEngineDesc", lang)}</span>
              </div>
              <Dropdown
                id="search-engine-select"
                triggerId="search-engine-trigger"
                valueId="search-engine-value"
                menuId="search-engine-menu"
                labelId="search-engine-label"
                options={SEARCH_ENGINES}
                value={settings.search_engine}
                bind:this={engineDropdown}
                onChange={(next) => onUpdateSetting({ search_engine: next })}
              />
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <label class="settings-item-label" for="newtab-suggestions-toggle">{t("newtabSuggestions", lang)}</label>
                <span class="settings-item-desc">{t("newtabSuggestionsDesc", lang)}</span>
              </div>
              <input
                id="newtab-suggestions-toggle"
                class="toggle-switch"
                type="checkbox"
                checked={settings.newtab_suggestions_enabled}
                onchange={(event) => onUpdateSetting({ newtab_suggestions_enabled: event.currentTarget.checked })}
              />
            </div>
          </div>
        </div>
      </div>
      {/if}

      {#if activeCategory === "tabs"}
      <div class="settings-section" role="tabpanel" data-settings-pane="tabs" transition:popover={{ y: 6, startScale: 1, duration: 170 }}>
        <h2 class="settings-section-title">{t("catTabs", lang)}</h2>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupTabLayout", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("tabPosition", lang)}</span>
                <span class="settings-item-desc">{t("tabPositionDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("tabPosition", lang)}>
                <button
                  id="settings-tab-top"
                  class={["segmented-btn", settings.tab_position !== "left" && "active"]}
                  type="button"
                  aria-pressed={settings.tab_position !== "left"}
                  onclick={() => onUpdateSetting({ tab_position: "top" })}
                >{t("tabPositionTop", lang)}</button>
                <button
                  id="settings-tab-left"
                  class={["segmented-btn", settings.tab_position === "left" && "active"]}
                  type="button"
                  aria-pressed={settings.tab_position === "left"}
                  onclick={() => onUpdateSetting({ tab_position: "left" })}
                >{t("tabPositionLeft", lang)}</button>
              </div>
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupFolders", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("folderTabsNote", lang)}</span>
                <span class="settings-item-desc">{t("folderTabsNoteDesc", lang)}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
      {/if}

      {#if activeCategory === "appearance"}
      <div class="settings-section" role="tabpanel" data-settings-pane="appearance" transition:popover={{ y: 6, startScale: 1, duration: 170 }}>
        <h2 class="settings-section-title">{t("catAppearance", lang)}</h2>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupTheme", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("theme", lang)}</span>
                <span class="settings-item-desc">{t("themeDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("theme", lang)}>
                <button
                  id="settings-theme-dark"
                  class={["segmented-btn", theme === "dark" && "active"]}
                  type="button"
                  aria-pressed={theme === "dark"}
                  onclick={() => onUpdateSetting({ theme: "dark" })}
                >{t("themeDark", lang)}</button>
                <button
                  id="settings-theme-light"
                  class={["segmented-btn", theme === "light" && "active"]}
                  type="button"
                  aria-pressed={theme === "light"}
                  onclick={() => onUpdateSetting({ theme: "light" })}
                >{t("themeLight", lang)}</button>
                <button
                  id="settings-theme-crimson"
                  class={["segmented-btn", theme === "crimson" && "active"]}
                  type="button"
                  aria-pressed={theme === "crimson"}
                  onclick={() => onUpdateSetting({ theme: "crimson" })}
                >{t("themeCrimson", lang)}</button>
              </div>
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupToolbar", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("toolbarLayout", lang)}</span>
                <span class="settings-item-desc">{t("customizeToolbarDesc", lang)}</span>
              </div>
              <button
                id="settings-customize-toolbar-btn"
                class="text-btn"
                type="button"
                onclick={onCustomizeToolbar}
              >{t("customizeToolbar", lang)}</button>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("addressSuggestions", lang)}</span>
                <span class="settings-item-desc">{t("addressSuggestionsDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("addressSuggestions", lang)}>
                <button
                  id="settings-suggest-full"
                  class={["segmented-btn", settings.address_suggestions_mode !== "compact" && "active"]}
                  type="button"
                  aria-pressed={settings.address_suggestions_mode !== "compact"}
                  onclick={() => onUpdateSetting({ address_suggestions_mode: "full" })}
                >{t("suggestionsFull", lang)}</button>
                <button
                  id="settings-suggest-compact"
                  class={["segmented-btn", settings.address_suggestions_mode === "compact" && "active"]}
                  type="button"
                  aria-pressed={settings.address_suggestions_mode === "compact"}
                  onclick={() => onUpdateSetting({ address_suggestions_mode: "compact" })}
                >{t("suggestionsCompact", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("downloadsButton", lang)}</span>
                <span class="settings-item-desc">{t("downloadsButtonDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("downloadsButton", lang)}>
                <button
                  id="settings-downloads-always"
                  class={["segmented-btn", settings.downloads_button_mode !== "auto" && "active"]}
                  type="button"
                  aria-pressed={settings.downloads_button_mode !== "auto"}
                  onclick={() => onUpdateSetting({ downloads_button_mode: "always" })}
                >{t("downloadsAlways", lang)}</button>
                <button
                  id="settings-downloads-auto"
                  class={["segmented-btn", settings.downloads_button_mode === "auto" && "active"]}
                  type="button"
                  aria-pressed={settings.downloads_button_mode === "auto"}
                  onclick={() => onUpdateSetting({ downloads_button_mode: "auto" })}
                >{t("downloadsAuto", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("historyButton", lang)}</span>
                <span class="settings-item-desc">{t("historyButtonDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("historyButton", lang)}>
                <button
                  id="settings-history-tab"
                  class={["segmented-btn", settings.history_open_mode !== "popup" && "active"]}
                  type="button"
                  aria-pressed={settings.history_open_mode !== "popup"}
                  onclick={() => onUpdateSetting({ history_open_mode: "tab" })}
                >{t("historyModeTab", lang)}</button>
                <button
                  id="settings-history-popup"
                  class={["segmented-btn", settings.history_open_mode === "popup" && "active"]}
                  type="button"
                  aria-pressed={settings.history_open_mode === "popup"}
                  onclick={() => onUpdateSetting({ history_open_mode: "popup" })}
                >{t("historyModePopup", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("bookmarksBar", lang)}</span>
                <span class="settings-item-desc">{t("bookmarksBarDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("bookmarksBar", lang)}>
                <button
                  id="settings-bookmarks-always"
                  class={["segmented-btn", bookmarksBarMode === "always" && "active"]}
                  type="button"
                  aria-pressed={bookmarksBarMode === "always"}
                  onclick={() => onUpdateSetting({ bookmarks_bar_mode: "always" })}
                >{t("bookmarksBarAlways", lang)}</button>
                <button
                  id="settings-bookmarks-newtab"
                  class={["segmented-btn", bookmarksBarMode === "new_tab" && "active"]}
                  type="button"
                  aria-pressed={bookmarksBarMode === "new_tab"}
                  onclick={() => onUpdateSetting({ bookmarks_bar_mode: "new_tab" })}
                >{t("bookmarksBarNewTab", lang)}</button>
                <button
                  id="settings-bookmarks-hidden"
                  class={["segmented-btn", bookmarksBarMode === "hidden" && "active"]}
                  type="button"
                  aria-pressed={bookmarksBarMode === "hidden"}
                  onclick={() => onUpdateSetting({ bookmarks_bar_mode: "hidden" })}
                >{t("bookmarksBarHidden", lang)}</button>
              </div>
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupScrolling", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <label class="settings-item-label" for="smooth-scrolling-toggle">{t("smoothScrolling", lang)}</label>
                <span class="settings-item-desc">{t("smoothScrollingDesc", lang)}</span>
              </div>
              <input
                id="smooth-scrolling-toggle"
                class="toggle-switch"
                type="checkbox"
                checked={settings.smooth_scrolling !== false}
                onchange={(event) => onUpdateSetting({ smooth_scrolling: event.currentTarget.checked })}
              />
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupNewTab", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("shortcutsSource", lang)}</span>
                <span class="settings-item-desc">{t("newTabShortcutsDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("shortcutsSource", lang)}>
                <button
                  class={["segmented-btn", shortcutsMode === "custom" && "active"]}
                  type="button"
                  aria-pressed={shortcutsMode === "custom"}
                  onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "custom" })}
                >{t("modeCustom", lang)}</button>
                <button
                  class={["segmented-btn", shortcutsMode === "recent" && "active"]}
                  type="button"
                  aria-pressed={shortcutsMode === "recent"}
                  onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "recent" })}
                >{t("modeRecent", lang)}</button>
                <button
                  class={["segmented-btn", shortcutsMode === "mixed" && "active"]}
                  type="button"
                  aria-pressed={shortcutsMode === "mixed"}
                  onclick={() => onUpdateSetting({ new_tab_shortcuts_mode: "mixed" })}
                >{t("modeMixed", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("shortcutsCount", lang)}</span>
                <span class="settings-item-desc">{t("newTabLimitDesc", lang)}</span>
              </div>
              <div class="segmented" role="group" aria-label={t("shortcutsCount", lang)}>
                {#each NEWTAB_SHORTCUTS_PRESETS as count (count)}
                  <button
                    class={["segmented-btn", shortcutsLimit === count && "active"]}
                    type="button"
                    aria-pressed={shortcutsLimit === count}
                    onclick={() => onUpdateSetting({ new_tab_shortcuts_limit: count })}
                  >{count}</button>
                {/each}
              </div>
            </div>
          </div>
        </div>
      </div>
      {/if}

      {#if activeCategory === "adblock"}
      <div class="settings-section" role="tabpanel" data-settings-pane="adblock" transition:popover={{ y: 6, startScale: 1, duration: 170 }}>
        <h2 class="settings-section-title">{t("catAdblock", lang)}</h2>

        <div class="settings-group">
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <label class="settings-item-label" for="adblock-enabled-toggle">{t("enableAdblock", lang)}</label>
                <span class="settings-item-desc">{t("enableAdblockDesc", lang)}</span>
              </div>
              <input
                id="adblock-enabled-toggle"
                class="toggle-switch"
                type="checkbox"
                checked={settings.adblock_enabled}
                onchange={(event) => onUpdateSetting({ adblock_enabled: event.currentTarget.checked })}
              />
            </div>

            <div class="settings-item settings-item-stack">
              <div class="settings-item-head">
                <div class="settings-item-meta">
                  <span class="settings-item-label">{t("filterLists", lang)}</span>
                  <span id="filters-status" class="settings-item-desc">{filterStatus.message}</span>
                </div>
                <button
                  id="refresh-filters-btn"
                  class="text-btn"
                  type="button"
                  disabled={filterStatus.busy}
                  onclick={() => {
                    invoke("refresh_filters").catch((err) => {
                      onFilterStatus({ busy: false, message: String(err) });
                    });
                  }}
                >{t("refreshLists", lang)}</button>
              </div>
              <div id="filter-lists-info" class="filter-lists-info">
                {#if filterLists.length === 0}
                  <span class="settings-status" in:fade={{ duration: motionDuration(140) }}>{t("builtInDefaultsOnly", lang)}</span>
                {:else}
                  {#each filterLists as item (item.name)}
                    <span class="filter-pill" in:fade={{ duration: motionDuration(140) }}>{item.name} ({Math.max(1, Math.round((item.bytes || 0) / 1024))} {t("kb", lang)})</span>
                  {/each}
                {/if}
              </div>
            </div>

            <div class="settings-item settings-item-stack">
              <div class="settings-item-head">
                <div class="settings-item-meta">
                  <label class="settings-item-label" for="custom-filters-input">{t("customFilters", lang)}</label>
                  <span class="settings-item-desc">{t("customFiltersDesc", lang)}</span>
                </div>
                <button
                  id="save-custom-btn"
                  class="text-btn primary-btn"
                  type="button"
                  disabled={filterStatus.busy}
                  onclick={() => {
                    invoke("save_custom_filters", { content: customFilters }).catch((err) => {
                      onFilterStatus({ busy: false, message: String(err) });
                    });
                  }}
                >{t("saveAndApply", lang)}</button>
              </div>
              <textarea
                id="custom-filters-input"
                class="settings-textarea"
                rows="6"
                spellcheck="false"
                placeholder="||example.com^"
                bind:value={customFilters}
              ></textarea>
            </div>
          </div>
        </div>
      </div>
      {/if}

      {#if activeCategory === "data"}
      <div class="settings-section" role="tabpanel" data-settings-pane="data" transition:popover={{ y: 6, startScale: 1, duration: 170 }}>
        <h2 class="settings-section-title">{t("catLanguageData", lang)}</h2>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupLanguage", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span id="language-label" class="settings-item-label">{t("language", lang)}</span>
                <span class="settings-item-desc">{t("languageDesc", lang)}</span>
              </div>
              <Dropdown
                id="language-select"
                triggerId="language-trigger"
                valueId="language-value"
                menuId="language-menu"
                labelId="language-label"
                options={LANGUAGES}
                value={settings.language || "en"}
                bind:this={langDropdown}
                onChange={(next) => onUpdateSetting({ language: next })}
              />
            </div>
          </div>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupImportData", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("importBookmarks", lang)}</span>
                <span class="settings-item-desc">{t("importBookmarksDesc", lang)}</span>
              </div>
              <div class="settings-item-actions">
                <button
                  id="settings-import-bookmarks-btn"
                  class="text-btn"
                  type="button"
                  disabled={importBusy}
                  onclick={handleImportBookmarks}
                >{t("importBookmarksBtn", lang)}</button>
                <button
                  id="settings-export-bookmarks-btn"
                  class="text-btn"
                  type="button"
                  disabled={importBusy}
                  onclick={handleExportBookmarks}
                >{t("exportBookmarksBtn", lang)}</button>
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("importCookies", lang)}</span>
                <span class="settings-item-desc">{t(incognito ? "importCookiesIncognitoDesc" : "importCookiesDesc", lang)}</span>
              </div>
              <button
                id="settings-import-cookies-btn"
                class="text-btn"
                type="button"
                disabled={importBusy || incognito}
                onclick={handleImportCookies}
              >{t("importCookiesBtn", lang)}</button>
            </div>

            {#if browserOptions.length > 0}
              <div class="settings-item">
                <div class="settings-item-meta">
                  <span id="import-browser-label" class="settings-item-label">{t("importFromBrowser", lang)}</span>
                  <span class="settings-item-desc">{t("importFromBrowserDesc", lang)}</span>
                </div>
                <div class="settings-item-actions">
                  <Dropdown
                    id="import-browser-select"
                    triggerId="import-browser-trigger"
                    valueId="import-browser-value"
                    menuId="import-browser-menu"
                    labelId="import-browser-label"
                    options={browserOptions}
                    value={selectedBrowserId}
                    bind:this={browserDropdown}
                    onChange={(next) => (selectedBrowserId = next)}
                  />
                  <button
                    id="settings-import-browser-btn"
                    class="text-btn primary-btn"
                    type="button"
                    disabled={importBusy || !selectedBrowserId}
                    onclick={handleImportFromBrowser}
                  >{t("importBtn", lang)}</button>
                </div>
              </div>
            {/if}
          </div>
          <p
            id="import-status"
            class={["settings-data-status", importStatusError && "is-error"]}
            aria-live="polite"
          >{importStatus}</p>
        </div>

        <div class="settings-group">
          <h3 class="settings-group-title">{t("groupData", lang)}</h3>
          <div class="settings-card">
            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("browsingHistory", lang)}</span>
                <span class="settings-item-desc">{t("browsingHistoryDesc", lang)}</span>
              </div>
              <div class="inline-confirm" data-confirm-group="history">
                {#if !confirmHistory}
                  <button
                    id="settings-clear-history-btn"
                    class="text-btn"
                    type="button"
                    in:fade={{ duration: motionDuration(140) }}
                    onclick={() => {
                      confirmFilters = false;
                      confirmHistory = true;
                    }}
                  >{t("clearHistory", lang)}</button>
                {:else}
                  <div id="confirm-history-actions" class="inline-confirm-actions" in:fade={{ duration: motionDuration(140) }}>
                    <button id="confirm-history-cancel" class="text-btn" type="button" onclick={() => (confirmHistory = false)}>{t("cancel", lang)}</button>
                    <button
                      id="confirm-history-yes"
                      class="text-btn primary-btn"
                      type="button"
                      onclick={() => {
                        confirmHistory = false;
                        invoke("history_clear")
                          .then((snap) => {
                            onHistoryCleared(snap);
                            onDataStatus(t("historyCleared", lang));
                          })
                          .catch(() => {});
                      }}
                    >{t("confirm", lang)}</button>
                  </div>
                {/if}
              </div>
            </div>

            <div class="settings-item">
              <div class="settings-item-meta">
                <span class="settings-item-label">{t("filterCache", lang)}</span>
                <span class="settings-item-desc">{t("filterCacheDesc", lang)}</span>
              </div>
              <div class="inline-confirm" data-confirm-group="filters">
                {#if !confirmFilters}
                  <button
                    id="clear-filter-cache-btn"
                    class="text-btn"
                    type="button"
                    in:fade={{ duration: motionDuration(140) }}
                    onclick={() => {
                      confirmHistory = false;
                      confirmFilters = true;
                    }}
                  >{t("clearCache", lang)}</button>
                {:else}
                  <div id="confirm-filters-actions" class="inline-confirm-actions" in:fade={{ duration: motionDuration(140) }}>
                    <button id="confirm-filters-cancel" class="text-btn" type="button" onclick={() => (confirmFilters = false)}>{t("cancel", lang)}</button>
                    <button
                      id="confirm-filters-yes"
                      class="text-btn primary-btn"
                      type="button"
                      onclick={() => {
                        confirmFilters = false;
                        invoke("clear_filter_cache").catch((err) => {
                          const msg = String(err);
                          onDataStatus(msg);
                          onFilterStatus({ busy: false, message: msg });
                        });
                      }}
                    >{t("confirm", lang)}</button>
                  </div>
                {/if}
              </div>
            </div>
          </div>
          <p id="data-status" class="settings-data-status" aria-live="polite">{dataStatus}</p>
        </div>
      </div>
      {/if}
      </div>
    </div>
  </div>
</section>
{/if}
