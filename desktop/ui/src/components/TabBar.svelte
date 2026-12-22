<script>
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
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
    clearTbDrag,
    internalPageForUrl,
    tbDrag,
    isHttpUrl,
    monogramChar,
    tabLabel,
  } from "../lib/utils.js";

  let {
    tabs = [],
    folders = [],
    activeTabId = null,
    tabPosition = "top",
    windowControlsMode = "full",
    lang = "en",
    newTabPosition = "tabs-end",
    customizing = false,
    onFocusAddress = () => {},
    onMenuChange = () => {},
    onCustomizeStart = () => {},
    onCustomizeDone = () => {},
    onMoveNewTab = () => {},
  } = $props();

  let failedFavicons = $state({});
  let dragTabId = $state(null);
  let dragOverFolderId = $state(null);
  let dragOverRoot = $state(false);
  let newTabDropZone = $state(null);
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

  $effect(() => {
    if (pendingRenameFolderId !== null && tabPosition === "left") {
      const target = folders.find((f) => f.id === pendingRenameFolderId);
      if (target) {
        pendingRenameFolderId = null;
        startFolderRename(target);
      }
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

  function startNewTabDrag(event) {
    if (!customizing || tabPosition !== "top") {
      event.preventDefault();
      return;
    }
    tbDrag.kind = "tabbar-newtab";
    tbDrag.key = "new-tab";
    tbDrag.index = null;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(TOOLBAR_DRAG_MIME, "nt:bar");
    }
  }

  function endNewTabDrag() {
    newTabDropZone = null;
    clearTbDrag();
  }

  function onNewTabSlotDragOver(zone, event) {
    if (!customizing || tbDrag.key !== "new-tab") return;
    event.preventDefault();
    newTabDropZone = zone;
  }

  function onNewTabSlotDrop(zone, event) {
    if (!customizing || tbDrag.key !== "new-tab") return;
    event.preventDefault();
    newTabDropZone = null;
    clearTbDrag();
    onMoveNewTab(zone);
  }

  function openNewTabContextMenu(event) {
    if (!customizing) {
      openContextMenu(
        event,
        [
          {
            id: "newtab-ctx-customize",
            label: t("customizeToolbar", lang),
            icon: "pencil",
            action: () => onCustomizeStart(),
          },
        ],
        { needsOverlay: true }
      );
      return;
    }
    const moveItem =
      newTabPosition === "right"
        ? {
            id: "newtab-ctx-tabs-end",
            label: t("moveAfterTabs", lang),
            icon: "chevronLeft",
            action: () => onMoveNewTab("tabs-end"),
          }
        : {
            id: "newtab-ctx-right",
            label: t("moveRightEdge", lang),
            icon: "chevronRight",
            action: () => onMoveNewTab("right"),
          };
    openContextMenu(
      event,
      [
        moveItem,
        {
          id: "newtab-ctx-toolbar",
          label: t("moveToToolbar", lang),
          icon: "chevronDown",
          action: () => onMoveNewTab("toolbar"),
        },
        { type: "separator" },
        {
          id: "newtab-ctx-done",
          label: t("done", lang),
          icon: "check",
          action: () => onCustomizeDone(),
        },
      ],
      { needsOverlay: true }
    );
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

<nav class="tab-bar" aria-label={t("tabs", lang)}>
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

  <div id="folder-chips" class="folder-chips" aria-label={t("folders", lang)} hidden={tabPosition !== "top" || folders.length === 0} bind:this={folderChipsEl}>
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

  <div id="tab-list" class="tab-list" role="tablist" data-tauri-drag-region={tabPosition === "top" ? "" : undefined}>
    {#if tabPosition === "left"}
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
    {:else}
      {#each rootTabs as tab (tab.id)}
        {@render tabRow(tab)}
      {/each}
    {/if}
  </div>

  {#if tabPosition === "top"}
    {#if newTabPosition === "tabs-end"}
      <button
        id="new-tab-btn"
        class={["icon-btn new-tab-btn", customizing && "tb-tabbar-edit"]}
        type="button"
        aria-label={t("newTab", lang)}
        title={t("newTab", lang)}
        draggable={customizing}
        ondragstart={startNewTabDrag}
        ondragend={endNewTabDrag}
        oncontextmenu={openNewTabContextMenu}
        onclick={() => {
          if (!customizing) createNewTab();
        }}
      >
        <Icon name="plus" />
      </button>
    {:else if customizing}
      <div
        class={["new-tab-drop-slot", newTabDropZone === "tabs-end" && "drag-over"]}
        role="presentation"
        title={t("dropAfterTabs", lang)}
        ondragover={(event) => onNewTabSlotDragOver("tabs-end", event)}
        ondragleave={() => {
          if (newTabDropZone === "tabs-end") newTabDropZone = null;
        }}
        ondrop={(event) => onNewTabSlotDrop("tabs-end", event)}
      ></div>
    {/if}

    <div class="titlebar-drag" data-tauri-drag-region={customizing ? undefined : ""} aria-hidden="true"></div>

    {#if newTabPosition === "right"}
      <button
        id="new-tab-btn"
        class={["icon-btn new-tab-btn", customizing && "tb-tabbar-edit"]}
        type="button"
        aria-label={t("newTab", lang)}
        title={t("newTab", lang)}
        draggable={customizing}
        ondragstart={startNewTabDrag}
        ondragend={endNewTabDrag}
        oncontextmenu={openNewTabContextMenu}
        onclick={() => {
          if (!customizing) createNewTab();
        }}
      >
        <Icon name="plus" />
      </button>
    {:else if customizing}
      <div
        class={["new-tab-drop-slot", newTabDropZone === "right" && "drag-over"]}
        role="presentation"
        title={t("dropRightEdge", lang)}
        ondragover={(event) => onNewTabSlotDragOver("right", event)}
        ondragleave={() => {
          if (newTabDropZone === "right") newTabDropZone = null;
        }}
        ondrop={(event) => onNewTabSlotDrop("right", event)}
      ></div>
    {/if}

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
