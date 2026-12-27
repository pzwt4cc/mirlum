<script>
  import { onMount, tick, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import ChromeItem from "./ChromeItem.svelte";
  import WindowControls from "./WindowControls.svelte";
  import { invoke, listen } from "../lib/api.js";
  import { t } from "../lib/i18n";
  import { fly } from "svelte/transition";
  import { createOverlayHold, easeOutExpo, motionDuration, popover } from "../lib/motion.js";
  import { closeContextMenu, isContextMenuOpen, openContextMenu } from "../lib/contextMenu.svelte.ts";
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
    isChromeDrag,
    isHttpUrl,
    isUnloadedFolderTab,
    monogramChar,
    moveChromeItem,
    pickHeaderDropSlot,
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
    sidebarCollapsed = false,
    incognito = false,
    windowControlsMode = "full",
    lang = "en",
    nav = { url: "", loading: false, can_go_back: false, can_go_forward: false, zoom: 1 },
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
    tabBarRightLayout = [],
    toolbarLayout = [],
    customizing = false,
    historyPopupOpen = false,
    downloadsPopupOpen = false,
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
    onToggleSidebar = () => {},
    onOpenIncognito = () => {},
    onToggleAdblock = () => {},
    onToggleBookmark = () => {},
    onZoomStep = () => {},
    onResetZoom = () => {},
    onZoomPopupChange = () => {},
    onZoomPopupOutroEnd = () => {},
    onSuggestionsState = () => {},
    onToggleHistoryPopup = () => {},
    onToggleDownloadsPopup = () => {},
    onLibraryUpdate = () => {},
  } = $props();

  let tabBarEl = $state(null);
  let tabBarRightEl = $state(null);
  let urlbarItemRef = $state(null);
  let failedFavicons = $state({});
  let dragTabId = $state(null);
  let dragOverFolderId = $state(null);
  let dragOverRoot = $state(false);
  let dragFromZone = $state(null);
  let dragFromIndex = $state(null);
  let dropLine = $state(null);
  let renamingFolderId = $state(null);
  let renameValue = $state("");
  let pendingRenameFolderId = $state(null);
  let renameInputEl = $state(null);

  let openFolderId = $state(null);
  let nativeFolderMenuOpen = $state(false);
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
  let tabBarRightEntries = $derived(buildLayoutEntries(tabBarRightLayout));
  let hasFlexItem = $derived(tabBarLayout.some((k) => k === "spacer" || k === "urlbar"));
  let hasUrlbarInBar = $derived(tabBarLayout.includes("urlbar"));
  let downloadsAutoHidden = $derived(settings.downloads_button_mode === "auto" && downloads.length === 0);
  const tr = (key) => t(key, lang);
  const tabCloseLabel = (tab) =>
    tab.folder_id !== null && tab.url ? t("unloadTab", lang) : t("closeTab", lang);
  let chromeItemProps = $derived({
    nav,
    tabs,
    bookmarks,
    downloads,
    settings,
    activeInternalPage,
    activeTabId,
    incognito,
    lang,
    customizing,
    historyPopupOpen,
    downloadsPopupOpen,
    onOpenUrl,
    onOpenInternal,
    onCreateNewTab,
    onNewFolder,
    onToggleTabPosition,
    onToggleAdblock,
    onToggleBookmark,
    onZoomStep,
    onResetZoom,
    onZoomPopupChange,
    onZoomPopupOutroEnd,
    onSuggestionsState,
    onToggleHistoryPopup,
    onToggleDownloadsPopup,
  });

  $effect(() => {
    if (pendingRenameFolderId !== null) {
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

  let htmlMenuOverlayOpen = false;
  const menuOverlayHold = createOverlayHold(() => {
    if (openFolderId === null || nativeFolderMenuOpen) {
      htmlMenuOverlayOpen = false;
      onMenuChange(false);
    }
  });

  function updateMenuState() {
    const htmlOpen = openFolderId !== null && !nativeFolderMenuOpen;
    if (htmlOpen) {
      htmlMenuOverlayOpen = true;
      menuOverlayHold.hold();
      onMenuChange(true);
    } else if (htmlMenuOverlayOpen && !nativeFolderMenuOpen) {
      menuOverlayHold.release(170);
    } else {
      menuOverlayHold.cancel();
      htmlMenuOverlayOpen = false;
      onMenuChange(false);
    }
  }

  function closeFolderMenu() {
    const had = openFolderId !== null;
    const wasNative = nativeFolderMenuOpen;
    openFolderId = null;
    nativeFolderMenuOpen = false;
    if (wasNative) invoke("close_folder_popup").catch(() => {});
    if (had) updateMenuState();
  }

  export function hideMenus() {
    closeContextMenu();
    closeFolderMenu();
  }

  export function clearDragIndicator() {
    clearBarDragState();
  }

  export function handleEscape() {
    if (dropLine !== null || dragFromIndex !== null) {
      clearBarDragState();
      clearTbDrag();
    }
    if (renamingFolderId !== null) {
      renamingFolderId = null;
      return true;
    }
    if (openFolderId !== null) {
      closeFolderMenu();
      return true;
    }
    return false;
  }

  onMount(() => {
    const onWinDragEnd = () => clearBarDragState();
    window.addEventListener("dragend", onWinDragEnd);
    let disposed = false;
    let unlistenFolder = null;
    listen("folder-menu-closed", (event) => {
      if (openFolderId === event.payload) {
        openFolderId = null;
        nativeFolderMenuOpen = false;
        updateMenuState();
      }
    }).then((fn) => {
      if (disposed) fn();
      else unlistenFolder = fn;
    }).catch(() => {});
    return () => {
      disposed = true;
      window.removeEventListener("dragend", onWinDragEnd);
      menuOverlayHold.cancel();
      if (unlistenFolder) unlistenFolder();
    };
  });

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
    if (openFolderId === folder.id) {
      closeFolderMenu();
    }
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
    const inFolder = tab.folder_id !== null;
    const canBookmark = isHttpUrl(tab.url);
    const isBookmarked = canBookmark && bookmarks.some((b) => b.url === tab.url);
    const bookmarkItem = canBookmark
      ? {
          id: "ctx-bookmark",
          label: isBookmarked ? t("removeFromBookmarks", lang) : t("addToBookmarks", lang),
          icon: "star",
          action: () =>
            invoke("bookmark_toggle", { url: tab.url, title: tab.title || "" })
              .then(onLibraryUpdate)
              .catch(() => {}),
        }
      : null;
    const items = [];
    if (inFolder) {
      items.push({
        id: "ctx-dup",
        label: t("duplicateTab", lang),
        icon: "copy",
        action: () => invoke("tab_duplicate", { id: tab.id }).catch(() => {}),
      });
      if (bookmarkItem) items.push(bookmarkItem);
      items.push({
        id: "ctx-unfolder",
        label: t("removeFromFolder", lang),
        icon: "arrowRight",
        action: () =>
          invoke("tab_move_to_folder", { tabId: tab.id, folderId: null }).catch(() => {}),
      });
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
      items.push(
        { type: "separator" },
        {
          id: "ctx-remove-folder-tab",
          label: t("deleteFromFolder", lang),
          icon: "trash",
          danger: true,
          action: () => invoke("tab_remove", { id: tab.id }).catch(() => {}),
        }
      );
    } else {
      items.push(
        {
          id: "ctx-pin",
          label: tab.pinned ? t("unpinTab", lang) : t("pinTab", lang),
          icon: "pin",
          action: () => invoke("tab_toggle_pin", { id: tab.id }).catch(() => {}),
        },
        {
          id: "ctx-dup",
          label: t("duplicateTab", lang),
          icon: "copy",
          action: () => invoke("tab_duplicate", { id: tab.id }).catch(() => {}),
        }
      );
      if (bookmarkItem) items.push(bookmarkItem);
      if (!tab.pinned) {
        for (const folder of folders) {
          items.push({
            label: folder.name,
            icon: "folder",
            action: () =>
              invoke("tab_move_to_folder", { tabId: tab.id, folderId: folder.id }).catch(() => {}),
          });
        }
      }
      items.push(
        { type: "separator" },
        {
          id: "ctx-close",
          label: t("closeTab", lang),
          icon: "close",
          disabled: Boolean(tab.pinned),
          danger: !tab.pinned,
          action: () => invoke("tab_close", { id: tab.id }).catch(() => {}),
        }
      );
    }
    openContextMenu(event, items, { needsOverlay: true });
  }

  function openFolderContextMenu(folder, event) {
    event.preventDefault();
    event.stopPropagation();
    if (openFolderId !== null) {
      closeFolderMenu();
    }
    openContextMenu(
      event,
      [
        {
          id: "ctx-folder-rename",
          label: t("renameFolder", lang),
          icon: "pencil",
          action: () => startFolderRename(folder),
        },
        { type: "separator" },
        {
          id: "ctx-folder-delete",
          label: t("deleteFolder", lang),
          icon: "trash",
          danger: true,
          action: () => {
            const count = (tabsByFolder.get(folder.id) || []).length;
            if (count === 0) {
              invoke("folder_delete", { id: folder.id, deleteTabs: false }).catch(() => {});
              return;
            }
            const message = t("deleteFolderMessage", lang)
              .replace("{name}", folder.name)
              .replace("{count}", String(count));
            invoke("folder_delete_dialog", {
              id: folder.id,
              title: t("deleteFolderTitle", lang),
              message,
              cancelLabel: t("cancel", lang),
              keepTabsLabel: t("deleteFolderOnly", lang),
              deleteTabsLabel: t("deleteFolderWithTabs", lang),
            })
              .then((handled) => {
                if (!handled && window.confirm(`${t("deleteFolderTitle", lang)}\n\n${message}`)) {
                  invoke("folder_delete", { id: folder.id, deleteTabs: false }).catch(() => {});
                }
              })
              .catch(() => {});
          },
        },
      ],
      { needsOverlay: true }
    );
  }

  function toggleFolderChip(folder, event) {
    event.stopPropagation();
    if (openFolderId === folder.id) {
      closeFolderMenu();
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    const items = (tabsByFolder.get(folder.id) || []).map((tab) => ({
      id: tab.id,
      label: tabLabel(tab, tabLabels),
      url: tab.url || "",
      favicon: tab.favicon || null,
      active: tab.id === activeTabId,
      unloaded: Boolean(tab.unloaded),
      close_tooltip: tab.url ? t("unloadTab", lang) : t("closeTab", lang),
    }));
    const fid = folder.id;
    invoke("show_folder_popup", {
      folderId: fid,
      folderName: folder.name,
      items,
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: rect.height + 4,
    })
      .then((handled) => {
        if (handled) {
          nativeFolderMenuOpen = true;
          openFolderId = fid;
          updateMenuState();
        } else {
          nativeFolderMenuOpen = false;
          folderDropdownPos = {
            x: Math.max(8, Math.min(rect.left, window.innerWidth - 248)),
            y: rect.bottom + 4,
          };
          openFolderId = fid;
          updateMenuState();
        }
      })
      .catch(() => {});
  }

  function onDragStart(tab, event) {
    if (tab.pinned || customizing) {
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
    dragFromZone = null;
    dragFromIndex = null;
    dropLine = null;
  }

  function computeHeaderDrop(clientX) {
    if (!tabBarEl) return null;
    const barRect = tabBarEl.getBoundingClientRect();
    const controlsEl = tabBarEl.querySelector(".window-controls");
    const maxRightX = controlsEl ? controlsEl.getBoundingClientRect().left : barRect.right;
    const barEls = Array.from(tabBarEl.querySelectorAll('[data-tb-zone="tab-bar"]'));
    const rightEls = Array.from(tabBarEl.querySelectorAll('[data-tb-zone="tab-bar-right"]'));
    const barRects = barEls.map((el) => {
      const r = el.getBoundingClientRect();
      return { left: r.left, right: r.right };
    });
    const rightRects = rightEls.map((el) => {
      const r = el.getBoundingClientRect();
      return { left: r.left, right: r.right };
    });
    const allowRight = tbDrag.key !== "urlbar";
    const slot = pickHeaderDropSlot(clientX, barRects, rightRects, maxRightX, allowRight);
    const localX = Math.max(4, Math.min(maxRightX - barRect.left - 2, slot.x - barRect.left));
    return { zone: slot.zone, index: slot.index, x: localX };
  }

  function startZoneItemDrag(zone, index, key, event) {
    if (!customizing || tabPosition !== "top" || key === "tabs") {
      event.preventDefault();
      return;
    }
    dragFromZone = zone;
    dragFromIndex = index;
    tbDrag.kind = "item";
    tbDrag.zone = zone;
    tbDrag.index = index;
    tbDrag.key = key;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData(TOOLBAR_DRAG_MIME, `${zone}:${index}`);
    }
  }

  function endBarItemDrag() {
    clearBarDragState();
    clearTbDrag();
  }

  function onHeaderDragOver(event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = "move";
    dropLine = computeHeaderDrop(event.clientX);
  }

  function onHeaderDragLeave(event) {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    dropLine = null;
  }

  function onHeaderDrop(event) {
    if (!customizing || tabPosition !== "top" || !isChromeDrag(event)) return;
    event.preventDefault();
    const target = computeHeaderDrop(event.clientX) || dropLine;
    const drag = { ...tbDrag };
    clearBarDragState();
    clearTbDrag();
    if (!target) return;
    const next = moveChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, drag, target.zone, target.index);
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function removeZoneItemAt(zone, index) {
    const next = removeChromeItem(tabBarLayout, tabBarRightLayout, toolbarLayout, zone, index);
    onUpdateLayouts(next.tab_bar_layout, next.tab_bar_right_layout, next.toolbar_layout);
  }

  function handleTabBarContextMenu(event) {
    if (tabPosition === "left") {
      const el = event.target instanceof Element ? event.target : null;
      if (el?.closest("input, textarea, [contenteditable='true'], .tab, .folder-header")) {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      openContextMenu(
        event,
        [
          {
            id: "sidebar-ctx-new-tab",
            label: t("newTab", lang),
            icon: "plus",
            action: () => createNewTab(),
          },
          {
            id: "sidebar-ctx-incognito",
            label: t("newIncognitoWindow", lang),
            icon: "incognito",
            action: () => onOpenIncognito(),
          },
          { type: "separator" },
          {
            id: "sidebar-ctx-toggle",
            label: sidebarCollapsed ? t("expandSidebar", lang) : t("collapseSidebar", lang),
            icon: "sidebar",
            action: () => onToggleSidebar(),
          },
        ],
        { needsOverlay: false }
      );
      return;
    }
    if (tabPosition !== "top") return;
    const el = event.target instanceof Element ? event.target : null;
    if (el?.closest("input, textarea, [contenteditable='true'], .window-controls, .tab, .folder-chip, .zoom-popup, .suggestions, .history-popup, .downloads-popup")) {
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
    const inRight = Boolean(el?.closest(".tab-bar-right"));
    const zone = inRight ? "tab-bar-right" : "tab-bar";
    const zoneLayout = inRight ? tabBarRightLayout : tabBarLayout;
    const zoneContainer = inRight ? tabBarRightEl : tabBarEl;
    let hitKey = null;
    let hitIndex = null;
    if (!customizing) {
      const hit = resolveChromeTarget(el, zoneContainer, zoneLayout);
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
      onRemove: (idx) => removeZoneItemAt(zone, idx),
      onReset: onResetLayouts,
      onUpdateSetting,
      onNewIncognito: onOpenIncognito,
    });
    openContextMenu({ x, y }, items, { needsOverlay: true });
  }
</script>

{#snippet tabRow(tab)}
  <div
    class={["tab", tab.id === activeTabId && "active", tab.pinned && "pinned", tab.unloaded && "unloaded", dragTabId === tab.id && "dragging"]}
    role="tab"
    tabindex="0"
    aria-selected={tab.id === activeTabId}
    title={tabLabel(tab, tabLabels)}
    draggable={!tab.pinned && !customizing}
    onclick={() => {
      if (tab.id !== activeTabId || tab.unloaded) invoke("tab_switch", { id: tab.id }).catch(() => {});
    }}
    onkeydown={(event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        if (tab.id !== activeTabId || tab.unloaded) invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    }}
    onauxclick={(event) => {
      if (event.button === 1 && !tab.pinned && !isUnloadedFolderTab(tab)) {
        event.preventDefault();
        invoke("tab_close", { id: tab.id }).catch(() => {});
      }
    }}
    oncontextmenu={(event) => openTabContextMenu(tab, event)}
    ondragstart={(event) => onDragStart(tab, event)}
    ondragend={onDragEnd}
    transition:popover={{ x: tabPosition === "left" ? -8 : 0, y: tabPosition === "top" ? -4 : 0, startScale: 0.94, duration: dragTabId !== null ? 0 : 160 }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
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
    {#if !tab.pinned && !isUnloadedFolderTab(tab)}
      <button
        class="tab-close"
        type="button"
        title={tabCloseLabel(tab)}
        aria-label={tabCloseLabel(tab)}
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

{#snippet folderRenameInput(folder)}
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
    onblur={() => {
      if (isContextMenuOpen()) return;
      finishFolderRename(folder.id, true);
    }}
  />
{/snippet}

{#snippet tabBadge(tab, fallbackIcon = "tab")}
  {#if iconForInternal(tab.url)}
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
  {:else if isHttpUrl(tab.url) && monogramChar(tab.url)}
    <span class="tab-monogram">{monogramChar(tab.url)}</span>
  {:else}
    <Icon name={fallbackIcon} />
  {/if}
{/snippet}

{#snippet folderChip(folder, activeFolderTab)}
  <div
    role="button"
    tabindex="0"
    class={["folder-chip", activeFolderTab && "has-active", openFolderId === folder.id && "open", dragOverFolderId === folder.id && "drag-over"]}
    data-folder-id={folder.id}
    title={activeFolderTab ? `${folder.name} — ${tabLabel(activeFolderTab, tabLabels)}` : folder.name}
    onclick={(event) => {
      if (renamingFolderId !== folder.id) toggleFolderChip(folder, event);
    }}
    onkeydown={(event) => {
      if ((event.key === "Enter" || event.key === " ") && renamingFolderId !== folder.id) {
        event.preventDefault();
        toggleFolderChip(folder, event);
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
    transition:popover={{ y: -4, startScale: 0.94, duration: 160 }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
  >
    <Icon name={openFolderId === folder.id ? "folderOpen" : "folder"} />
    {#if renamingFolderId === folder.id}
      {@render folderRenameInput(folder)}
    {:else}
      <span class="folder-chip-name">{folder.name}</span>
      {#if activeFolderTab}
        <span class="folder-chip-sep" aria-hidden="true"></span>
        <span class="folder-chip-tab">
          <span class="tab-icon folder-chip-tab-icon">{@render tabBadge(activeFolderTab, "globe")}</span>
          <span class="folder-chip-tab-title">{tabLabel(activeFolderTab, tabLabels)}</span>
        </span>
      {/if}
    {/if}
  </div>
{/snippet}

{#snippet topTabsAnchor()}
  <div id="folder-chips" class="folder-chips" aria-label={t("folders", lang)} bind:this={folderChipsEl}>
    {#each folders as folder (folder.id)}
      {@render folderChip(folder, (tabsByFolder.get(folder.id) || []).find((tab) => tab.id === activeTabId) || null)}
    {/each}
  </div>

  <div id="tab-list" class="tab-list" role="tablist" data-tauri-drag-region={customizing ? undefined : ""}>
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
  ondragover={onHeaderDragOver}
  ondragleave={onHeaderDragLeave}
  ondrop={onHeaderDrop}
>
  {#if tabPosition === "left"}
    <div class="sidebar-header" data-tauri-drag-region in:fly={{ x: -10, duration: motionDuration(200), easing: easeOutExpo }}>
      <span class="sidebar-brand" data-tauri-drag-region>Mirlum</span>
      <div class="sidebar-actions">
        <button
          id="sidebar-toggle-btn"
          class="icon-btn sidebar-toggle-btn"
          type="button"
          aria-label={sidebarCollapsed ? t("expandSidebar", lang) : t("collapseSidebar", lang)}
          aria-expanded={!sidebarCollapsed}
          title={`${sidebarCollapsed ? t("expandSidebar", lang) : t("collapseSidebar", lang)} (Ctrl+S)`}
          onclick={onToggleSidebar}
        >
          <Icon name="chevronLeft" />
        </button>
        <button id="sidebar-new-folder-btn" class="icon-btn sidebar-extra-action" type="button" aria-label={t("newFolder", lang)} title={t("newFolder", lang)} onclick={createNewFolder}>
          <Icon name="folderPlus" />
        </button>
        <button id="sidebar-new-tab-btn" class="icon-btn" type="button" aria-label={t("newTab", lang)} title={t("newTab", lang)} onclick={() => createNewTab()}>
          <Icon name="plus" />
        </button>
      </div>
    </div>

    <div id="folder-chips" class="folder-chips" aria-label={t("folders", lang)} hidden bind:this={folderChipsEl}></div>

    <div id="tab-list" class="tab-list" role="tablist" in:fly={{ x: -10, duration: motionDuration(200), easing: easeOutExpo }}>
      {#each folders as folder (folder.id)}
        <div class={["folder-group", folder.collapsed && "collapsed"]} transition:popover={{ x: -8, y: 0, startScale: 0.97, duration: 180 }} onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }} onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}>
          <div
            class={["folder-header", dragOverFolderId === folder.id && "drag-over"]}
            role="button"
            tabindex="0"
            title={folder.name}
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
            <span class="folder-icon">
              <Icon name={folder.collapsed ? "folder" : "folderOpen"} />
            </span>
            {#if renamingFolderId === folder.id}
              {@render folderRenameInput(folder)}
            {:else}
              <span class="folder-name">{folder.name}</span>
              <span class="folder-chevron" aria-hidden="true">
                <Icon name="chevronDown" />
              </span>
            {/if}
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
            dragFromZone === "tab-bar" && dragFromIndex === entry.index && "dragging",
          ]}
          data-tb-key={entry.key}
          data-tb-index={entry.index}
          data-tb-zone="tab-bar"
          title={entry.key === "downloads" && downloadsAutoHidden ? t("autoHiddenHint", lang) : undefined}
          role="listitem"
          draggable={entry.key !== "tabs"}
          ondragstart={(event) => startZoneItemDrag("tab-bar", entry.index, entry.key, event)}
          ondragend={endBarItemDrag}
        >
          {#if entry.key === "tabs"}
            {@render topTabsAnchor()}
          {:else if entry.key === "urlbar"}
            <ChromeItem
              bind:this={urlbarItemRef}
              itemKey="urlbar"
              zone="tab-bar"
              {...chromeItemProps}
            />
          {:else}
            <ChromeItem
              itemKey={entry.key}
              zone="tab-bar"
              {...chromeItemProps}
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
                removeZoneItemAt("tab-bar", entry.index);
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
          {...chromeItemProps}
        />
      {:else if !(entry.key === "downloads" && downloadsAutoHidden)}
        <ChromeItem
          itemKey={entry.key}
          zone="tab-bar"
          {...chromeItemProps}
        />
      {/if}
    {/each}

    <div
      class={["titlebar-drag", hasFlexItem && "compact"]}
      data-tauri-drag-region={customizing ? undefined : ""}
      aria-hidden="true"
    ></div>

    <div
      class={[
        "tab-bar-right",
        tabBarRightEntries.length === 0 && "is-empty",
      ]}
      role={customizing && tabBarRightEntries.length > 0 ? "list" : undefined}
      aria-label={customizing && tabBarRightEntries.length > 0 ? t("dropRightZone", lang) : undefined}
      bind:this={tabBarRightEl}
    >
      {#each tabBarRightEntries as entry (entry.uid)}
          {#if customizing}
            <div
              class={[
                "tb-edit-item",
                entry.key === "spacer" && "is-spacer",
                entry.key === "downloads" && downloadsAutoHidden && "tb-auto-hidden",
                dragFromZone === "tab-bar-right" && dragFromIndex === entry.index && "dragging",
              ]}
              data-tb-key={entry.key}
              data-tb-index={entry.index}
              data-tb-zone="tab-bar-right"
              title={entry.key === "downloads" && downloadsAutoHidden ? t("autoHiddenHint", lang) : undefined}
              role="listitem"
              draggable="true"
              ondragstart={(event) => startZoneItemDrag("tab-bar-right", entry.index, entry.key, event)}
              ondragend={endBarItemDrag}
            >
              <ChromeItem
                itemKey={entry.key}
                zone="tab-bar-right"
                {...chromeItemProps}
              />
              <button
                class="tb-remove-btn"
                type="button"
                tabindex="-1"
                title={t("removeFromToolbar", lang)}
                aria-label={t("removeFromToolbar", lang)}
                onclick={(event) => {
                  event.stopPropagation();
                  removeZoneItemAt("tab-bar-right", entry.index);
                }}
              >
                <Icon name="close" />
              </button>
            </div>
          {:else if !(entry.key === "downloads" && downloadsAutoHidden)}
            <ChromeItem
              itemKey={entry.key}
              zone="tab-bar-right"
              {...chromeItemProps}
            />
          {/if}
      {/each}
    </div>

    <WindowControls mode={windowControlsMode} {lang} />
    {#if customizing && dropLine}
      <div class="tb-drop-line" style:left={`${dropLine.x}px`} aria-hidden="true"></div>
    {/if}
  {/if}
</nav>

{#if openFolder && !nativeFolderMenuOpen}
  <div
    id="folder-dropdown"
    class="popover-menu folder-dropdown"
    role="menu"
    bind:this={folderDropdownEl}
    style:left={`${folderDropdownPos.x}px`}
    style:top={`${folderDropdownPos.y}px`}
    transition:popover={{ y: -8, startScale: 0.95, duration: 170 }}
    onintrostart={(e) => { e.currentTarget.style.pointerEvents = ""; }}
    onoutrostart={(e) => { e.currentTarget.style.pointerEvents = "none"; }}
    onoutroend={() => { if (!openFolder || nativeFolderMenuOpen) menuOverlayHold.now(); }}
  >
    <div class="folder-dropdown-header">
      <Icon name="folder" />
      <span class="folder-dropdown-title">{openFolder.name}</span>
      <span class="folder-dropdown-count">{openFolderTabs.length}</span>
    </div>
    {#if openFolderTabs.length > 0}
      <div class="folder-dropdown-divider" role="separator"></div>
    {/if}
    {#each openFolderTabs as tab (tab.id)}
      <div
        role="none"
        class={["folder-dropdown-row", tab.id === activeTabId && "active", tab.unloaded && "unloaded"]}
        oncontextmenu={(event) => {
          event.preventDefault();
          openTabContextMenu(tab, event);
        }}
      >
        <button
          class="ctx-item folder-dropdown-open"
          type="button"
          role="menuitem"
          onclick={() => {
            hideMenus();
            invoke("tab_switch", { id: tab.id }).catch(() => {});
          }}
        >
          <span class="tab-icon">{@render tabBadge(tab)}</span>
          <span class="ctx-item-label">{tabLabel(tab, tabLabels)}</span>
        </button>
        {#if !tab.unloaded}
          <button
            class="folder-dropdown-close"
            type="button"
            title={tab.url ? t("unloadTab", lang) : t("closeTab", lang)}
            aria-label={tab.url ? t("unloadTab", lang) : t("closeTab", lang)}
            onclick={(event) => {
              event.stopPropagation();
              invoke("tab_close", { id: tab.id }).catch(() => {});
            }}
          >
            <Icon name="close" />
          </button>
        {/if}
      </div>
    {/each}
  </div>
{/if}
