<script>
  import Icon from "./Icon.svelte";
  import Dropdown from "./Dropdown.svelte";
  import { invoke } from "../lib/api.js";
  import { PAGE_ZOOM_OPTIONS, SEARCH_ENGINES, UI_SCALE_OPTIONS } from "../lib/utils.js";

  let {
    visible = false,
    settings = {
      tab_position: "top",
      search_engine: "duckduckgo",
      restore_session: true,
      home_page: "",
      adblock_enabled: true,
      address_suggestions_mode: "full",
      newtab_suggestions_enabled: true,
      ui_scale: 1,
      default_page_zoom: 1,
    },
    filterStatus = { busy: false, message: "" },
    dataStatus = "",
    onUpdateSetting = () => {},
    onHistoryCleared = () => {},
    onDataStatus = () => {},
    onFilterStatus = () => {},
  } = $props();

  const CATEGORIES = [
    { id: "appearance", label: "Appearance", icon: "sidebar" },
    { id: "search", label: "Search & Startup", icon: "search" },
    { id: "adblock", label: "Ad Blocker", icon: "shield" },
    { id: "data", label: "Data", icon: "database" },
  ];

  let activeCategory = $state("appearance");
  let engineDropdown = $state(null);
  let zoomDropdown = $state(null);
  let homePageValue = $state("");
  let homePageFocused = $state(false);
  let customFilters = $state("");
  let filterLists = $state([]);
  let confirmHistory = $state(false);
  let confirmFilters = $state(false);
  let wasVisible = false;

  $effect(() => {
    if (!homePageFocused) {
      homePageValue = settings.home_page || "";
    }
  });

  $effect(() => {
    if (visible && !wasVisible) {
      loadFilterListsInfo();
      invoke("get_custom_filters")
        .then((text) => {
          customFilters = typeof text === "string" ? text : "";
        })
        .catch(() => {});
    }
    if (!visible && wasVisible) {
      engineDropdown?.close();
      zoomDropdown?.close();
      confirmHistory = false;
      confirmFilters = false;
    }
    wasVisible = visible;
  });

  $effect(() => {
    if (visible && !filterStatus.busy) {
      loadFilterListsInfo();
    }
  });

  function loadFilterListsInfo() {
    invoke("get_filter_lists_info")
      .then((lists) => {
        filterLists = Array.isArray(lists) ? lists : [];
      })
      .catch(() => {});
  }

  function setCategory(id) {
    activeCategory = id;
    engineDropdown?.close();
    zoomDropdown?.close();
    confirmHistory = false;
    confirmFilters = false;
  }

  export function getActiveCategory() {
    return activeCategory;
  }

  export function handleEscape() {
    if (engineDropdown?.isOpen()) {
      engineDropdown.close();
      return true;
    }
    if (zoomDropdown?.isOpen()) {
      zoomDropdown.close();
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
    if (engineDropdown?.isOpen() && !engineDropdown.contains(target)) {
      engineDropdown.close();
    }
    if (zoomDropdown?.isOpen() && !zoomDropdown.contains(target)) {
      zoomDropdown.close();
    }
  }
</script>

<section id="settings-panel" class="settings-panel" aria-label="Settings" hidden={!visible}>
  <div class="settings-shell">
    <nav class="settings-nav" role="tablist" aria-label="Settings categories">
      <span class="settings-title">Settings</span>
      {#each CATEGORIES as cat}
        <button
          class="settings-nav-btn"
          class:active={activeCategory === cat.id}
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
    </nav>

    <div class="settings-content">
      <div class="settings-section" role="tabpanel" data-settings-pane="appearance" hidden={activeCategory !== "appearance"}>
        <h2 class="settings-section-title">Appearance</h2>
        <div class="settings-card">
          <div class="settings-item">
            <div class="settings-item-meta">
              <span class="settings-item-label">Tab position</span>
              <span class="settings-item-desc">Show tabs along the top edge or inside a left sidebar</span>
            </div>
            <div class="segmented" role="group" aria-label="Tab position">
              <button
                id="settings-tab-top"
                class="segmented-btn"
                class:active={settings.tab_position !== "left"}
                type="button"
                aria-pressed={settings.tab_position !== "left"}
                onclick={() => onUpdateSetting({ tab_position: "top" })}
              >Top</button>
              <button
                id="settings-tab-left"
                class="segmented-btn"
                class:active={settings.tab_position === "left"}
                type="button"
                aria-pressed={settings.tab_position === "left"}
                onclick={() => onUpdateSetting({ tab_position: "left" })}
              >Left</button>
            </div>
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <span class="settings-item-label">Address bar suggestions</span>
              <span class="settings-item-desc">Match the address bar width or use a centered compact dropdown</span>
            </div>
            <div class="segmented" role="group" aria-label="Address bar suggestions width">
              <button
                id="settings-suggest-full"
                class="segmented-btn"
                class:active={settings.address_suggestions_mode !== "compact"}
                type="button"
                aria-pressed={settings.address_suggestions_mode !== "compact"}
                onclick={() => onUpdateSetting({ address_suggestions_mode: "full" })}
              >Full width</button>
              <button
                id="settings-suggest-compact"
                class="segmented-btn"
                class:active={settings.address_suggestions_mode === "compact"}
                type="button"
                aria-pressed={settings.address_suggestions_mode === "compact"}
                onclick={() => onUpdateSetting({ address_suggestions_mode: "compact" })}
              >Compact</button>
            </div>
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <span class="settings-item-label">UI scale</span>
              <span class="settings-item-desc">Adjust the size of the tab strip, toolbar, and interface text</span>
            </div>
            <div class="segmented" role="group" aria-label="UI scale">
              {#each UI_SCALE_OPTIONS as opt}
                <button
                  id={`settings-ui-scale-${Math.round(opt.value * 100)}`}
                  class="segmented-btn"
                  class:active={Math.abs((settings.ui_scale ?? 1) - opt.value) < 0.01}
                  type="button"
                  aria-pressed={Math.abs((settings.ui_scale ?? 1) - opt.value) < 0.01}
                  onclick={() => onUpdateSetting({ ui_scale: opt.value })}
                >{opt.label}</button>
              {/each}
            </div>
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <span id="default-zoom-label" class="settings-item-label">Default page zoom</span>
              <span class="settings-item-desc">Initial zoom level applied when opening new tabs</span>
            </div>
            <Dropdown
              id="default-zoom-select"
              triggerId="default-zoom-trigger"
              valueId="default-zoom-value"
              menuId="default-zoom-menu"
              labelId="default-zoom-label"
              options={PAGE_ZOOM_OPTIONS}
              value={PAGE_ZOOM_OPTIONS.find((o) => Math.abs(o.value - (settings.default_page_zoom ?? 1)) < 0.005)?.value ?? 1}
              bind:this={zoomDropdown}
              onChange={(next) => onUpdateSetting({ default_page_zoom: Number(next) })}
            />
          </div>
        </div>
      </div>

      <div class="settings-section" role="tabpanel" data-settings-pane="search" hidden={activeCategory !== "search"}>
        <h2 class="settings-section-title">Search &amp; Startup</h2>
        <div class="settings-card">
          <div class="settings-item">
            <div class="settings-item-meta">
              <span id="search-engine-label" class="settings-item-label">Default search engine</span>
              <span class="settings-item-desc">Used for queries entered in the address bar and New Tab</span>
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
              <label class="settings-item-label" for="newtab-suggestions-toggle">New Tab suggestions</label>
              <span class="settings-item-desc">Show open tabs, history, and bookmarks below the New Tab search bar</span>
            </div>
            <input
              id="newtab-suggestions-toggle"
              class="toggle-switch"
              type="checkbox"
              checked={settings.newtab_suggestions_enabled}
              onchange={(event) => onUpdateSetting({ newtab_suggestions_enabled: event.currentTarget.checked })}
            />
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <label class="settings-item-label" for="home-page-input">Home page</label>
              <span class="settings-item-desc">Leave empty to start on the built-in New Tab page</span>
            </div>
            <input
              id="home-page-input"
              class="settings-input"
              type="text"
              placeholder="Blank / New Tab"
              spellcheck="false"
              bind:value={homePageValue}
              onfocus={() => (homePageFocused = true)}
              onblur={() => (homePageFocused = false)}
              onchange={() => onUpdateSetting({ home_page: homePageValue.trim() })}
            />
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <label class="settings-item-label" for="restore-session-toggle">Restore session</label>
              <span class="settings-item-desc">Reopen your previous tabs and folders on launch</span>
            </div>
            <input
              id="restore-session-toggle"
              class="toggle-switch"
              type="checkbox"
              checked={settings.restore_session}
              onchange={(event) => onUpdateSetting({ restore_session: event.currentTarget.checked })}
            />
          </div>
        </div>
      </div>

      <div class="settings-section" role="tabpanel" data-settings-pane="adblock" hidden={activeCategory !== "adblock"}>
        <h2 class="settings-section-title">Ad Blocker</h2>
        <div class="settings-card">
          <div class="settings-item">
            <div class="settings-item-meta">
              <label class="settings-item-label" for="adblock-enabled-toggle">Enable ad blocker</label>
              <span class="settings-item-desc">Apply content blocking rules across open tabs</span>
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
                <span class="settings-item-label">Filter lists</span>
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
              >Refresh lists</button>
            </div>
            <div id="filter-lists-info" class="filter-lists-info">
              {#if filterLists.length === 0}
                <span class="settings-status">Built-in defaults only</span>
              {:else}
                {#each filterLists as item (item.name)}
                  <span class="filter-pill">{item.name} ({Math.max(1, Math.round((item.bytes || 0) / 1024))} KB)</span>
                {/each}
              {/if}
            </div>
          </div>

          <div class="settings-item settings-item-stack">
            <div class="settings-item-head">
              <div class="settings-item-meta">
                <label class="settings-item-label" for="custom-filters-input">Custom filters (custom.txt)</label>
                <span class="settings-item-desc">One filter rule per line, applied after saving</span>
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
              >Save &amp; apply</button>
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

      <div class="settings-section" role="tabpanel" data-settings-pane="data" hidden={activeCategory !== "data"}>
        <h2 class="settings-section-title">Data</h2>
        <div class="settings-card">
          <div class="settings-item">
            <div class="settings-item-meta">
              <span class="settings-item-label">Browsing history</span>
              <span class="settings-item-desc">Remove all locally stored visited URLs</span>
            </div>
            <div class="inline-confirm" data-confirm-group="history">
              {#if !confirmHistory}
                <button
                  id="settings-clear-history-btn"
                  class="text-btn"
                  type="button"
                  onclick={() => {
                    confirmFilters = false;
                    confirmHistory = true;
                  }}
                >Clear history</button>
              {:else}
                <div id="confirm-history-actions" class="inline-confirm-actions">
                  <button id="confirm-history-cancel" class="text-btn" type="button" onclick={() => (confirmHistory = false)}>Cancel</button>
                  <button
                    id="confirm-history-yes"
                    class="text-btn primary-btn"
                    type="button"
                    onclick={() => {
                      confirmHistory = false;
                      invoke("history_clear")
                        .then((snap) => {
                          onHistoryCleared(snap);
                          onDataStatus("History cleared");
                        })
                        .catch(() => {});
                    }}
                  >Confirm</button>
                </div>
              {/if}
            </div>
          </div>

          <div class="settings-item">
            <div class="settings-item-meta">
              <span class="settings-item-label">Filter cache</span>
              <span class="settings-item-desc">Delete downloaded filter lists while keeping custom.txt</span>
            </div>
            <div class="inline-confirm" data-confirm-group="filters">
              {#if !confirmFilters}
                <button
                  id="clear-filter-cache-btn"
                  class="text-btn"
                  type="button"
                  onclick={() => {
                    confirmHistory = false;
                    confirmFilters = true;
                  }}
                >Clear cache</button>
              {:else}
                <div id="confirm-filters-actions" class="inline-confirm-actions">
                  <button id="confirm-filters-cancel" class="text-btn" type="button" onclick={() => (confirmFilters = false)}>Cancel</button>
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
                  >Confirm</button>
                </div>
              {/if}
            </div>
          </div>
        </div>
        <p id="data-status" class="settings-data-status" aria-live="polite">{dataStatus}</p>
      </div>
    </div>
  </div>
</section>
