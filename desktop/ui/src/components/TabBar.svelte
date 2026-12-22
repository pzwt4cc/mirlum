<script>
  import { tick, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import ChromeItem from "./ChromeItem.svelte";
  import WindowControls from "./WindowControls.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { closeContextMenu, openContextMenu } from "../lib/contextMenu.svelte.ts";
  import {
    INTERNAL_BOOKMARKS,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    TOOLBAR_DRAG_MIME,
    buildChromeContextMenu,
    buildLayoutEntries,
    clearTbDrag,
    internalPageForUrl,
    isHttpUrl,
    monogramChar,
    moveChromeItem,
    removeChromeItem,
    resolveChromeTarget,
    tabLabel,
    tbDrag,
  } from "../lib/utils.js";

  let {
    tabs = [],
    folders = [],
    activeTabId = null,
    tabPosition = "top",
    windowControlsMode = "full",
    lang = "en",
    nav = { url: "", loading: false, can_go_back: false, can_go_forward: false, zoom: 1 },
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
    tabBarLayout = ["tabs", "new-tab"],
    toolbarLayout = [],
    customizing = false,
    historyPopupOpen = false,
    onFocusAddress = () => {},
    onMenuChange = () => {},
    onCustomizeStart = () => {},
    onCustomizeDone = () => {},
    onUpdateLayouts = () => {},
    onUpdateSetting = () => {},
    onResetLayouts = () => {},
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
    onSuggestionsState = () => {},
    onToggleHistoryPopup = () => {},
  } = $props();

  let tabBarEl = $state(null);
  let urlbarItemRef = $state(null);
  let failedFavicons = $state({});
  let dragTabId = $state(null);
  let dragOverFolderId = $state(null);
  let dragOverRoot = $state(false);
  let dragFromIndex = $state(null);
  let dropIndex = $state(null);
  let dropSide = $state("before");
  let dropAtEnd = $state(false);
  let renamingFolderId = $state(null);
  let renameValue = $state("");
  let pendingRenameFolderId = $state(null);
  let renameInputEl = $state(null);

  let openFolderId = $state(null);
  let folderDropdownPos = $state({ x: 8, y: 36 });
  let folderDropdownEl = $state(null);
  let folderChipsEl = $state(null);

  let validFolderIds = $derived(new Set(folders.map((f) => f.id)));
  let rootTabs = $derived(tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id)));
  let openFolder = $derived(folders.find((f) => f.id === openFolderId) || null);
  let tabsByFolder = $derived.by(() => {
    const map = new Map();
    for (const tab of tabs) {
      if (tab.folder_id === null || !validFolderIds.has(tab.folder_id)) continue;
      let list = map.get(tab.folder_id);
      if (!list) {
        list = [];
        map.set(tab.folder_id, list);
      }
      list.push(tab);
    }
    return map;
  });
  let openFolderTabs = $derived(openFolder ? (tabsByFolder.get(openFolder.id) || []) : []);
  let tabLabels = $derived({
    newTab: t("newTab", lang),
    settings: t("settings", lang),
    downloads: t("downloads", lang),
    history: t("history", lang),
    bookmarks: t("bookmarks", lang),
  });
  let tabBarEntries = $derived(buildLayoutEntries(tabBarLayout));
  let hasFlexItem = $derived(tabBarLayout.some((k) => k === "spacer" || k === "urlbar"));
  let hasUrlbarInBar = $derived(tabBarLayout.includes("urlbar"));
  let downloadsAutoHidden = $derived(settings.downloads_button_mode === "auto" && downloads.length === 0);
  const tr = (key) => t(key, lang);

  $effect(() => {
    if (pendingRenameFolderId !== null && tabPosition === "left") {
      const target = folders.find((f) => f.id === pendingRenameFolderId);
      if (target) {
        pendingRenameFolderId = null;
        startFolderRename(target);
      }
    }
  });

  $effect(() => {
    if (!customizing) {
      untrack(() => clearBarDragState());
    }
  });

  function updateMenuState() {
    onMenuChange(openFolderId !== null);
  }

  export function hasOpenMenu() {
    return openFolderId !== null;
  }

  export function hideMenus() {
    closeContextMenu();
    const had = openFolderId !== null;
    openFolderId = null;
    if (had) updateMenuState();
  }

  export function handleEscape() {
    if (renamingFolderId !== null) {
      renamingFolderId = null;
      return true;
    }
    if (openFolderId !== null) {
      openFolderId = null;
      updateMenuState();
      return true;
    }
    return false;
  }

  export function handleOutsideClick(target) {
    if (
      openFolderId !== null &&
      folderDropdownEl &&
      !folderDropdownEl.contains(target) &&
      (!folderChipsEl || !folderChipsEl.contains(target))
    ) {
      openFolderId = null;
      updateMenuState();
    }
    urlbarItemRef?.handleOutsideClick(target);
  }

  export function focus() {
    urlbarItemRef?.focus();
  }

  export function hideSuggestions() {
    urlbarItemRef?.hideSuggestions();
  }

  export function isSuggestionsOpen() {
    return Boolean(urlbarItemRef?.isSuggestionsOpen());
  }

  export function closeZoomPopup() {
    return Boolean(urlbarItemRef?.closeZoomPopup());
  }

  export function createNewFolder() {
    invoke("folder_create", { name: t("defaultFolderName", lang) })
      .then((folder) => {
        if (folder && typeof folder.id === "number") {
          pendingRenameFolderId = folder.id;
        }
      })
      .catch(() => {});
  }

  function createNewTab(folderId = null) {
    invoke("tab_create", { url: null, folderId })
      .then(() => onFocusAddress())
      .catch(() => {});
  }

  function iconForInternal(url) {
    const page = internalPageForUrl(url || "");
    if (page === INTERNAL_SETTINGS) return "settings";
    if (page === INTERNAL_DOWNLOADS) return "download";
    if (page === INTERNAL_HISTORY) return "clock";
    if (page === INTERNAL_BOOKMARKS) return "star";
    return null;
  }

  async function startFolderRename(folder) {
    renamingFolderId = folder.id;
    renameValue = folder.name;
    await tick();
    renameInputEl?.focus();
    renameInputEl?.select();
  }

  function finishFolderRename(folderId, commit) {
    if (renamingFolderId !== folderId) return;
    renamingFolderId = null;
    const nextName = renameValue.trim();
    if (commit && nextName) {
      invoke("folder_rename", { id: folderId, name: nextName }).catch(() => {});
    }
  }

  function openTabContextMenu(tab, event) {
    event.stopPropagation();
    if (openFolderId !== null) {
      openFolderId = null;
      updateMenuState();
    }
    const items = [
      {
        id: "ctx-pin",
        label: tab.pinned ? t("unpinTab", lang) : t("pinTab", lang),
        action: () => invoke("tab_toggle_pin", { id: tab.id }).catch(() => {}),
      },
      {
        id: "ctx-dup",
        label: t("duplicateTab", lang),
        action: () => invoke("tab_duplicate", { id: tab.id }).catch(() => {}),
      },
    ];
    if (!tab.pinned && (folders.length > 0 || tab.folder_id !== null)) {
      items.push({ type: "label", label: t("folder", lang) });
      for (const folder of folders) {
        if (folder.id !== tab.folder_id) {
          items.push({
            label: folder.name,
            icon: "folder",
            action: () =>
              invoke("tab_move_to_folder", { tabId: tab.id, folderId: folder.id }).catch(() => {}),
          });
        }
      }
      if (tab.folder_id !== null) {
        items.push({
          label: t("removeFromFolder", lang),
          icon: "arrowRight",
          action: () =>
            invoke("tab_move_to_folder", { tabId: tab.id, folderId: null }).catch(() => {}),
        });
      }
    }
    items.push(
      { type: "separator" },
      {
        id: "ctx-close",
        label: t("closeTab", lang),
        disabled: Boolean(tab.pinned),
        danger: !tab.pinned,
        action: () => invoke("tab_close", { id: tab.id }).catch(() => {}),
      }
    );
    openContextMenu(event, items, { needsOverlay: tabPosition === "top" });
  }

  function openFolderContextMenu(folder, event) {
    event.stopPropagation();
    openContextMenu(
      event,
      [
        {
          label: t("newTabInFolder", lang),
          icon: "plus",
          action: () => createNewTab(folder.id),
        },
        {
          label: t("renameFolder", lang),
          icon: "pencil",
          action: () => startFolderRename(folder),
        },
        { type: "separator" },
        {
          label: t("deleteFolder", lang),
          icon: "trash",
          danger: true,
          action: () => invoke("folder_delete", { id: folder.id }).catch(() => {}),
        },
      ],
      { needsOverlay: false }
    );
  }

  function toggleFolderChip(folder, event) {
    event.stopPropagation();
    if (openFolderId === folder.id) {
      openFolderId = null;
      updateMenuState();
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    folderDropdownPos = {
      x: Math.max(8, Math.min(rect.left, window.innerWidth - 220)),
      y: rect.bottom + 4,
    };
    openFolderId = folder.id;
    updateMenuState();
  }

  function onDragStart(tab, event) {
    if (tab.pinned || tabPosition !== "left") {
      event.preventDefault();
      return;
    }
    dragTabId = tab.id;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(tab.id));
    }
  }

  function onDragEnd() {
    dragTabId = null;
    dragOverFolderId = null;
    dragOverRoot = false;
  }

  function dropOnFolder(folderId, event) {
    event.preventDefault();
    dragOverFolderId = null;
    if (dragTabId !== null) {
      const id = dragTabId;
      dragTabId = null;
      invoke("tab_move_to_folder", { tabId: id, folderId }).catch(() => {});
    }
  }

  function dropOnRoot(event) {
    event.preventDefault();
    dragOverRoot = false;
    if (dragTabId !== null) {
      const id = dragTabId;
      dragTabId = null;
      invoke("tab_move_to_folder", { tabId: id, folderId: null }).catch(() => {});
    }
  }

  function clearBarDragState() {
    dragFromIndex = null;
    dropIndex = null;
    dropSide = "before";
    dropAtEnd = false;
  }

  function isChromeDrag(event) {
    if (tbDrag.kind !== null && tbDrag.key !== "tabs") return true;
    const types = event.dataTransfer?.types;
    return Boolean(types && Array.from(types).includes(TOOLBAR_DRAG_MIME));
  }

  function startBarItemDrag(index, key, event) {
    if (!customizing || tabPosition !== "top" || key === "tabs") {
      event.preventDefault();
      return;
    }
    dragFromIndex = index;
    tbDrag.kind = "item";
    tbDrag.zone = "tab-bar";
    tbDrag.index = index;
    tbDrag.key = key;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(TOOLBAR_DRAG_MIME, `tab-bar:${index}`);
    }
  }

  function endBarItemDrag() {
    clearBarDragState();
    clearTbDrag();
  }

  function onBarItemDragOver(index, event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    dropAtEnd = false;
    dropIndex = index;
    dropSide = event.clientX < rect.left + rect.width / 2 ? "before" : "after";
  }

  function onBarItemDragLeave(index, event) {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    if (dropIndex === index) dropIndex = null;
  }

  function onBarItemDrop(index, event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    event.stopPropagation();
    const toIndex = dropSide === "after" ? index + 1 : index;
    const drag = { ...tbDrag };
    clearBarDragState();
    clearTbDrag();
    const next = moveChromeItem(tabBarLayout, toolbarLayout, drag, "tab-bar", toIndex);
    onUpdateLayouts(next.tab_bar_layout, next.toolbar_layout);
  }

  function onBarDragOver(event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    dropIndex = null;
    dropAtEnd = true;
  }

  function onBarDragLeave(event) {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    dropAtEnd = false;
  }

  function onBarDrop(event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    const drag = { ...tbDrag };
    clearBarDragState();
    clearTbDrag();
    const next = moveChromeItem(tabBarLayout, toolbarLayout, drag, "tab-bar", tabBarLayout.length);
    onUpdateLayouts(next.tab_bar_layout, next.toolbar_layout);
  }

  function removeBarItemAt(index) {
    const next = removeChromeItem(tabBarLayout, toolbarLayout, "tab-bar", index);
    onUpdateLayouts(next.tab_bar_layout, next.toolbar_layout);
  }

  function handleTabBarContextMenu(event) {
    if (tabPosition !== "top") return;
    const el = event.target instanceof Element ? event.target : null;
    if (el?.closest("input, textarea, [contenteditable='true'], .window-controls, .tab, .folder-chip, .zoom-popup, .suggestions")) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    urlbarItemRef?.hideSuggestions();
    urlbarItemRef?.closeZoomPopup();
    if (openFolderId !== null) {
      openFolderId = null;
      updateMenuState();
    }
    const x = event.clientX;
    const y = 38;
    let hitKey = null;
    let hitIndex = null;
    if (!customizing) {
      const hit = resolveChromeTarget(el, tabBarEl, tabBarLayout);
      if (hit) {
        hitKey = hit.key;
        hitIndex = hit.index;
      }
    } else {
      const itemEl = el?.closest(".tb-edit-item");
      if (itemEl) {
        hitKey = itemEl.getAttribute("data-tb-key");
        const rawIdx = Number(itemEl.getAttribute("data-tb-index"));
        hitIndex = Number.isFinite(rawIdx) ? rawIdx : null;
      }
    }
    const items = buildChromeContextMenu({
      key: hitKey,
      index: hitIndex,
      isEditing: customizing,
      settings,
      tr,
      onCustomizeStart,
      onCustomizeDone,
      onRemove: removeBarItemAt,
      onReset: onResetLayouts,
      onUpdateSetting,
    });
    openContextMenu({ x, y }, items, { needsOverlay: true });
  }
</script>

{#snippet tabRow(tab)}
  <div
    class={["tab", tab.id === activeTabId && "active", tab.pinned && "pinned", dragTabId === tab.id && "dragging"]}
    role="tab"
    tabindex="0"
    aria-selected={tab.id === activeTabId}
    title={tabLabel(tab, tabLabels)}
    draggable={!tab.pinned && tabPosition === "left"}
    onclick={() => {
      if (tab.id !== activeTabId) invoke("tab_switch", { id: tab.id }).catch(() => {});
    }}
    onkeydown={(event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        if (tab.id !== activeTabId) invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    }}
    onauxclick={(event) => {
      if (event.button === 1 && !tab.pinned) {
        event.preventDefault();
        invoke("tab_close", { id: tab.id }).catch(() => {});
      }
    }}
    oncontextmenu={(event) => openTabContextMenu(tab, event)}
    ondragstart={(event) => onDragStart(tab, event)}
    ondragend={onDragEnd}
  >
    <span class="tab-icon">
      {#if tab.pinned}
        <span class="tab-pin-dot"></span>
      {:else if iconForInternal(tab.url)}
        <Icon name={iconForInternal(tab.url)} />
      {:else if tab.favicon && isHttpUrl(tab.favicon) && !failedFavicons[`${tab.id}|${tab.favicon}`]}
        <img
          class="tab-favicon"
          alt=""
          src={tab.favicon}
          onerror={() => {
            const key = `${tab.id}|${tab.favicon}`;
            failedFavicons = { ...failedFavicons, [key]: true };
          }}
        />
      {:else if isHttpUrl(tab.url)}
        {#if monogramChar(tab.url)}
          <span class="tab-monogram">{monogramChar(tab.url)}</span>
        {:else}
          <Icon name="globe" />
        {/if}
      {:else}
        <Icon name="compass" />
      {/if}
    </span>
    <span class="tab-title">{tabLabel(tab, tabLabels)}</span>
    {#if !tab.pinned}
      <button
        class="tab-close"
        type="button"
        aria-label={t("closeTab", lang)}
        onclick={(event) => {
          event.stopPropagation();
          invoke("tab_close", { id: tab.id }).catch(() => {});
        }}
      >
        <Icon name="close" />
      </button>
    {/if}
  </div>
{/snippet}

{#snippet topTabsAnchor()}
  <div id="folder-chips" class="folder-chips" aria-label={t("folders", lang)} hidden={folders.length === 0} bind:this={folderChipsEl}>
    {#each folders as folder (folder.id)}
      <button
        type="button"
        class={["folder-chip", (tabsByFolder.get(folder.id) || []).some((tab) => tab.id === activeTabId) && "has-active", openFolderId === folder.id && "open"]}
        data-folder-id={folder.id}
        onclick={(event) => toggleFolderChip(folder, event)}
      >
        <Icon name="folder" />
        <span class="folder-chip-name">{folder.name}</span>
        {#if (tabsByFolder.get(folder.id) || []).length > 0}
          <span class="folder-chip-count">{(tabsByFolder.get(folder.id) || []).length}</span>
        {/if}
      </button>
    {/each}
  </div>

  <div id="tab-list" class="tab-list" role="tablist" data-tauri-drag-region="">
    {#each rootTabs as tab (tab.id)}
      {@render tabRow(tab)}
    {/each}
  </div>
{/snippet}

<nav
  class={["tab-bar", customizing && tabPosition === "top" && "customizing", hasUrlbarInBar && "has-urlbar", hasFlexItem && "has-flex-item"]}
  aria-label={t("tabs", lang)}
  bind:this={tabBarEl}
  oncontextmenu={handleTabBarContextMenu}
  ondragover={onBarDragOver}
  ondragleave={onBarDragLeave}
  ondrop={onBarDrop}
>
  {#if tabPosition === "left"}
    <div class="sidebar-header" data-tauri-drag-region>
      <span class="sidebar-brand" data-tauri-drag-region>Mirlum</span>
      <div class="sidebar-actions">
        <button id="sidebar-new-folder-btn" class="icon-btn" type="button" aria-label={t("newFolder", lang)} title={t("newFolder", lang)} onclick={createNewFolder}>
          <Icon name="folderPlus" />
        </button>
        <button id="sidebar-new-tab-btn" class="icon-btn" type="button" aria-label={t("newTab", lang)} title={t("newTab", lang)} onclick={() => createNewTab()}>
          <Icon name="plus" />
        </button>
      </div>
    </div>

    <div id="folder-chips" class="folder-chips" aria-label={t("folders", lang)} hidden bind:this={folderChipsEl}></div>

    <div id="tab-list" class="tab-list" role="tablist">
      {#each folders as folder (folder.id)}
        <div class={["folder-group", folder.collapsed && "collapsed"]}>
          <div
            class={["folder-header", dragOverFolderId === folder.id && "drag-over"]}
            role="button"
            tabindex="0"
            onclick={() => {
              if (renamingFolderId !== folder.id) {
                invoke("folder_toggle", { id: folder.id }).catch(() => {});
              }
            }}
            onkeydown={(event) => {
              if ((event.key === "Enter" || event.key === " ") && renamingFolderId !== folder.id) {
                event.preventDefault();
                invoke("folder_toggle", { id: folder.id }).catch(() => {});
              }
            }}
            ondragover={(event) => {
              if (dragTabId === null) return;
              event.preventDefault();
              dragOverFolderId = folder.id;
            }}
            ondragleave={() => {
              if (dragOverFolderId === folder.id) dragOverFolderId = null;
            }}
            ondrop={(event) => dropOnFolder(folder.id, event)}
            oncontextmenu={(event) => {
              if (renamingFolderId === folder.id) return;
              openFolderContextMenu(folder, event);
            }}
          >
            <span class="folder-chevron">
              <Icon name="chevronDown" />
            </span>
            <span class="folder-icon">
              <Icon name={folder.collapsed ? "folder" : "folderOpen"} />
            </span>
            {#if renamingFolderId === folder.id}
              <input
                class="folder-rename-input"
                type="text"
                maxlength="60"
                bind:this={renameInputEl}
                bind:value={renameValue}
                onclick={(event) => event.stopPropagation()}
                onkeydown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    finishFolderRename(folder.id, true);
                  } else if (event.key === "Escape") {
                    event.preventDefault();
                    event.stopPropagation();
                    finishFolderRename(folder.id, false);
                  }
                }}
                onblur={() => finishFolderRename(folder.id, true)}
              />
            {:else}
              <span
                class="folder-name"
                role="presentation"
                ondblclick={(event) => {
                  event.stopPropagation();
                  startFolderRename(folder);
                }}
              >{folder.name}</span>
            {/if}
            <span class="folder-count">{(tabsByFolder.get(folder.id) || []).length}</span>
            <div class="folder-actions">
              <button
                class="icon-btn folder-action-btn"
                type="button"
                title={t("newTabInFolder", lang)}
                aria-label={t("newTabInFolder", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  createNewTab(folder.id);
                }}
              >
                <Icon name="plus" />
              </button>
              <button
                class="icon-btn folder-action-btn"
                type="button"
                title={t("renameFolder", lang)}
                aria-label={t("renameFolder", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  startFolderRename(folder);
                }}
              >
                <Icon name="pencil" />
              </button>
              <button
                class="icon-btn folder-action-btn"
                type="button"
                title={t("deleteFolder", lang)}
                aria-label={t("deleteFolder", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  invoke("folder_delete", { id: folder.id }).catch(() => {});
                }}
              >
                <Icon name="trash" />
              </button>
            </div>
          </div>
          <div class="folder-children">
            <div class="folder-children-inner">
              <div class="folder-tabs">
                {#each tabsByFolder.get(folder.id) || [] as tab (tab.id)}
                  {@render tabRow(tab)}
                {/each}
              </div>
            </div>
          </div>
        </div>
      {/each}

      {#each rootTabs as tab (tab.id)}
        {@render tabRow(tab)}
      {/each}

      {#if folders.length > 0}
        <div
          class={["sidebar-root-drop", dragOverRoot && "drag-over"]}
          role="presentation"
          ondragover={(event) => {
            if (dragTabId === null) return;
            event.preventDefault();
            dragOverRoot = true;
          }}
          ondragleave={() => (dragOverRoot = false)}
          ondrop={dropOnRoot}
        ></div>
      {/if}
    </div>
  {:else}
    {#each tabBarEntries as entry (entry.uid)}
      {#if customizing}
        <div
          class={[
            "tb-edit-item",
            entry.key === "tabs" && "tb-tabs-anchor",
            entry.key === "urlbar" && "is-urlbar",
            entry.key === "spacer" && "is-spacer in-tabbar",
            entry.key === "downloads" && downloadsAutoHidden && "tb-auto-hidden",
            dragFromIndex === entry.index && "dragging",
            dropIndex === entry.index && dropSide === "before" && "drop-before",
            dropIndex === entry.index && dropSide === "after" && "drop-after",
          ]}
          data-tb-key={entry.key}
          data-tb-index={entry.index}
          data-tb-zone="tab-bar"
          title={entry.key === "downloads" && downloadsAutoHidden ? t("autoHiddenHint", lang) : undefined}
          role="listitem"
          draggable={entry.key !== "tabs"}
          ondragstart={(event) => startBarItemDrag(entry.index, entry.key, event)}
          ondragover={(event) => onBarItemDragOver(entry.index, event)}
          ondragleave={(event) => onBarItemDragLeave(entry.index, event)}
          ondrop={(event) => onBarItemDrop(entry.index, event)}
          ondragend={endBarItemDrag}
        >
          {#if entry.key === "tabs"}
            {@render topTabsAnchor()}
          {:else if entry.key === "urlbar"}
            <ChromeItem
              bind:this={urlbarItemRef}
              itemKey="urlbar"
              zone="tab-bar"
              {nav}
              {tabs}
              {history}
              {bookmarks}
              {downloads}
              {settings}
              {activeInternalPage}
              {activeTabId}
              {lang}
              {customizing}
              {historyPopupOpen}
              {onOpenUrl}
              {onOpenInternal}
              {onCreateNewTab}
              {onNewFolder}
              {onToggleTabPosition}
              {onToggleAdblock}
              {onToggleBookmark}
              {onZoomStep}
              {onResetZoom}
              {onZoomPopupChange}
              {onSuggestionsState}
              {onToggleHistoryPopup}
            />
          {:else}
            <ChromeItem
              itemKey={entry.key}
              zone="tab-bar"
              {nav}
              {tabs}
              {history}
              {bookmarks}
              {downloads}
              {settings}
              {activeInternalPage}
              {activeTabId}
              {lang}
              {customizing}
              {historyPopupOpen}
              {onOpenUrl}
              {onOpenInternal}
              {onCreateNewTab}
              {onNewFolder}
              {onToggleTabPosition}
              {onToggleAdblock}
              {onToggleBookmark}
              {onZoomStep}
              {onResetZoom}
              {onZoomPopupChange}
              {onSuggestionsState}
              {onToggleHistoryPopup}
            />
          {/if}
          {#if entry.key !== "tabs" && entry.key !== "urlbar"}
            <button
              class="tb-remove-btn"
              type="button"
              tabindex="-1"
              title={t("removeFromToolbar", lang)}
              aria-label={t("removeFromToolbar", lang)}
              onclick={(event) => {
                event.stopPropagation();
                removeBarItemAt(entry.index);
              }}
            >
              <Icon name="close" />
            </button>
          {/if}
        </div>
      {:else if entry.key === "tabs"}
        {@render topTabsAnchor()}
      {:else if entry.key === "urlbar"}
        <ChromeItem
          bind:this={urlbarItemRef}
          itemKey="urlbar"
          zone="tab-bar"
          {nav}
          {tabs}
          {history}
          {bookmarks}
          {downloads}
          {settings}
          {activeInternalPage}
          {activeTabId}
          {lang}
          {customizing}
          {historyPopupOpen}
          {onOpenUrl}
          {onOpenInternal}
          {onCreateNewTab}
          {onNewFolder}
          {onToggleTabPosition}
          {onToggleAdblock}
          {onToggleBookmark}
          {onZoomStep}
          {onResetZoom}
          {onZoomPopupChange}
          {onSuggestionsState}
          {onToggleHistoryPopup}
        />
      {:else if !(entry.key === "downloads" && downloadsAutoHidden)}
        <ChromeItem
          itemKey={entry.key}
          zone="tab-bar"
          {nav}
          {tabs}
          {history}
          {bookmarks}
          {downloads}
          {settings}
          {activeInternalPage}
          {activeTabId}
          {lang}
          {customizing}
          {historyPopupOpen}
          {onOpenUrl}
          {onOpenInternal}
          {onCreateNewTab}
          {onNewFolder}
          {onToggleTabPosition}
          {onToggleAdblock}
          {onToggleBookmark}
          {onZoomStep}
          {onResetZoom}
          {onZoomPopupChange}
          {onSuggestionsState}
          {onToggleHistoryPopup}
        />
      {/if}
    {/each}

    <div
      class={["titlebar-drag", hasFlexItem && "compact", customizing && dropAtEnd && "drop-end"]}
      data-tauri-drag-region={customizing ? undefined : ""}
      aria-hidden="true"
    ></div>

    <WindowControls mode={windowControlsMode} {lang} />
  {/if}
</nav>

{#if openFolder}
  <div
    id="folder-dropdown"
    class="popover-menu folder-dropdown"
    role="menu"
    bind:this={folderDropdownEl}
    style:left={`${folderDropdownPos.x}px`}
    style:top={`${folderDropdownPos.y}px`}
  >
    <div class="ctx-label">{openFolder.name}</div>
    {#each openFolderTabs as tab (tab.id)}
      <button
        class="ctx-item"
        type="button"
        role="menuitem"
        onclick={() => {
          hideMenus();
          invoke("tab_switch", { id: tab.id }).catch(() => {});
        }}
      >
        <Icon name="tab" />
        <span class="ctx-item-label">{tabLabel(tab, tabLabels)}</span>
      </button>
    {/each}
    <div class="ctx-divider"></div>
    <button
      class="ctx-item"
      type="button"
      role="menuitem"
      onclick={() => {
        const fid = openFolder.id;
        hideMenus();
        createNewTab(fid);
      }}
    >
      <Icon name="plus" />
      <span class="ctx-item-label">{t("newTabInFolder", lang)}</span>
    </button>
    <button
      class="ctx-item"
      type="button"
      role="menuitem"
      onclick={() => {
        const fid = openFolder.id;
        hideMenus();
        invoke("folder_delete", { id: fid }).catch(() => {});
      }}
    >
      <Icon name="trash" />
      <span class="ctx-item-label">{t("deleteFolder", lang)}</span>
    </button>
  </div>
{/if}
