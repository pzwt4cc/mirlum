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

function estimateMenuHeight(items: ContextMenuItem[]): number {
  let height = 16;
  for (const item of items) {
    if (item.type === "separator") height += 9;
    else if (item.type === "label") height += 22;
    else height += 28;
  }
  return height + 16;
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

export function closeContextMenu(): boolean {
  if (!contextMenuState.open) return false;
  contextMenuState.open = false;
  contextMenuState.items = [];
  contextMenuState.preserveFocus = false;
  contextMenuState.overlayHeight = 0;
  return true;
}
