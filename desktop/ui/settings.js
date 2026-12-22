import { createCustomSelect } from "./dropdown.js";

export const SEARCH_ENGINES = [
  { value: "duckduckgo", label: "DuckDuckGo" },
  { value: "brave", label: "Brave" },
  { value: "google", label: "Google" },
  { value: "startpage", label: "Startpage" },
];

export function createSettingsController({
  chrome,
  invoke,
  tabPositionBtn,
  adblockBtn,
  isSettingsOpen,
  onTabPositionApplied,
  onAddressSuggestionsModeApplied,
  onNewtabSuggestionsChanged,
  onHistoryCleared,
}) {
  const settingsTabTop = document.getElementById("settings-tab-top");
  const settingsTabLeft = document.getElementById("settings-tab-left");
  const settingsSuggestFull = document.getElementById("settings-suggest-full");
  const settingsSuggestCompact = document.getElementById("settings-suggest-compact");
  const newtabSuggestionsToggle = document.getElementById("newtab-suggestions-toggle");
  const dataStatus = document.getElementById("data-status");
  const settingsNavBtns = Array.from(document.querySelectorAll(".settings-nav-btn"));
  const settingsPanes = Array.from(document.querySelectorAll("[data-settings-pane]"));
  const searchEngineRoot = document.getElementById("search-engine-select");
  const searchEngineTrigger = document.getElementById("search-engine-trigger");
  const searchEngineValue = document.getElementById("search-engine-value");
  const searchEngineMenu = document.getElementById("search-engine-menu");
  const confirmHistoryActions = document.getElementById("confirm-history-actions");
  const confirmHistoryCancel = document.getElementById("confirm-history-cancel");
  const confirmHistoryYes = document.getElementById("confirm-history-yes");
  const confirmFiltersActions = document.getElementById("confirm-filters-actions");
  const confirmFiltersCancel = document.getElementById("confirm-filters-cancel");
  const confirmFiltersYes = document.getElementById("confirm-filters-yes");
  const homePageInput = document.getElementById("home-page-input");
  const restoreSessionToggle = document.getElementById("restore-session-toggle");
  const adblockEnabledToggle = document.getElementById("adblock-enabled-toggle");
  const filterListsInfo = document.getElementById("filter-lists-info");
  const refreshFiltersBtn = document.getElementById("refresh-filters-btn");
  const filtersStatus = document.getElementById("filters-status");
  const settingsClearHistoryBtn = document.getElementById("settings-clear-history-btn");
  const clearFilterCacheBtn = document.getElementById("clear-filter-cache-btn");
  const customFiltersInput = document.getElementById("custom-filters-input");
  const saveCustomBtn = document.getElementById("save-custom-btn");

  let tabPosition = "top";
  let adblockEnabled = true;
  let addressSuggestionsMode = "full";
  let newtabSuggestionsEnabled = true;
  let activeCategory = "appearance";

  const searchEngineControl = createCustomSelect({
    root: searchEngineRoot,
    trigger: searchEngineTrigger,
    valueEl: searchEngineValue,
    menu: searchEngineMenu,
    options: SEARCH_ENGINES,
    onChange: (next) => {
      invoke("update_settings", { patch: { search_engine: next } })
        .then(applySettings)
        .catch(() => {});
    },
  });

  function resetInlineConfirm() {
    confirmHistoryActions.hidden = true;
    settingsClearHistoryBtn.hidden = false;
    confirmFiltersActions.hidden = true;
    clearFilterCacheBtn.hidden = false;
  }

  function applyTabPosition(position) {
    const next = position === "left" ? "left" : "top";
    const changed = next !== tabPosition;
    tabPosition = next;
    chrome.dataset.tabPosition = tabPosition;
    const isLeft = tabPosition === "left";
    tabPositionBtn.classList.toggle("active", isLeft);
    tabPositionBtn.setAttribute("aria-pressed", String(isLeft));
    tabPositionBtn.setAttribute("aria-label", isLeft ? "Switch to top tabs" : "Switch to sidebar tabs");
    tabPositionBtn.title = isLeft ? "Top tabs" : "Sidebar tabs";
    settingsTabTop.classList.toggle("active", !isLeft);
    settingsTabTop.setAttribute("aria-pressed", String(!isLeft));
    settingsTabLeft.classList.toggle("active", isLeft);
    settingsTabLeft.setAttribute("aria-pressed", String(isLeft));
    if (changed && onTabPositionApplied) {
      onTabPositionApplied(next);
    }
  }

  function applyAddressSuggestionsMode(mode) {
    const next = mode === "compact" ? "compact" : "full";
    addressSuggestionsMode = next;
    chrome.dataset.suggestionsMode = next;
    const isCompact = next === "compact";
    settingsSuggestFull.classList.toggle("active", !isCompact);
    settingsSuggestFull.setAttribute("aria-pressed", String(!isCompact));
    settingsSuggestCompact.classList.toggle("active", isCompact);
    settingsSuggestCompact.setAttribute("aria-pressed", String(isCompact));
    if (onAddressSuggestionsModeApplied) {
      onAddressSuggestionsModeApplied(next);
    }
  }

  function setCategory(category) {
    activeCategory = category;
    searchEngineControl.close();
    resetInlineConfirm();
    for (const btn of settingsNavBtns) {
      const active = btn.dataset.settingsTab === category;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-selected", String(active));
    }
    for (const pane of settingsPanes) {
      pane.hidden = pane.dataset.settingsPane !== category;
    }
  }

  function applySettings(settings) {
    if (!settings) return;
    if (settings.tab_position) {
      applyTabPosition(settings.tab_position);
    }
    if (settings.address_suggestions_mode) {
      applyAddressSuggestionsMode(settings.address_suggestions_mode);
    }
    if (typeof settings.newtab_suggestions_enabled === "boolean") {
      newtabSuggestionsEnabled = settings.newtab_suggestions_enabled;
      newtabSuggestionsToggle.checked = newtabSuggestionsEnabled;
      if (onNewtabSuggestionsChanged) {
        onNewtabSuggestionsChanged(newtabSuggestionsEnabled);
      }
    }
    if (settings.search_engine) {
      searchEngineControl.setValue(settings.search_engine);
    }
    if (typeof settings.home_page === "string" && document.activeElement !== homePageInput) {
      homePageInput.value = settings.home_page;
    }
    if (typeof settings.restore_session === "boolean") {
      restoreSessionToggle.checked = settings.restore_session;
    }
    if (typeof settings.adblock_enabled === "boolean") {
      adblockEnabled = settings.adblock_enabled;
      adblockEnabledToggle.checked = adblockEnabled;
      adblockBtn.classList.toggle("active", adblockEnabled);
      adblockBtn.setAttribute("aria-pressed", String(adblockEnabled));
      adblockBtn.title = adblockEnabled ? "Ad blocker on" : "Ad blocker off";
    }
  }

  function loadFilterListsInfo() {
    invoke("get_filter_lists_info")
      .then((lists) => {
        filterListsInfo.replaceChildren();
        if (!Array.isArray(lists) || lists.length === 0) {
          const empty = document.createElement("span");
          empty.className = "settings-status";
          empty.textContent = "Built-in defaults only";
          filterListsInfo.append(empty);
          return;
        }
        for (const item of lists) {
          const pill = document.createElement("span");
          pill.className = "filter-pill";
          const kb = Math.max(1, Math.round((item.bytes || 0) / 1024));
          pill.textContent = `${item.name} (${kb} KB)`;
          filterListsInfo.append(pill);
        }
      })
      .catch(() => {});
  }

  function applyFilterStatus(status) {
    if (!status) return;
    const busy = Boolean(status.busy);
    refreshFiltersBtn.disabled = busy;
    saveCustomBtn.disabled = busy;
    filtersStatus.textContent = status.message || "";
    if (activeCategory === "data") {
      dataStatus.textContent = status.message || "";
    }
    if (!busy && isSettingsOpen()) {
      loadFilterListsInfo();
    }
  }

  function onOpened() {
    loadFilterListsInfo();
    invoke("get_custom_filters")
      .then((text) => {
        customFiltersInput.value = typeof text === "string" ? text : "";
      })
      .catch(() => {});
  }

  function onClosed() {
    searchEngineControl.close();
    resetInlineConfirm();
  }

  function handleEscape() {
    if (searchEngineControl.isOpen()) {
      searchEngineControl.close();
      return true;
    }
    if (!confirmHistoryActions.hidden || !confirmFiltersActions.hidden) {
      resetInlineConfirm();
      return true;
    }
    return false;
  }

  function handleOutsideClick(target) {
    if (searchEngineControl.isOpen() && !searchEngineControl.contains(target)) {
      searchEngineControl.close();
    }
  }

  tabPositionBtn.addEventListener("click", () => {
    const next = tabPosition === "left" ? "top" : "left";
    invoke("update_settings", { patch: { tab_position: next } })
      .then(applySettings)
      .catch(() => {});
  });

  adblockBtn.addEventListener("click", () => {
    invoke("update_settings", { patch: { adblock_enabled: !adblockEnabled } })
      .then(applySettings)
      .catch(() => {});
  });

  settingsTabTop.addEventListener("click", () => {
    invoke("update_settings", { patch: { tab_position: "top" } })
      .then(applySettings)
      .catch(() => {});
  });

  settingsTabLeft.addEventListener("click", () => {
    invoke("update_settings", { patch: { tab_position: "left" } })
      .then(applySettings)
      .catch(() => {});
  });

  settingsSuggestFull.addEventListener("click", () => {
    invoke("update_settings", { patch: { address_suggestions_mode: "full" } })
      .then(applySettings)
      .catch(() => {});
  });

  settingsSuggestCompact.addEventListener("click", () => {
    invoke("update_settings", { patch: { address_suggestions_mode: "compact" } })
      .then(applySettings)
      .catch(() => {});
  });

  newtabSuggestionsToggle.addEventListener("change", () => {
    invoke("update_settings", { patch: { newtab_suggestions_enabled: newtabSuggestionsToggle.checked } })
      .then(applySettings)
      .catch(() => {});
  });

  for (const btn of settingsNavBtns) {
    btn.addEventListener("click", () => setCategory(btn.dataset.settingsTab));
  }

  homePageInput.addEventListener("change", () => {
    invoke("update_settings", { patch: { home_page: homePageInput.value.trim() } })
      .then(applySettings)
      .catch(() => {});
  });

  restoreSessionToggle.addEventListener("change", () => {
    invoke("update_settings", { patch: { restore_session: restoreSessionToggle.checked } })
      .then(applySettings)
      .catch(() => {});
  });

  adblockEnabledToggle.addEventListener("change", () => {
    invoke("update_settings", { patch: { adblock_enabled: adblockEnabledToggle.checked } })
      .then(applySettings)
      .catch(() => {});
  });

  settingsClearHistoryBtn.addEventListener("click", () => {
    resetInlineConfirm();
    settingsClearHistoryBtn.hidden = true;
    confirmHistoryActions.hidden = false;
  });

  confirmHistoryCancel.addEventListener("click", resetInlineConfirm);
  confirmHistoryYes.addEventListener("click", () => {
    resetInlineConfirm();
    invoke("history_clear")
      .then((snap) => {
        if (onHistoryCleared) onHistoryCleared(snap);
        dataStatus.textContent = "History cleared";
      })
      .catch(() => {});
  });

  clearFilterCacheBtn.addEventListener("click", () => {
    resetInlineConfirm();
    clearFilterCacheBtn.hidden = true;
    confirmFiltersActions.hidden = false;
  });

  confirmFiltersCancel.addEventListener("click", resetInlineConfirm);
  confirmFiltersYes.addEventListener("click", () => {
    resetInlineConfirm();
    invoke("clear_filter_cache").catch((err) => {
      const msg = String(err);
      dataStatus.textContent = msg;
      applyFilterStatus({ busy: false, message: msg });
    });
  });

  refreshFiltersBtn.addEventListener("click", () => {
    invoke("refresh_filters").catch((err) => {
      applyFilterStatus({ busy: false, message: String(err) });
    });
  });

  saveCustomBtn.addEventListener("click", () => {
    invoke("save_custom_filters", { content: customFiltersInput.value }).catch((err) => {
      applyFilterStatus({ busy: false, message: String(err) });
    });
  });

  setCategory(activeCategory);

  return {
    applySettings,
    applyTabPosition,
    applyFilterStatus,
    onOpened,
    onClosed,
    handleEscape,
    handleOutsideClick,
    getTabPosition: () => tabPosition,
    getAddressSuggestionsMode: () => addressSuggestionsMode,
    isNewtabSuggestionsEnabled: () => newtabSuggestionsEnabled,
  };
}
