import { invoke, listen } from "./api.js";
import { createOverlayHold } from "./motion.js";
import type {
  ContextMenuItem,
  ContextMenuOptions,
  NativeContextMenuEntry,
} from "./types.js";

export const contextMenuState = $state({
  open: false,
  x: 0,
  y: 0,
  items: [] as ContextMenuItem[],
  preserveFocus: false,
  overlayHeight: 0,
});

let nativeMenuOpen = false;
let nativeMenuPending = false;
let nativeListenersReady = false;
let menuGen = 0;
let htmlMenuGen = 0;
const nativeActions = new Map<number, () => void | Promise<void>>();
let nativeOnClose: (() => void) | null = null;
let htmlOnClose: (() => void) | null = null;
const htmlOverlayHold = createOverlayHold(() =>
  finishHtmlContextMenuClose(htmlMenuGen),
);

export function isContextMenuOpen(): boolean {
  return contextMenuState.open || nativeMenuOpen || nativeMenuPending;
}

export function finishHtmlContextMenuClose(gen = htmlMenuGen): void {
  htmlOverlayHold.cancel();
  if (gen !== htmlMenuGen || contextMenuState.open) return;
  contextMenuState.items = [];
  contextMenuState.overlayHeight = 0;
}

function ensureNativeListeners() {
  if (nativeListenersReady) return;
  nativeListenersReady = true;
  listen("context-menu-action", (event) => {
    const fn = nativeActions.get(event.payload);
    nativeActions.clear();
    nativeOnClose = null;
    nativeMenuPending = false;
    nativeMenuOpen = false;
    fn?.();
  }).catch(() => {});
  listen("context-menu-closed", () => {
    nativeMenuPending = false;
    nativeMenuOpen = false;
    const closedGen = menuGen;
    // Defer clearing so an in-flight context-menu-action from the same click still runs.
    setTimeout(() => {
      if (closedGen === menuGen) {
        const onClose = nativeOnClose;
        nativeOnClose = null;
        nativeActions.clear();
        onClose?.();
      }
    }, 0);
  }).catch(() => {});
}

function estimateMenuHeight(items: ContextMenuItem[]): number {
  let height = 24;
  for (const item of items) {
    height += item.type === "separator" ? 9 : 32;
  }
  return height + 16;
}

function openHtmlContextMenu(
  x: number,
  y: number,
  items: ContextMenuItem[],
  options: ContextMenuOptions,
) {
  htmlMenuGen += 1;
  htmlOverlayHold.hold();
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
  htmlOnClose = options.onClose ?? null;
}

export function openContextMenu(
  eventOrPos: MouseEvent | { x: number; y: number },
  items: ContextMenuItem[],
  options: ContextMenuOptions = {},
) {
  let x = 8;
  let y = 8;
  if (
    "preventDefault" in eventOrPos &&
    typeof eventOrPos.preventDefault === "function"
  ) {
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
  ensureNativeListeners();
  const currentGen = ++menuGen;
  nativeMenuPending = true;
  nativeActions.clear();
  nativeOnClose = options.onClose ?? null;
  const payload: NativeContextMenuEntry[] = items.map((item, idx) => {
    if (item.type === "separator") return { kind: "separator" };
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
    .then((handled) => {
      if (currentGen !== menuGen || !nativeMenuPending) return;
      nativeMenuPending = false;
      if (handled) {
        htmlMenuGen += 1;
        htmlOverlayHold.cancel();
        contextMenuState.open = false;
        contextMenuState.items = [];
        contextMenuState.overlayHeight = 0;
        nativeMenuOpen = true;
      } else {
        nativeOnClose = null;
        nativeActions.clear();
        openHtmlContextMenu(x, y, items, options);
      }
    })
    .catch(() => {
      if (currentGen !== menuGen || !nativeMenuPending) return;
      nativeMenuPending = false;
      nativeOnClose = null;
      nativeActions.clear();
      openHtmlContextMenu(x, y, items, options);
    });
}

export function closeContextMenu(): boolean {
  let closed = false;
  if (nativeMenuOpen || nativeMenuPending) {
    menuGen += 1;
    nativeMenuPending = false;
    nativeMenuOpen = false;
    nativeOnClose = null;
    nativeActions.clear();
    invoke("close_folder_popup").catch(() => {});
    closed = true;
  }
  if (!contextMenuState.open) return closed;
  const onClose = htmlOnClose;
  htmlOnClose = null;
  contextMenuState.open = false;
  contextMenuState.preserveFocus = false;
  htmlOverlayHold.release(160);
  onClose?.();
  return true;
}
