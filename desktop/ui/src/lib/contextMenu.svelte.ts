import { invoke, listen } from "./api.js";

export type ContextMenuItem =
  | {
      type?: "item";
      id?: string;
      label: string;
      icon?: string;
      disabled?: boolean;
      checked?: boolean;
      danger?: boolean;
      action: () => void | Promise<void>;
    }
  | {
      type: "separator";
    }
  | {
      type: "label";
      label: string;
    };

export interface ContextMenuOptions {
  preserveFocus?: boolean;
  needsOverlay?: boolean;
  overlayHeight?: number;
}

export const contextMenuState = $state({
  open: false,
  x: 0,
  y: 0,
  items: [] as ContextMenuItem[],
  preserveFocus: false,
  overlayHeight: 0,
});

let nativeMenuOpen = false;
let nativeListenersReady = false;
const nativeActions = new Map<number, () => void | Promise<void>>();

function ensureNativeListeners() {
  if (nativeListenersReady) return;
  nativeListenersReady = true;
  listen("context-menu-action", (event: { payload: number }) => {
    const fn = nativeActions.get(event.payload);
    nativeActions.clear();
    nativeMenuOpen = false;
    fn?.();
  }).catch(() => {});
  listen("context-menu-closed", () => {
    nativeActions.clear();
    nativeMenuOpen = false;
  }).catch(() => {});
}

function estimateMenuHeight(items: ContextMenuItem[]): number {
  let height = 16;
  for (const item of items) {
    if (item.type === "separator") height += 9;
    else if (item.type === "label") height += 22;
    else height += 28;
  }
  return height + 16;
}

function openHtmlContextMenu(
  x: number,
  y: number,
  items: ContextMenuItem[],
  options: ContextMenuOptions
) {
  const needsOverlay = options.needsOverlay ?? true;
  const overlayHeight = needsOverlay
    ? (options.overlayHeight ?? estimateMenuHeight(items))
    : 0;
  contextMenuState.open = true;
  contextMenuState.x = x;
  contextMenuState.y = y;
  contextMenuState.items = items;
  contextMenuState.preserveFocus = Boolean(options.preserveFocus);
  contextMenuState.overlayHeight = overlayHeight;
}

export function openContextMenu(
  eventOrPos: MouseEvent | { x: number; y: number },
  items: ContextMenuItem[],
  options: ContextMenuOptions = {}
) {
  let x = 8;
  let y = 8;
  if ("preventDefault" in eventOrPos && typeof eventOrPos.preventDefault === "function") {
    eventOrPos.preventDefault();
    eventOrPos.stopPropagation();
    x = eventOrPos.clientX;
    y = eventOrPos.clientY;
  } else {
    x = eventOrPos.x;
    y = eventOrPos.y;
  }
  if (!items.length) {
    closeContextMenu();
    return;
  }
  if (options.preserveFocus) {
    openHtmlContextMenu(x, y, items, options);
    return;
  }
  ensureNativeListeners();
  nativeActions.clear();
  const payload = items.map((item, idx) => {
    if (item.type === "separator") return { kind: "separator" };
    if (item.type === "label") return { kind: "label", label: item.label };
    nativeActions.set(idx, item.action);
    return {
      kind: "item",
      label: item.label,
      icon: item.icon ?? null,
      disabled: Boolean(item.disabled),
      checked: item.checked ?? null,
      danger: Boolean(item.danger),
      action_id: idx,
    };
  });
  invoke("show_context_menu", { items: payload, x, y })
    .then((handled: boolean) => {
      if (handled) {
        contextMenuState.open = false;
        contextMenuState.items = [];
        contextMenuState.overlayHeight = 0;
        nativeMenuOpen = true;
      } else {
        nativeActions.clear();
        openHtmlContextMenu(x, y, items, options);
      }
    })
    .catch(() => {
      nativeActions.clear();
      openHtmlContextMenu(x, y, items, options);
    });
}

export function closeContextMenu(): boolean {
  let closed = false;
  if (nativeMenuOpen) {
    nativeMenuOpen = false;
    nativeActions.clear();
    invoke("close_folder_popup").catch(() => {});
    closed = true;
  }
  if (!contextMenuState.open) return closed;
  contextMenuState.open = false;
  contextMenuState.items = [];
  contextMenuState.preserveFocus = false;
  contextMenuState.overlayHeight = 0;
  return true;
}
