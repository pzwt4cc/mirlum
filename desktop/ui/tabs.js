import { ICONS, createSvgIcon } from "./icons.js";

export function createTabsController({
  invoke,
  tabList,
  folderChips,
  folderDropdown,
  tabContextMenu,
  ctxPinBtn,
  ctxDupBtn,
  ctxFolders,
  ctxCloseBtn,
  internalPageForUrl,
  internalPages,
  isHttpUrl,
  hostFromUrl,
  makeFallbackBadge,
  getTabPosition,
  onSyncOverlay,
  onFocusAddress,
  onActiveTabChanged,
}) {
  let tabs = [];
  let folders = [];
  let activeTabId = null;
  let contextMenuTabId = null;
  let openFolderDropdownId = null;
  let renamingFolderId = null;
  let pendingRenameFolderId = null;
  let dragTabId = null;

  const tabElements = new Map();
  const folderElements = new Map();

  const rootDropZone = document.createElement("div");
  rootDropZone.className = "sidebar-root-drop";
  rootDropZone.addEventListener("dragover", (event) => {
    if (dragTabId === null) return;
    event.preventDefault();
    rootDropZone.classList.add("drag-over");
  });
  rootDropZone.addEventListener("dragleave", () => {
    rootDropZone.classList.remove("drag-over");
  });
  rootDropZone.addEventListener("drop", (event) => {
    event.preventDefault();
    rootDropZone.classList.remove("drag-over");
    if (dragTabId !== null) {
      const id = dragTabId;
      dragTabId = null;
      invoke("tab_move_to_folder", { tabId: id, folderId: null }).catch(() => {});
    }
  });

  function tabLabel(tab) {
    const title = (tab.title || "").trim();
    if (title) return title;
    if (tab.url) return hostFromUrl(tab.url);
    return "New Tab";
  }

  function ensureChildOrder(container, desiredNodes) {
    for (let i = 0; i < desiredNodes.length; i += 1) {
      const node = desiredNodes[i];
      if (container.children[i] !== node) {
        container.insertBefore(node, container.children[i] || null);
      }
    }
    while (container.children.length > desiredNodes.length) {
      container.lastElementChild.remove();
    }
  }

  function renderTabIcon(iconWrap, tab) {
    iconWrap.replaceChildren();
    if (tab.pinned) {
      const dot = document.createElement("span");
      dot.className = "tab-pin-dot";
      iconWrap.append(dot);
      return;
    }
    const url = tab.url || "";
    const internal = internalPageForUrl(url);
    if (internal === internalPages.settings) {
      iconWrap.append(createSvgIcon(ICONS.settings));
      return;
    }
    if (internal === internalPages.downloads) {
      iconWrap.append(createSvgIcon(ICONS.download));
      return;
    }
    if (internal === internalPages.history) {
      iconWrap.append(createSvgIcon(ICONS.clock));
      return;
    }
    if (internal === internalPages.bookmarks) {
      iconWrap.append(createSvgIcon(ICONS.star));
      return;
    }
    if (tab.favicon && isHttpUrl(tab.favicon)) {
      const img = document.createElement("img");
      img.className = "tab-favicon";
      img.alt = "";
      img.src = tab.favicon;
      img.addEventListener("error", () => {
        if (img.parentNode === iconWrap) {
          iconWrap.replaceChildren(makeFallbackBadge(url));
        }
      });
      iconWrap.append(img);
      return;
    }
    if (isHttpUrl(url)) {
      iconWrap.append(makeFallbackBadge(url));
      return;
    }
    iconWrap.append(createSvgIcon(ICONS.compass));
  }

  function hideTabContextMenu() {
    if (contextMenuTabId === null) return;
    contextMenuTabId = null;
    tabContextMenu.hidden = true;
    onSyncOverlay();
  }

  function hideFolderDropdown() {
    if (openFolderDropdownId === null) return;
    openFolderDropdownId = null;
    folderDropdown.hidden = true;
    for (const chip of folderChips.children) {
      chip.classList.remove("open");
    }
    onSyncOverlay();
  }

  function openTabContextMenu(tab, x, y) {
    hideFolderDropdown();
    contextMenuTabId = tab.id;
    ctxPinBtn.textContent = tab.pinned ? "Unpin tab" : "Pin tab";
    ctxCloseBtn.disabled = Boolean(tab.pinned);

    ctxFolders.replaceChildren();
    const canFolder = !tab.pinned && (folders.length > 0 || tab.folder_id !== null);
    ctxFolders.hidden = !canFolder;
    if (canFolder) {
      const label = document.createElement("div");
      label.className = "ctx-label";
      label.textContent = "Folder";
      ctxFolders.append(label);
      for (const folder of folders) {
        if (folder.id === tab.folder_id) continue;
        const btn = document.createElement("button");
        btn.className = "ctx-item";
        btn.type = "button";
        btn.setAttribute("role", "menuitem");
        btn.append(createSvgIcon(ICONS.folder));
        const text = document.createElement("span");
        text.className = "ctx-item-label";
        text.textContent = folder.name;
        btn.append(text);
        btn.addEventListener("click", () => {
          const targetId = tab.id;
          hideTabContextMenu();
          invoke("tab_move_to_folder", { tabId: targetId, folderId: folder.id }).catch(() => {});
        });
        ctxFolders.append(btn);
      }
      if (tab.folder_id !== null) {
        const removeBtn = document.createElement("button");
        removeBtn.className = "ctx-item";
        removeBtn.type = "button";
        removeBtn.setAttribute("role", "menuitem");
        removeBtn.append(createSvgIcon(ICONS.arrowRight));
        const text = document.createElement("span");
        text.className = "ctx-item-label";
        text.textContent = "Remove from folder";
        removeBtn.append(text);
        removeBtn.addEventListener("click", () => {
          const targetId = tab.id;
          hideTabContextMenu();
          invoke("tab_move_to_folder", { tabId: targetId, folderId: null }).catch(() => {});
        });
        ctxFolders.append(removeBtn);
      }
    }

    tabContextMenu.hidden = false;
    const menuW = Math.max(180, tabContextMenu.offsetWidth || 180);
    const menuH = Math.max(120, tabContextMenu.offsetHeight || 160);
    const maxLeft = Math.max(8, window.innerWidth - menuW - 8);
    const maxTop = Math.max(8, window.innerHeight - menuH - 8);
    tabContextMenu.style.left = `${Math.min(x, maxLeft)}px`;
    tabContextMenu.style.top = `${Math.min(y, maxTop)}px`;
    onSyncOverlay();
  }

  function openFolderDropdown(folder, anchorEl) {
    if (openFolderDropdownId === folder.id) {
      hideFolderDropdown();
      return;
    }
    hideTabContextMenu();
    openFolderDropdownId = folder.id;
    folderDropdown.replaceChildren();

    const header = document.createElement("div");
    header.className = "ctx-label";
    header.textContent = folder.name;
    folderDropdown.append(header);

    const folderTabs = tabs.filter((t) => t.folder_id === folder.id);
    for (const tab of folderTabs) {
      const item = document.createElement("button");
      item.className = "ctx-item";
      item.type = "button";
      item.setAttribute("role", "menuitem");
      item.append(createSvgIcon(ICONS.tab));
      const text = document.createElement("span");
      text.className = "ctx-item-label";
      text.textContent = tabLabel(tab);
      item.append(text);
      item.addEventListener("click", () => {
        hideFolderDropdown();
        invoke("tab_switch", { id: tab.id }).catch(() => {});
      });
      folderDropdown.append(item);
    }

    const divider = document.createElement("div");
    divider.className = "ctx-divider";
    folderDropdown.append(divider);

    const addTabBtn = document.createElement("button");
    addTabBtn.className = "ctx-item";
    addTabBtn.type = "button";
    addTabBtn.setAttribute("role", "menuitem");
    addTabBtn.append(createSvgIcon(ICONS.plus));
    const addLabel = document.createElement("span");
    addLabel.className = "ctx-item-label";
    addLabel.textContent = "New tab in folder";
    addTabBtn.append(addLabel);
    addTabBtn.addEventListener("click", () => {
      hideFolderDropdown();
      invoke("tab_create", { url: null, folderId: folder.id })
        .then(() => onFocusAddress())
        .catch(() => {});
    });
    folderDropdown.append(addTabBtn);

    const delBtn = document.createElement("button");
    delBtn.className = "ctx-item";
    delBtn.type = "button";
    delBtn.setAttribute("role", "menuitem");
    delBtn.append(createSvgIcon(ICONS.trash));
    const delLabel = document.createElement("span");
    delLabel.className = "ctx-item-label";
    delLabel.textContent = "Delete folder";
    delBtn.append(delLabel);
    delBtn.addEventListener("click", () => {
      hideFolderDropdown();
      invoke("folder_delete", { id: folder.id }).catch(() => {});
    });
    folderDropdown.append(delBtn);

    const rect = anchorEl.getBoundingClientRect();
    folderDropdown.style.left = `${Math.max(8, Math.min(rect.left, window.innerWidth - 220))}px`;
    folderDropdown.style.top = `${rect.bottom + 4}px`;
    folderDropdown.hidden = false;
    for (const chip of folderChips.children) {
      chip.classList.toggle("open", Number(chip.dataset.folderId) === folder.id);
    }
    onSyncOverlay();
  }

  function getOrCreateTabElement(tab) {
    let entry = tabElements.get(tab.id);
    if (entry) return entry;

    const el = document.createElement("div");
    el.className = "tab";
    el.setAttribute("role", "tab");
    el.draggable = true;

    const iconWrap = document.createElement("span");
    iconWrap.className = "tab-icon";

    const titleEl = document.createElement("span");
    titleEl.className = "tab-title";

    const closeBtn = document.createElement("button");
    closeBtn.className = "tab-close";
    closeBtn.type = "button";
    closeBtn.setAttribute("aria-label", "Close tab");
    closeBtn.append(createSvgIcon(ICONS.close));
    closeBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("tab_close", { id: tab.id }).catch(() => {});
    });

    el.append(iconWrap, titleEl, closeBtn);

    el.addEventListener("click", () => {
      if (tab.id !== activeTabId) {
        invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    });
    el.addEventListener("auxclick", (event) => {
      if (event.button === 1) {
        const latest = tabs.find((t) => t.id === tab.id);
        if (latest && !latest.pinned) {
          event.preventDefault();
          invoke("tab_close", { id: tab.id }).catch(() => {});
        }
      }
    });
    el.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      const latest = tabs.find((t) => t.id === tab.id);
      if (latest) {
        openTabContextMenu(latest, event.clientX, event.clientY);
      }
    });
    el.addEventListener("dragstart", (event) => {
      const latest = tabs.find((t) => t.id === tab.id);
      if (!latest || latest.pinned) {
        event.preventDefault();
        return;
      }
      dragTabId = tab.id;
      el.classList.add("dragging");
      if (event.dataTransfer) {
        event.dataTransfer.effectAllowed = "move";
        event.dataTransfer.setData("text/plain", String(tab.id));
      }
    });
    el.addEventListener("dragend", () => {
      dragTabId = null;
      el.classList.remove("dragging");
      rootDropZone.classList.remove("drag-over");
      for (const fe of folderElements.values()) {
        fe.header.classList.remove("drag-over");
      }
    });

    entry = { el, iconWrap, iconKey: "", titleEl, closeBtn };
    tabElements.set(tab.id, entry);
    return entry;
  }

  function updateTabElement(entry, tab) {
    const isActive = tab.id === activeTabId;
    entry.el.classList.toggle("active", isActive);
    entry.el.classList.toggle("pinned", Boolean(tab.pinned));
    entry.el.setAttribute("aria-selected", String(isActive));
    entry.el.draggable = !tab.pinned && getTabPosition() === "left";

    const label = tabLabel(tab);
    if (entry.titleEl.textContent !== label) {
      entry.titleEl.textContent = label;
    }
    const tip = tab.title || tab.url || "New Tab";
    if (entry.el.title !== tip) {
      entry.el.title = tip;
    }
    entry.closeBtn.hidden = Boolean(tab.pinned);

    const iconKey = `${tab.pinned ? 1 : 0}|${tab.favicon || ""}|${tab.url || ""}`;
    if (entry.iconKey !== iconKey) {
      entry.iconKey = iconKey;
      renderTabIcon(entry.iconWrap, tab);
    }
  }

  function startFolderRename(folderId) {
    const fe = folderElements.get(folderId);
    const folder = folders.find((f) => f.id === folderId);
    if (!fe || !folder) return;
    renamingFolderId = folderId;
    fe.nameEl.hidden = true;
    fe.renameInput.hidden = false;
    fe.renameInput.value = folder.name;
    fe.renameInput.focus();
    fe.renameInput.select();
  }

  function finishFolderRename(folderId, commit) {
    if (renamingFolderId !== folderId) return;
    renamingFolderId = null;
    const fe = folderElements.get(folderId);
    if (!fe) return;
    const nextName = fe.renameInput.value.trim();
    fe.renameInput.hidden = true;
    fe.nameEl.hidden = false;
    if (commit && nextName) {
      invoke("folder_rename", { id: folderId, name: nextName }).catch(() => {});
    }
  }

  function getOrCreateFolderElement(folder) {
    let fe = folderElements.get(folder.id);
    if (fe) return fe;

    const el = document.createElement("div");
    el.className = "folder-group";

    const header = document.createElement("div");
    header.className = "folder-header";

    const chevron = document.createElement("span");
    chevron.className = "folder-chevron";
    chevron.append(createSvgIcon(ICONS.chevronDown));

    const icon = document.createElement("span");
    icon.className = "folder-icon";
    icon.append(createSvgIcon(ICONS.folder));

    const nameEl = document.createElement("span");
    nameEl.className = "folder-name";

    const renameInput = document.createElement("input");
    renameInput.className = "folder-rename-input";
    renameInput.type = "text";
    renameInput.maxLength = 60;
    renameInput.hidden = true;
    renameInput.addEventListener("click", (event) => event.stopPropagation());
    renameInput.addEventListener("keydown", (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        finishFolderRename(folder.id, true);
      } else if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        finishFolderRename(folder.id, false);
      }
    });
    renameInput.addEventListener("blur", () => {
      finishFolderRename(folder.id, true);
    });

    const countEl = document.createElement("span");
    countEl.className = "folder-count";

    const actions = document.createElement("div");
    actions.className = "folder-actions";

    const addBtn = document.createElement("button");
    addBtn.className = "icon-btn folder-action-btn";
    addBtn.type = "button";
    addBtn.title = "New tab in folder";
    addBtn.setAttribute("aria-label", "New tab in folder");
    addBtn.append(createSvgIcon(ICONS.plus));
    addBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("tab_create", { url: null, folderId: folder.id })
        .then(() => onFocusAddress())
        .catch(() => {});
    });

    const renameBtn = document.createElement("button");
    renameBtn.className = "icon-btn folder-action-btn";
    renameBtn.type = "button";
    renameBtn.title = "Rename folder";
    renameBtn.setAttribute("aria-label", "Rename folder");
    renameBtn.append(createSvgIcon(ICONS.pencil));
    renameBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      startFolderRename(folder.id);
    });

    const deleteBtn = document.createElement("button");
    deleteBtn.className = "icon-btn folder-action-btn";
    deleteBtn.type = "button";
    deleteBtn.title = "Delete folder";
    deleteBtn.setAttribute("aria-label", "Delete folder");
    deleteBtn.append(createSvgIcon(ICONS.trash));
    deleteBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("folder_delete", { id: folder.id }).catch(() => {});
    });

    actions.append(addBtn, renameBtn, deleteBtn);
    header.append(chevron, icon, nameEl, renameInput, countEl, actions);

    header.addEventListener("click", () => {
      if (renamingFolderId === folder.id) return;
      invoke("folder_toggle", { id: folder.id }).catch(() => {});
    });
    nameEl.addEventListener("dblclick", (event) => {
      event.stopPropagation();
      startFolderRename(folder.id);
    });
    header.addEventListener("dragover", (event) => {
      if (dragTabId === null) return;
      event.preventDefault();
      header.classList.add("drag-over");
    });
    header.addEventListener("dragleave", () => {
      header.classList.remove("drag-over");
    });
    header.addEventListener("drop", (event) => {
      event.preventDefault();
      header.classList.remove("drag-over");
      if (dragTabId !== null) {
        const id = dragTabId;
        dragTabId = null;
        invoke("tab_move_to_folder", { tabId: id, folderId: folder.id }).catch(() => {});
      }
    });

    const children = document.createElement("div");
    children.className = "folder-children";
    const childrenInner = document.createElement("div");
    childrenInner.className = "folder-children-inner";
    const tabsWrap = document.createElement("div");
    tabsWrap.className = "folder-tabs";
    childrenInner.append(tabsWrap);
    children.append(childrenInner);
    el.append(header, children);

    fe = { el, header, nameEl, renameInput, countEl, tabsWrap, icon, isCollapsed: null };
    folderElements.set(folder.id, fe);
    return fe;
  }

  function renderFolderChips() {
    if (getTabPosition() !== "top" || folders.length === 0) {
      folderChips.hidden = true;
      folderChips.replaceChildren();
      return;
    }
    folderChips.hidden = false;
    folderChips.replaceChildren();
    for (const folder of folders) {
      const folderTabs = tabs.filter((t) => t.folder_id === folder.id);
      const hasActive = folderTabs.some((t) => t.id === activeTabId);
      const chip = document.createElement("button");
      chip.type = "button";
      chip.dataset.folderId = String(folder.id);
      chip.className = "folder-chip";
      if (hasActive) chip.classList.add("has-active");
      if (openFolderDropdownId === folder.id) chip.classList.add("open");
      chip.append(createSvgIcon(ICONS.folder));
      const name = document.createElement("span");
      name.className = "folder-chip-name";
      name.textContent = folder.name;
      chip.append(name);
      if (folderTabs.length > 0) {
        const count = document.createElement("span");
        count.className = "folder-chip-count";
        count.textContent = String(folderTabs.length);
        chip.append(count);
      }
      chip.addEventListener("click", (event) => {
        event.stopPropagation();
        openFolderDropdown(folder, chip);
      });
      folderChips.append(chip);
    }
  }

  function syncTabsDom() {
    const validTabIds = new Set(tabs.map((t) => t.id));
    for (const [id, entry] of tabElements.entries()) {
      if (!validTabIds.has(id)) {
        entry.el.remove();
        tabElements.delete(id);
      }
    }
    const validFolderIds = new Set(folders.map((f) => f.id));
    for (const [id, fe] of folderElements.entries()) {
      if (!validFolderIds.has(id)) {
        fe.el.remove();
        folderElements.delete(id);
      }
    }

    if (getTabPosition() === "left") {
      const desiredTop = [];
      for (const folder of folders) {
        const fe = getOrCreateFolderElement(folder);
        const collapsed = Boolean(folder.collapsed);
        fe.el.classList.toggle("collapsed", collapsed);
        if (fe.isCollapsed !== collapsed) {
          fe.isCollapsed = collapsed;
          fe.icon.replaceChildren(createSvgIcon(collapsed ? ICONS.folder : ICONS.folderOpen));
        }
        if (renamingFolderId !== folder.id && fe.nameEl.textContent !== folder.name) {
          fe.nameEl.textContent = folder.name;
        }
        const memberTabs = tabs.filter((t) => t.folder_id === folder.id);
        const countStr = String(memberTabs.length);
        if (fe.countEl.textContent !== countStr) {
          fe.countEl.textContent = countStr;
        }
        const childNodes = memberTabs.map((tab) => {
          const te = getOrCreateTabElement(tab);
          updateTabElement(te, tab);
          return te.el;
        });
        ensureChildOrder(fe.tabsWrap, childNodes);
        desiredTop.push(fe.el);
      }

      const rootTabs = tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id));
      for (const tab of rootTabs) {
        const te = getOrCreateTabElement(tab);
        updateTabElement(te, tab);
        desiredTop.push(te.el);
      }
      if (folders.length > 0) {
        desiredTop.push(rootDropZone);
      }
      ensureChildOrder(tabList, desiredTop);
      folderChips.hidden = true;
    } else {
      renderFolderChips();
      const visibleTabs = tabs.filter((t) => t.folder_id === null || !validFolderIds.has(t.folder_id));
      const desiredNodes = visibleTabs.map((tab) => {
        const te = getOrCreateTabElement(tab);
        updateTabElement(te, tab);
        return te.el;
      });
      ensureChildOrder(tabList, desiredNodes);
    }

    if (pendingRenameFolderId !== null && folderElements.has(pendingRenameFolderId)) {
      const id = pendingRenameFolderId;
      pendingRenameFolderId = null;
      if (getTabPosition() === "left") {
        startFolderRename(id);
      }
    }
  }

  function renderTabs(snapshot) {
    if (!snapshot || !Array.isArray(snapshot.tabs)) return;
    tabs = snapshot.tabs;
    folders = Array.isArray(snapshot.folders) ? snapshot.folders : [];
    const prevActive = activeTabId;
    const activeId = snapshot.active_tab_id;
    activeTabId = activeId;
    syncTabsDom();

    const activeTab = snapshot.tabs.find((tab) => tab.id === activeId);
    if (onActiveTabChanged) {
      onActiveTabChanged(activeTab, prevActive !== null && activeId !== prevActive);
    }
  }

  function createNewFolder() {
    invoke("folder_create", { name: "New Folder" })
      .then((folder) => {
        if (folder && typeof folder.id === "number") {
          pendingRenameFolderId = folder.id;
        }
      })
      .catch(() => {});
  }

  function handleEscape() {
    if (openFolderDropdownId !== null) {
      hideFolderDropdown();
      return true;
    }
    if (contextMenuTabId !== null) {
      hideTabContextMenu();
      return true;
    }
    return false;
  }

  function handleOutsideClick(target) {
    if (contextMenuTabId !== null && !tabContextMenu.contains(target)) {
      hideTabContextMenu();
    }
    if (openFolderDropdownId !== null && !folderDropdown.contains(target) && !folderChips.contains(target)) {
      hideFolderDropdown();
    }
  }

  ctxPinBtn.addEventListener("click", () => {
    const id = contextMenuTabId;
    hideTabContextMenu();
    if (id !== null) invoke("tab_toggle_pin", { id }).catch(() => {});
  });

  ctxDupBtn.addEventListener("click", () => {
    const id = contextMenuTabId;
    hideTabContextMenu();
    if (id !== null) invoke("tab_duplicate", { id }).catch(() => {});
  });

  ctxCloseBtn.addEventListener("click", () => {
    const id = contextMenuTabId;
    hideTabContextMenu();
    if (id !== null) invoke("tab_close", { id }).catch(() => {});
  });

  return {
    getTabs: () => tabs,
    getActiveTabId: () => activeTabId,
    getActiveTab: () => tabs.find((tab) => tab.id === activeTabId) || null,
    tabLabel,
    renderTabs,
    syncTabsDom,
    createNewFolder,
    hideTabContextMenu,
    hideFolderDropdown,
    hasOpenMenu: () => contextMenuTabId !== null || openFolderDropdownId !== null,
    handleEscape,
    handleOutsideClick,
  };
}
