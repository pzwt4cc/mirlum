<script>
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import WindowControls from "./WindowControls.svelte";
  import { invoke } from "../lib/api.js";
  import {
    INTERNAL_BOOKMARKS,
    INTERNAL_DOWNLOADS,
    INTERNAL_HISTORY,
    INTERNAL_SETTINGS,
    internalPageForUrl,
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
    onFocusAddress = () => {},
    onMenuChange = () => {},
  } = $props();

  let failedFavicons = $state({});
  let dragTabId = $state(null);
  let dragOverFolderId = $state(null);
  let dragOverRoot = $state(false);
  let renamingFolderId = $state(null);
  let renameValue = $state("");
  let pendingRenameFolderId = $state(null);
  let renameInputEl = $state(null);

  let contextMenuTab = $state(null);
  let contextMenuPos = $state({ x: 8, y: 36 });
  let contextMenuEl = $state(null);

  let openFolderId = $state(null);
  let folderDropdownPos = $state({ x: 8, y: 36 });
  let folderDropdownEl = $state(null);
  let folderChipsEl = $state(null);

  let validFolderIds = $derived(new Set(folders.map((f) => f.id)));
  let rootTabs = $derived(tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id)));
  let openFolder = $derived(folders.find((f) => f.id === openFolderId) || null);
  let openFolderTabs = $derived(openFolder ? tabs.filter((t) => t.folder_id === openFolder.id) : []);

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
    onMenuChange(contextMenuTab !== null || openFolderId !== null);
  }

  export function hasOpenMenu() {
    return contextMenuTab !== null || openFolderId !== null;
  }

  export function hideMenus() {
    const had = contextMenuTab !== null || openFolderId !== null;
    contextMenuTab = null;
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
    if (contextMenuTab !== null) {
      contextMenuTab = null;
      updateMenuState();
      return true;
    }
    return false;
  }

  export function handleOutsideClick(target) {
    if (contextMenuTab !== null && contextMenuEl && !contextMenuEl.contains(target)) {
      contextMenuTab = null;
      updateMenuState();
    }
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
    invoke("folder_create", { name: "New Folder" })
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

  async function openTabContextMenu(tab, x, y) {
    openFolderId = null;
    contextMenuTab = tab;
    contextMenuPos = { x, y };
    updateMenuState();
    await tick();
    const menuW = Math.max(180, contextMenuEl?.offsetWidth || 180);
    const menuH = Math.max(120, contextMenuEl?.offsetHeight || 160);
    contextMenuPos = {
      x: Math.min(x, Math.max(8, window.innerWidth - menuW - 8)),
      y: Math.min(y, Math.max(8, window.innerHeight - menuH - 8)),
    };
  }

  function toggleFolderChip(folder, event) {
    event.stopPropagation();
    if (openFolderId === folder.id) {
      openFolderId = null;
      updateMenuState();
      return;
    }
    contextMenuTab = null;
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
</script>

{#snippet tabRow(tab)}
  {@const isActive = tab.id === activeTabId}
  {@const internalIcon = iconForInternal(tab.url)}
  {@const favKey = `${tab.id}|${tab.favicon || ""}`}
  <div
    class="tab"
    class:active={isActive}
    class:pinned={tab.pinned}
    class:dragging={dragTabId === tab.id}
    role="tab"
    tabindex="0"
    aria-selected={isActive}
    title={tab.title || tab.url || "New Tab"}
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
    oncontextmenu={(event) => {
      event.preventDefault();
      openTabContextMenu(tab, event.clientX, event.clientY);
    }}
    ondragstart={(event) => onDragStart(tab, event)}
    ondragend={onDragEnd}
  >
    <span class="tab-icon">
      {#if tab.pinned}
        <span class="tab-pin-dot"></span>
      {:else if internalIcon}
        <Icon name={internalIcon} />
      {:else if tab.favicon && isHttpUrl(tab.favicon) && !failedFavicons[favKey]}
        <img
          class="tab-favicon"
          alt=""
          src={tab.favicon}
          onerror={() => {
            failedFavicons = { ...failedFavicons, [favKey]: true };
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
    <span class="tab-title">{tabLabel(tab)}</span>
    {#if !tab.pinned}
      <button
        class="tab-close"
        type="button"
        aria-label="Close tab"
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

<nav class="tab-bar" aria-label="Tabs">
  <div class="sidebar-header" data-tauri-drag-region>
    <span class="sidebar-brand" data-tauri-drag-region>Mirlum</span>
    <div class="sidebar-actions">
      <button id="sidebar-new-folder-btn" class="icon-btn" type="button" aria-label="New folder" title="New folder" onclick={createNewFolder}>
        <Icon name="folderPlus" />
      </button>
      <button id="sidebar-new-tab-btn" class="icon-btn" type="button" aria-label="New tab" title="New tab" onclick={() => createNewTab()}>
        <Icon name="plus" />
      </button>
    </div>
  </div>

  <div id="folder-chips" class="folder-chips" aria-label="Folders" hidden={tabPosition !== "top" || folders.length === 0} bind:this={folderChipsEl}>
    {#each folders as folder (folder.id)}
      {@const memberTabs = tabs.filter((t) => t.folder_id === folder.id)}
      <button
        type="button"
        class="folder-chip"
        class:has-active={memberTabs.some((t) => t.id === activeTabId)}
        class:open={openFolderId === folder.id}
        data-folder-id={folder.id}
        onclick={(event) => toggleFolderChip(folder, event)}
      >
        <Icon name="folder" />
        <span class="folder-chip-name">{folder.name}</span>
        {#if memberTabs.length > 0}
          <span class="folder-chip-count">{memberTabs.length}</span>
        {/if}
      </button>
    {/each}
  </div>

  <div id="tab-list" class="tab-list" role="tablist" data-tauri-drag-region={tabPosition === "top" ? "" : undefined}>
    {#if tabPosition === "left"}
      {#each folders as folder (folder.id)}
        {@const memberTabs = tabs.filter((t) => t.folder_id === folder.id)}
        <div class="folder-group" class:collapsed={folder.collapsed}>
          <div
            class="folder-header"
            class:drag-over={dragOverFolderId === folder.id}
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
            <span class="folder-count">{memberTabs.length}</span>
            <div class="folder-actions">
              <button
                class="icon-btn folder-action-btn"
                type="button"
                title="New tab in folder"
                aria-label="New tab in folder"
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
                title="Rename folder"
                aria-label="Rename folder"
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
                title="Delete folder"
                aria-label="Delete folder"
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
                {#each memberTabs as tab (tab.id)}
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
          class="sidebar-root-drop"
          class:drag-over={dragOverRoot}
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

  <button id="new-tab-btn" class="icon-btn new-tab-btn" type="button" aria-label="New tab" title="New tab" onclick={() => createNewTab()}>
    <Icon name="plus" />
  </button>

  {#if tabPosition === "top"}
    <div class="titlebar-drag" data-tauri-drag-region aria-hidden="true"></div>
    <WindowControls mode={windowControlsMode} />
  {/if}
</nav>

{#if contextMenuTab}
  <div
    id="tab-context-menu"
    class="popover-menu tab-context-menu"
    role="menu"
    bind:this={contextMenuEl}
    style:left={`${contextMenuPos.x}px`}
    style:top={`${contextMenuPos.y}px`}
  >
    <button
      id="ctx-pin"
      class="ctx-item"
      type="button"
      role="menuitem"
      onclick={() => {
        const id = contextMenuTab.id;
        hideMenus();
        invoke("tab_toggle_pin", { id }).catch(() => {});
      }}
    >{contextMenuTab.pinned ? "Unpin tab" : "Pin tab"}</button>
    <button
      id="ctx-dup"
      class="ctx-item"
      type="button"
      role="menuitem"
      onclick={() => {
        const id = contextMenuTab.id;
        hideMenus();
        invoke("tab_duplicate", { id }).catch(() => {});
      }}
    >Duplicate tab</button>
    {#if !contextMenuTab.pinned && (folders.length > 0 || contextMenuTab.folder_id !== null)}
      <div id="ctx-folders" class="ctx-section">
        <div class="ctx-label">Folder</div>
        {#each folders as folder (folder.id)}
          {#if folder.id !== contextMenuTab.folder_id}
            <button
              class="ctx-item"
              type="button"
              role="menuitem"
              onclick={() => {
                const targetId = contextMenuTab.id;
                hideMenus();
                invoke("tab_move_to_folder", { tabId: targetId, folderId: folder.id }).catch(() => {});
              }}
            >
              <Icon name="folder" />
              <span class="ctx-item-label">{folder.name}</span>
            </button>
          {/if}
        {/each}
        {#if contextMenuTab.folder_id !== null}
          <button
            class="ctx-item"
            type="button"
            role="menuitem"
            onclick={() => {
              const targetId = contextMenuTab.id;
              hideMenus();
              invoke("tab_move_to_folder", { tabId: targetId, folderId: null }).catch(() => {});
            }}
          >
            <Icon name="arrowRight" />
            <span class="ctx-item-label">Remove from folder</span>
          </button>
        {/if}
      </div>
    {/if}
    <div class="ctx-divider"></div>
    <button
      id="ctx-close"
      class="ctx-item"
      type="button"
      role="menuitem"
      disabled={contextMenuTab.pinned}
      onclick={() => {
        const id = contextMenuTab.id;
        hideMenus();
        invoke("tab_close", { id }).catch(() => {});
      }}
    >Close tab</button>
  </div>
{/if}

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
        <span class="ctx-item-label">{tabLabel(tab)}</span>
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
      <span class="ctx-item-label">New tab in folder</span>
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
      <span class="ctx-item-label">Delete folder</span>
    </button>
  </div>
{/if}
