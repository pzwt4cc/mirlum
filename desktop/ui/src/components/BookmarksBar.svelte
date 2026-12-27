<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import Icon from "./Icon.svelte";
  import { invoke, listen } from "../lib/api.js";
  import { isContextMenuOpen, openContextMenu } from "../lib/contextMenu.svelte.js";
  import { t } from "../lib/i18n";
  import { easeOutExpo, motionDuration, pinForOutro, popover, unpinForIntro } from "../lib/motion.js";
  import { entryTitle, isHttpUrl, monogramChar } from "../lib/utils.js";
  import type {
    BookmarkEntry,
    BookmarksOverflowActionPayload,
    BookmarksOverflowDragPayload,
    BookmarksOverflowReorderPayload,
    Language,
    Tab,
    Theme,
  } from "../lib/types.js";

  const BAR_GAP = 2;
  const OVERFLOW_BTN_WIDTH = 26;
  const OVERFLOW_POPUP_WIDTH = 260;
  const DRAG_THRESHOLD_PX = 5;
  const DRAG_GAP_SHIFT_PX = 14;
  const OVERFLOW_HOVER_OPEN_MS = 350;

  interface ChipMetric {
    url: string;
    left: number;
    right: number;
    centerX: number;
  }

  interface DragGhostState {
    url: string;
    x: number;
    y: number;
    offsetX: number;
    offsetY: number;
  }

  interface Props {
    visible?: boolean;
    bookmarks?: BookmarkEntry[];
    tabs?: Tab[];
    lang?: Language | string;
    theme?: Theme;
    needsMenuOverlay?: boolean;
    canBookmarkCurrent?: boolean;
    onOpenUrl?: (url: string, inNewTab?: boolean) => void;
    onAddCurrentBookmark?: () => void;
    onRenameBookmark?: (url: string, title: string) => Promise<unknown> | void;
    onRemoveBookmark?: (url: string) => void;
    onReorderBookmark?: (url: string, toIndex: number) => Promise<unknown> | void;
    onHideBookmarksBar?: () => void;
    onOverflowOverlayChange?: (height: number) => void;
  }

  let {
    visible = false,
    bookmarks = [],
    tabs = [],
    lang = "en",
    theme = "dark",
    needsMenuOverlay = false,
    canBookmarkCurrent = false,
    onOpenUrl = () => {},
    onAddCurrentBookmark = () => {},
    onRenameBookmark = () => {},
    onRemoveBookmark = () => {},
    onReorderBookmark = () => {},
    onHideBookmarksBar = () => {},
    onOverflowOverlayChange = () => {},
  }: Props = $props();

  let barEl = $state<HTMLDivElement | null>(null);
  let itemsEl = $state<HTMLDivElement | null>(null);
  let measureEl = $state<HTMLDivElement | null>(null);
  let overflowBtnEl = $state<HTMLButtonElement | null>(null);
  let fallbackPopupEl = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const active = overflowOpen && nativeOverflowSupported === false && overflowItems.length > 0;
    if (!active) {
      onOverflowOverlayChange(0);
      return;
    }
    const measured = fallbackPopupEl ? fallbackPopupEl.offsetHeight + 16 : 0;
    const estimated = Math.min(356, overflowItems.length * 32 + 24);
    onOverflowOverlayChange(Math.max(measured, estimated));
  });

  let failedFavicons = $state<Record<string, boolean>>({});
  let renamingUrl = $state<string | null>(null);
  let renameValue = $state("");
  let renameInputEl = $state<HTMLInputElement | null>(null);
  let pendingTitles = $state<Record<string, string>>({});

  let optimisticOrder = $state<string[] | null>(null);
  let visibleCount = $state<number>(Number.MAX_SAFE_INTEGER);

  let overflowOpen = $state(false);
  let nativeOverflowSupported = $state<boolean | null>(null);
  let nativeOverflowVisible = $state(false);
  let nativeOverflowPending = false;
  let overflowGen = 0;
  let fallbackPos = $state({ x: 8, y: 72 });

  let draggingUrl = $state<string | null>(null);
  let dragFromIndex = $state<number | null>(null);
  let dragGhost = $state<DragGhostState | null>(null);
  let dropSlot = $state<number | null>(null);
  let dropIndicatorX = $state<number | null>(null);
  let overflowDraggingUrl = $state<string | null>(null);
  let overflowDragOut = $state(false);
  let overflowDropSlot = $state<number | null>(null);
  let overflowDragFromIndex = $state<number | null>(null);
  let overflowBtnDropTarget = $state(false);
  let externalNativeDropSlot: number | null = null;
  let overflowHoverTimer: ReturnType<typeof setTimeout> | null = null;
  let suppressClickUntil = 0;
  let suppressMotionUntil = 0;
  let hasMeasuredOnce = false;
  let activeDragCleanup: (() => void) | null = null;
  let barMetricsSnapshot: { barLeft: number; barWidth: number; chips: ChipMetric[] } | null = null;

  function suppressLayoutMotion(ms = 220) {
    suppressMotionUntil = Math.max(suppressMotionUntil, Date.now() + ms);
  }

  function isMotionSuppressed(): boolean {
    return (
      Date.now() < suppressMotionUntil ||
      draggingUrl !== null ||
      overflowDraggingUrl !== null
    );
  }

  function flipTranslate(_node: Element, { from, to }: { from: DOMRect; to: DOMRect }) {
    if (isMotionSuppressed()) {
      return { duration: 0, css: () => "" };
    }
    const dx = from.left - to.left;
    const dy = from.top - to.top;
    return {
      duration: Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5 ? 0 : motionDuration(160),
      easing: easeOutExpo,
      css: (_t: number, u: number) => `transform: translate3d(${u * dx}px, ${u * dy}px, 0);`,
    };
  }

  function chipPopover(node: Element) {
    if (isMotionSuppressed()) {
      return { duration: 0, css: () => "" };
    }
    return popover(node, { y: -3, startScale: 0.94, duration: 140 });
  }

  function computeVisibleCount(
    widths: number[],
    availableWidth: number,
    overflowBtnWidth: number,
    gap: number
  ): number {
    const n = widths.length;
    if (n === 0 || availableWidth <= 0) return 0;
    let total = 0;
    for (let i = 0; i < n; i++) {
      total += widths[i] + (i > 0 ? gap : 0);
    }
    if (total <= availableWidth) return n;
    const budget = Math.max(0, availableWidth - overflowBtnWidth - gap);
    let used = 0;
    let count = 0;
    for (let i = 0; i < n; i++) {
      const need = widths[i] + (i > 0 ? gap : 0);
      if (used + need <= budget) {
        used += need;
        count = i + 1;
      } else {
        break;
      }
    }
    return count;
  }

  $effect(() => {
    if (!visible && renamingUrl !== null) {
      renamingUrl = null;
    } else if (renamingUrl !== null && !bookmarks.some((b) => b.url === renamingUrl)) {
      renamingUrl = null;
    }
  });

  $effect(() => {
    if (!optimisticOrder) return;
    const currentUrls = bookmarks.map((b) => b.url);
    if (
      currentUrls.length === optimisticOrder.length &&
      currentUrls.every((u, i) => u === optimisticOrder![i])
    ) {
      optimisticOrder = null;
    }
  });

  $effect(() => {
    const keys = Object.keys(pendingTitles);
    if (!keys.length) return;
    let next: Record<string, string> | null = null;
    for (const url of keys) {
      const bm = bookmarks.find((b) => b.url === url);
      if (!bm || bm.title === pendingTitles[url]) {
        if (!next) next = { ...pendingTitles };
        delete next[url];
      }
    }
    if (next) pendingTitles = next;
  });

  let orderedBookmarks = $derived.by(() => {
    if (!optimisticOrder) return bookmarks;
    const byUrl = new Map(bookmarks.map((b) => [b.url, b]));
    const out: BookmarkEntry[] = [];
    for (const url of optimisticOrder) {
      const entry = byUrl.get(url);
      if (entry) {
        out.push(entry);
        byUrl.delete(url);
      }
    }
    for (const entry of byUrl.values()) {
      out.push(entry);
    }
    return out;
  });

  let tabFaviconsByOrigin = $derived.by(() => {
    const map = new Map<string, string>();
    for (const tab of tabs) {
      if (!tab.favicon || !isHttpUrl(tab.favicon) || !isHttpUrl(tab.url)) continue;
      try {
        const origin = new URL(tab.url).origin;
        if (!map.has(origin)) map.set(origin, tab.favicon);
      } catch {}
    }
    return map;
  });

  function faviconUrl(url: string): string {
    if (!isHttpUrl(url)) return "";
    try {
      const origin = new URL(url).origin;
      const fromTab = tabFaviconsByOrigin.get(origin);
      if (fromTab && !failedFavicons[fromTab]) return fromTab;
      const fallback = `${origin}/favicon.ico`;
      return failedFavicons[fallback] ? "" : fallback;
    } catch {
      return "";
    }
  }

  let items = $derived(
    orderedBookmarks.map((bm) => {
      const effectiveTitle = Object.prototype.hasOwnProperty.call(pendingTitles, bm.url)
        ? pendingTitles[bm.url]
        : bm.title;
      const displayBm = effectiveTitle === bm.title ? bm : { ...bm, title: effectiveTitle };
      return {
        bm: displayBm,
        iconSrc: faviconUrl(bm.url),
        monogram: monogramChar(bm.url),
      };
    })
  );

  let clampedVisibleCount = $derived(Math.min(visibleCount, items.length));

  let visibleItems = $derived.by(() => {
    const base = items.slice(0, clampedVisibleCount);
    if (renamingUrl !== null && !base.some((i) => i.bm.url === renamingUrl)) {
      const target = items.find((i) => i.bm.url === renamingUrl);
      if (target) {
        if (base.length > 0) {
          return [...base.slice(0, base.length - 1), target];
        }
        return [target];
      }
    }
    return base;
  });

  let overflowItems = $derived.by(() => {
    if (clampedVisibleCount >= items.length) return [];
    const shownUrls = new Set(visibleItems.map((i) => i.bm.url));
    return items.filter((i) => !shownUrls.has(i.bm.url));
  });

  let ghostItem = $derived(
    dragGhost ? items.find((i) => i.bm.url === dragGhost!.url) ?? null : null
  );

  let layoutSignature = $derived(
    items.map((item) => `${item.bm.url}\0${entryTitle(item.bm)}`).join("\n")
  );

  function recalcOverflow(fromResize = false) {
    if (!visible || !barEl || !measureEl || renamingUrl !== null) return;
    if (fromResize || !hasMeasuredOnce) {
      suppressLayoutMotion(220);
      hasMeasuredOnce = true;
    }
    const style = getComputedStyle(barEl);
    const padX = (parseFloat(style.paddingLeft) || 0) + (parseFloat(style.paddingRight) || 0);
    const available = barEl.clientWidth - padX;
    if (available <= 0) return;
    const chips = measureEl.children;
    const widths: number[] = [];
    for (let i = 0; i < chips.length; i++) {
      const el = chips[i] as HTMLElement;
      widths.push(Math.ceil(el.getBoundingClientRect().width));
    }
    const next = computeVisibleCount(widths, available, OVERFLOW_BTN_WIDTH, BAR_GAP);
    if (next !== visibleCount) {
      visibleCount = next;
    }
  }

  $effect(() => {
    if (!visible || !barEl) return;
    const el = barEl;
    const ro = new ResizeObserver(() => {
      recalcOverflow(true);
    });
    ro.observe(el);
    return () => ro.disconnect();
  });

  $effect(() => {
    const _sig = layoutSignature;
    const _vis = visible;
    const _renaming = renamingUrl;
    if (!_vis || _renaming !== null) return;
    let cancelled = false;
    tick().then(() => {
      if (!cancelled) recalcOverflow(false);
    });
    return () => {
      cancelled = true;
    };
  });

  function snapshotBarMetrics() {
    const container = itemsEl ?? barEl;
    if (!container) return null;
    const containerRect = container.getBoundingClientRect();
    const chipEls = Array.from(
      container.querySelectorAll<HTMLElement>(".bookmark-chip[data-bm-url]")
    );
    const chips: ChipMetric[] = chipEls.map((el) => {
      const rect = el.getBoundingClientRect();
      return {
        url: el.dataset.bmUrl || "",
        left: rect.left,
        right: rect.right,
        centerX: rect.left + rect.width / 2,
      };
    });
    return {
      barLeft: containerRect.left,
      barWidth: containerRect.width,
      chips,
    };
  }

  function computeDropFromMetrics(
    clientX: number,
    snap: { barLeft: number; barWidth: number; chips: ChipMetric[] },
    fromIndex: number | null
  ): { slot: number; x: number | null } {
    const chips = snap.chips;
    if (chips.length === 0) {
      return { slot: 0, x: 2 };
    }
    let slot = chips.length;
    for (let i = 0; i < chips.length; i++) {
      if (clientX < chips[i].centerX) {
        slot = i;
        break;
      }
    }
    if (fromIndex !== null && (slot === fromIndex || slot === fromIndex + 1)) {
      return { slot, x: null };
    }
    let x: number;
    if (slot === 0) {
      x = chips[0].left - snap.barLeft + Math.floor(DRAG_GAP_SHIFT_PX / 2) - 1;
    } else if (slot >= chips.length) {
      x = chips[chips.length - 1].right - snap.barLeft + 2;
    } else {
      x = (chips[slot - 1].right + chips[slot].left + DRAG_GAP_SHIFT_PX) / 2 - snap.barLeft - 1;
    }
    return { slot, x: Math.max(2, Math.min(Math.max(2, snap.barWidth - 4), x)) };
  }

  function chipTransform(idx: number): string | undefined {
    if (dropSlot === null || dropIndicatorX === null || idx < dropSlot) return undefined;
    return `translate3d(${DRAG_GAP_SHIFT_PX}px, 0, 0)`;
  }

  function applyOptimisticReorder(url: string, toIndex: number) {
    const prevUrls = orderedBookmarks.map((b) => b.url);
    const nextUrls = [...prevUrls];
    const actualFrom = nextUrls.indexOf(url);
    if (actualFrom === -1) return;
    const clampedTo = Math.max(0, Math.min(toIndex, nextUrls.length - 1));
    if (clampedTo === actualFrom) return;
    suppressLayoutMotion(220);
    const [moved] = nextUrls.splice(actualFrom, 1);
    nextUrls.splice(clampedTo, 0, moved);
    optimisticOrder = nextUrls;
    Promise.resolve(onReorderBookmark(url, clampedTo)).catch(() => {
      optimisticOrder = null;
    });
  }

  function reorderOverflowByLocalSlot(url: string, toSlot: number) {
    const targetBm = overflowItems[toSlot]?.bm;
    if (!targetBm) return;
    const globalTo = orderedBookmarks.findIndex((b) => b.url === targetBm.url);
    if (globalTo === -1) return;
    applyOptimisticReorder(url, globalTo);
  }

  function moveVisibleBookmarkToOverflow(url: string, slot: number | null) {
    if (orderedBookmarks.length < 2) return;
    if (slot === null || slot >= overflowItems.length) {
      applyOptimisticReorder(url, orderedBookmarks.length - 1);
      return;
    }
    const anchorUrl = overflowItems[slot]?.bm.url;
    if (!anchorUrl) {
      applyOptimisticReorder(url, orderedBookmarks.length - 1);
      return;
    }
    const fromIdx = orderedBookmarks.findIndex((b) => b.url === url);
    const anchorIdx = orderedBookmarks.findIndex((b) => b.url === anchorUrl);
    if (fromIdx === -1 || anchorIdx === -1) return;
    const toIdx = fromIdx < anchorIdx ? anchorIdx - 1 : anchorIdx;
    applyOptimisticReorder(url, toIdx);
  }

  function clearOverflowHoverTimer() {
    if (overflowHoverTimer !== null) {
      clearTimeout(overflowHoverTimer);
      overflowHoverTimer = null;
    }
  }

  function isPointerOverBar(x: number, y: number): boolean {
    if (!barEl) return false;
    const rect = barEl.getBoundingClientRect();
    return y >= rect.top - 16 && y <= rect.bottom + 16 && x >= rect.left - 8 && x <= rect.right + 8;
  }

  function clampGhostPos(x: number, y: number, offsetX: number, offsetY: number) {
    const maxX = Math.max(6, (typeof window !== "undefined" ? window.innerWidth : 1200) - 174);
    const maxY = Math.max(4, (typeof window !== "undefined" ? window.innerHeight : 800) - 32);
    return {
      x: Math.max(6, Math.min(maxX, x - offsetX)),
      y: Math.max(4, Math.min(maxY, y - offsetY)),
    };
  }

  function resetDragState() {
    draggingUrl = null;
    dragFromIndex = null;
    dragGhost = null;
    dropSlot = null;
    dropIndicatorX = null;
    clearOverflowHoverTimer();
    overflowDraggingUrl = null;
    overflowDragOut = false;
    overflowDropSlot = null;
    overflowDragFromIndex = null;
    overflowBtnDropTarget = false;
    externalNativeDropSlot = null;
    barMetricsSnapshot = null;
  }

  function cancelDrag() {
    activeDragCleanup?.();
    activeDragCleanup = null;
    resetDragState();
  }

  function hideOverflowPopup() {
    const shouldHideNative = nativeOverflowVisible || nativeOverflowPending;
    overflowGen += 1;
    nativeOverflowPending = false;
    nativeOverflowVisible = false;
    overflowOpen = false;
    if (shouldHideNative) {
      invoke("hide_bookmarks_overflow_popup").catch(() => {});
    }
  }

  function showOverflowPopup(dropMode = false) {
    if (!overflowBtnEl || overflowItems.length === 0) return;
    const rect = overflowBtnEl.getBoundingClientRect();
    const x = Math.max(8, rect.right - OVERFLOW_POPUP_WIDTH);
    const y = rect.bottom + 4;
    fallbackPos = { x, y };
    overflowOpen = true;

    if (nativeOverflowSupported === false) return;
    const gen = ++overflowGen;
    nativeOverflowPending = true;
    invoke("show_bookmarks_overflow_popup", {
      items: overflowItems.map((item) => ({
        title: entryTitle(item.bm),
        url: item.bm.url,
        favicon: item.iconSrc || null,
        monogram: item.monogram || "",
      })),
      labels: {
        open: t("open", lang),
        open_in_new_tab: t("openInNewTab", lang),
        rename: t("renameBookmark", lang),
        remove: t("removeBookmark", lang),
      },
      x,
      y,
      width: OVERFLOW_POPUP_WIDTH,
      theme,
      popupGen: gen,
      dropMode,
    })
      .then((ok) => {
        if (gen !== overflowGen) {
          if (ok && !overflowOpen) {
            invoke("hide_bookmarks_overflow_popup").catch(() => {});
          }
          return;
        }
        nativeOverflowPending = false;
        if (ok) {
          nativeOverflowSupported = true;
          nativeOverflowVisible = true;
        } else {
          nativeOverflowSupported = false;
          nativeOverflowVisible = false;
        }
      })
      .catch(() => {
        if (gen !== overflowGen) return;
        nativeOverflowPending = false;
        nativeOverflowSupported = false;
        nativeOverflowVisible = false;
      });
  }

  function toggleOverflowPopup(event: MouseEvent) {
    event.stopPropagation();
    if (Date.now() < suppressClickUntil) return;
    if (overflowOpen) {
      hideOverflowPopup();
    } else {
      showOverflowPopup(false);
    }
  }

  $effect(() => {
    if (!visible || overflowItems.length === 0) {
      if (overflowOpen || nativeOverflowVisible || nativeOverflowPending) {
        hideOverflowPopup();
      }
    }
  });

  function handleExternalOverflowDrag(payload: BookmarksOverflowDragPayload) {
    if (!payload?.url) return;
    if (payload.phase === "cancel") {
      resetDragState();
      return;
    }
    if (payload.phase === "move") {
      if (!barMetricsSnapshot || overflowDraggingUrl !== payload.url) {
        barMetricsSnapshot = snapshotBarMetrics();
      }
      overflowDraggingUrl = payload.url;
      draggingUrl = null;
      dragFromIndex = null;
      const overBar = isPointerOverBar(payload.x, payload.y);
      overflowDragOut = true;
      const pos = clampGhostPos(payload.x, payload.y, 48, 12);
      dragGhost = {
        url: payload.url,
        x: pos.x,
        y: pos.y,
        offsetX: 48,
        offsetY: 12,
      };
      if (overBar && barMetricsSnapshot) {
        const { slot, x } = computeDropFromMetrics(payload.x, barMetricsSnapshot, null);
        dropSlot = slot;
        dropIndicatorX = x;
      } else {
        dropSlot = null;
        dropIndicatorX = null;
      }
      return;
    }
    if (payload.phase === "drop") {
      const snap = barMetricsSnapshot ?? snapshotBarMetrics();
      const overBar = isPointerOverBar(payload.x, payload.y);
      if (overBar && snap) {
        const { slot } = computeDropFromMetrics(payload.x, snap, null);
        const clampedSlot = Math.max(0, Math.min(slot, visibleItems.length));
        applyOptimisticReorder(payload.url, clampedSlot);
      }
      resetDragState();
    }
  }

  onMount(() => {
    const unsubs: Array<() => void> = [];
    let disposed = false;

    const sub = <T,>(eventName: string, handler: (e: { payload: T }) => void) => {
      listen(eventName, handler)
        .then((unsub) => {
          if (disposed) unsub();
          else unsubs.push(unsub);
        })
        .catch(() => {});
    };

    sub<BookmarksOverflowActionPayload>("bookmarks-overflow-action", ({ payload }) => {
      if (!payload?.url) return;
      overflowOpen = false;
      nativeOverflowVisible = false;
      nativeOverflowPending = false;
      resetDragState();
      if (payload.action === "open") {
        onOpenUrl(payload.url, false);
      } else if (payload.action === "open_new_tab") {
        onOpenUrl(payload.url, true);
      } else if (payload.action === "rename") {
        const bm = orderedBookmarks.find((b) => b.url === payload.url);
        if (bm) startRename(bm);
      } else if (payload.action === "remove") {
        onRemoveBookmark(payload.url);
      }
    });

    sub<BookmarksOverflowReorderPayload>("bookmarks-overflow-reorder", ({ payload }) => {
      if (!payload?.url || typeof payload.to_slot !== "number") return;
      reorderOverflowByLocalSlot(payload.url, payload.to_slot);
    });

    sub<BookmarksOverflowDragPayload>("bookmarks-overflow-drag", ({ payload }) => {
      handleExternalOverflowDrag(payload);
    });

    sub<number | null>("bookmarks-overflow-external-slot", ({ payload }) => {
      externalNativeDropSlot = typeof payload === "number" ? payload : null;
    });

    sub<number>("bookmarks-overflow-closed", ({ payload }) => {
      if (payload === overflowGen) {
        overflowOpen = false;
        nativeOverflowVisible = false;
        nativeOverflowPending = false;
        if (overflowDraggingUrl !== null) {
          resetDragState();
        }
      }
    });

    const onDocMousedown = (event: MouseEvent) => {
      if (!overflowOpen || nativeOverflowVisible) return;
      const target = event.target instanceof Element ? event.target : null;
      if (target?.closest(".bookmarks-overflow-popup, #bookmarks-overflow-btn")) return;
      hideOverflowPopup();
    };
    document.addEventListener("mousedown", onDocMousedown, true);

    return () => {
      disposed = true;
      document.removeEventListener("mousedown", onDocMousedown, true);
      activeDragCleanup?.();
      hideOverflowPopup();
      for (const unsub of unsubs) unsub();
    };
  });

  function markFaviconFailed(src: string) {
    if (!src || failedFavicons[src]) return;
    failedFavicons = { ...failedFavicons, [src]: true };
  }

  async function startRename(bm: BookmarkEntry) {
    hideOverflowPopup();
    renamingUrl = bm.url;
    renameValue = entryTitle(bm);
    await tick();
    renameInputEl?.focus();
    renameInputEl?.select();
  }

  function clearPendingTitle(url: string, expected: string) {
    if (pendingTitles[url] !== expected) return;
    const next = { ...pendingTitles };
    delete next[url];
    pendingTitles = next;
  }

  function finishRename(url: string, commit: boolean) {
    if (renamingUrl !== url) return;
    renamingUrl = null;
    const nextTitle = renameValue.trim();
    if (!commit || !nextTitle) return;
    const current = bookmarks.find((b) => b.url === url);
    if (current && current.title === nextTitle) {
      if (Object.prototype.hasOwnProperty.call(pendingTitles, url)) {
        clearPendingTitle(url, pendingTitles[url]);
      }
      return;
    }
    pendingTitles = { ...pendingTitles, [url]: nextTitle };
    Promise.resolve(onRenameBookmark(url, nextTitle)).catch(() => {
      clearPendingTitle(url, nextTitle);
    });
  }

  export function handleEscape(): boolean {
    if (draggingUrl !== null || overflowDraggingUrl !== null) {
      cancelDrag();
      return true;
    }
    if (overflowOpen) {
      hideOverflowPopup();
      return true;
    }
    if (renamingUrl !== null) {
      finishRename(renamingUrl, false);
      return true;
    }
    return false;
  }

  function isPointOnOverflowBtn(x: number, y: number): boolean {
    if (overflowItems.length === 0 || !overflowBtnEl) return false;
    const rect = overflowBtnEl.getBoundingClientRect();
    return x >= rect.left - 6 && x <= rect.right + 8 && y >= rect.top - 14 && y <= rect.bottom + 14;
  }

  function startChipPointerDrag(url: string, fromIndex: number, event: PointerEvent) {
    if (event.button !== 0 || renamingUrl !== null || orderedBookmarks.length < 2) return;
    cancelDrag();

    const sourceEl = event.currentTarget as HTMLElement;
    const pointerId = event.pointerId;
    const startX = event.clientX;
    const startY = event.clientY;
    const sourceRect = sourceEl.getBoundingClientRect();
    const grabOffsetX = Math.max(8, Math.min(sourceRect.width - 8, startX - sourceRect.left));
    const grabOffsetY = Math.max(6, Math.min(sourceRect.height - 4, startY - sourceRect.top));
    let active = false;
    let currentSlot: number | null = null;
    let overOverflowBtn = false;
    let inNativePopupArea = false;
    let fallbackExternalSlot: number | null = null;
    let autoOpenedOverflow = false;
    let sentNativeDropHint = false;
    let captured = false;
    let snap = snapshotBarMetrics();

    const releaseCapture = () => {
      if (!captured) return;
      captured = false;
      try {
        if (sourceEl.hasPointerCapture(pointerId)) {
          sourceEl.releasePointerCapture(pointerId);
        }
      } catch {}
    };

    const clearNativeHint = () => {
      if (sentNativeDropHint) {
        sentNativeDropHint = false;
        externalNativeDropSlot = null;
        invoke("set_bookmarks_overflow_drop_hint", { active: false, x: 0, y: 0 }).catch(() => {});
      }
    };

    const onMove = (moveEvent: PointerEvent) => {
      if (moveEvent.pointerId !== pointerId) return;
      if (!active) {
        if (Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) < DRAG_THRESHOLD_PX) {
          return;
        }
        active = true;
        try {
          sourceEl.setPointerCapture(pointerId);
          captured = true;
        } catch {}
        snap = snapshotBarMetrics();
        barMetricsSnapshot = snap;
        draggingUrl = url;
        dragFromIndex = fromIndex;
        hideOverflowPopup();
      }
      moveEvent.preventDefault();
      const cx = moveEvent.clientX;
      const cy = moveEvent.clientY;
      const pos = clampGhostPos(cx, cy, grabOffsetX, grabOffsetY);
      dragGhost = {
        url,
        x: pos.x,
        y: pos.y,
        offsetX: grabOffsetX,
        offsetY: grabOffsetY,
      };

      const btnRect = overflowItems.length > 0 ? overflowBtnEl?.getBoundingClientRect() : null;
      const onBtn = isPointOnOverflowBtn(cx, cy);
      const fallbackRect =
        overflowOpen && nativeOverflowSupported === false
          ? fallbackPopupEl?.getBoundingClientRect()
          : null;
      const onFallbackPopup = Boolean(
        fallbackRect &&
          btnRect &&
          cx >= fallbackRect.left - 8 &&
          cx <= fallbackRect.right + 8 &&
          cy >= btnRect.bottom - 2 &&
          cy <= fallbackRect.bottom + 8
      );
      const onNativePopup = Boolean(
        !onBtn &&
          overflowOpen &&
          nativeOverflowVisible &&
          btnRect &&
          cx >= btnRect.right - OVERFLOW_POPUP_WIDTH - 12 &&
          cx <= btnRect.right + 12 &&
          cy >= btnRect.bottom - 2 &&
          cy <= btnRect.bottom + 360
      );

      overOverflowBtn = onBtn;
      inNativePopupArea = onNativePopup;

      if (onBtn) {
        overflowBtnDropTarget = true;
        currentSlot = null;
        dropSlot = null;
        dropIndicatorX = null;
        fallbackExternalSlot = null;
        overflowDropSlot = null;
        clearNativeHint();
        if (!overflowOpen && overflowHoverTimer === null) {
          overflowHoverTimer = setTimeout(() => {
            overflowHoverTimer = null;
            if (draggingUrl === url && overflowBtnDropTarget && overflowItems.length > 0) {
              autoOpenedOverflow = true;
              showOverflowPopup(true);
            }
          }, OVERFLOW_HOVER_OPEN_MS);
        }
        return;
      }

      clearOverflowHoverTimer();
      overflowBtnDropTarget = false;

      if (onFallbackPopup && fallbackPopupEl) {
        currentSlot = null;
        dropSlot = null;
        dropIndicatorX = null;
        clearNativeHint();
        const rowEls = Array.from(
          fallbackPopupEl.querySelectorAll<HTMLElement>(".bookmarks-overflow-item")
        );
        let slot = rowEls.length;
        for (let i = 0; i < rowEls.length; i++) {
          const rect = rowEls[i].getBoundingClientRect();
          if (cy < rect.top + rect.height / 2) {
            slot = i;
            break;
          }
        }
        fallbackExternalSlot = slot;
        overflowDropSlot = slot;
        return;
      }

      if (onNativePopup) {
        currentSlot = null;
        dropSlot = null;
        dropIndicatorX = null;
        fallbackExternalSlot = null;
        overflowDropSlot = null;
        sentNativeDropHint = true;
        invoke("set_bookmarks_overflow_drop_hint", { active: true, x: cx, y: cy }).catch(() => {});
        return;
      }

      fallbackExternalSlot = null;
      overflowDropSlot = null;
      clearNativeHint();
      if (autoOpenedOverflow) {
        autoOpenedOverflow = false;
        hideOverflowPopup();
      }
      if (snap) {
        const { slot, x } = computeDropFromMetrics(cx, snap, fromIndex);
        currentSlot = slot;
        dropSlot = slot;
        dropIndicatorX = x;
      }
    };

    const finish = (commit: boolean, upEvent?: PointerEvent) => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      activeDragCleanup = null;
      releaseCapture();
      clearOverflowHoverTimer();

      const droppedOnBtn = upEvent
        ? isPointOnOverflowBtn(upEvent.clientX, upEvent.clientY)
        : overOverflowBtn;
      const targetFallbackSlot = fallbackExternalSlot;
      const targetNativeSlot = externalNativeDropSlot;
      const targetInNative = inNativePopupArea;
      const targetCurrentSlot = currentSlot;
      clearNativeHint();

      if (active) {
        suppressClickUntil = Date.now() + 250;
        if (commit) {
          if (droppedOnBtn) {
            autoOpenedOverflow = false;
            hideOverflowPopup();
            moveVisibleBookmarkToOverflow(url, null);
          } else if (targetFallbackSlot !== null) {
            autoOpenedOverflow = false;
            hideOverflowPopup();
            moveVisibleBookmarkToOverflow(url, targetFallbackSlot);
          } else if (targetInNative && targetNativeSlot !== null) {
            autoOpenedOverflow = false;
            hideOverflowPopup();
            moveVisibleBookmarkToOverflow(url, targetNativeSlot);
          } else if (
            targetCurrentSlot !== null &&
            targetCurrentSlot !== fromIndex &&
            targetCurrentSlot !== fromIndex + 1
          ) {
            const toIndex = targetCurrentSlot > fromIndex ? targetCurrentSlot - 1 : targetCurrentSlot;
            applyOptimisticReorder(url, toIndex);
          }
        }
        if (autoOpenedOverflow) {
          autoOpenedOverflow = false;
          hideOverflowPopup();
        }
      }
      resetDragState();
    };

    const onUp = (upEvent: PointerEvent) => {
      if (upEvent.pointerId !== pointerId) return;
      finish(true, upEvent);
    };
    const onCancel = (cancelEvent: PointerEvent) => {
      if (cancelEvent.pointerId !== pointerId) return;
      finish(false);
    };

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    activeDragCleanup = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      releaseCapture();
      clearOverflowHoverTimer();
      clearNativeHint();
      if (autoOpenedOverflow) {
        autoOpenedOverflow = false;
        hideOverflowPopup();
      }
    };
  }

  function startFallbackOverflowDrag(url: string, fromLocalIndex: number, event: PointerEvent) {
    if (event.button !== 0 || overflowItems.length === 0) return;
    cancelDrag();

    const startX = event.clientX;
    const startY = event.clientY;
    let active = false;
    let draggingOut = false;
    let currentLocalSlot: number | null = null;
    let currentBarSlot: number | null = null;
    const snap = snapshotBarMetrics();

    const onMove = (moveEvent: PointerEvent) => {
      if (!active) {
        if (Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) < DRAG_THRESHOLD_PX) {
          return;
        }
        active = true;
        overflowDraggingUrl = url;
        overflowDragFromIndex = fromLocalIndex;
        barMetricsSnapshot = snap;
      }
      moveEvent.preventDefault();
      const popupRect = fallbackPopupEl?.getBoundingClientRect();
      const out = popupRect
        ? moveEvent.clientY < popupRect.top - 4 ||
          moveEvent.clientX < popupRect.left - 12 ||
          moveEvent.clientX > popupRect.right + 12 ||
          moveEvent.clientY > popupRect.bottom + 12
        : false;
      draggingOut = out;
      overflowDragOut = out;

      if (out) {
        currentLocalSlot = null;
        overflowDropSlot = null;
        const pos = clampGhostPos(moveEvent.clientX, moveEvent.clientY, 48, 12);
        dragGhost = { url, x: pos.x, y: pos.y, offsetX: 48, offsetY: 12 };
        if (isPointerOverBar(moveEvent.clientX, moveEvent.clientY) && snap) {
          const { slot, x } = computeDropFromMetrics(moveEvent.clientX, snap, null);
          currentBarSlot = slot;
          dropSlot = slot;
          dropIndicatorX = x;
        } else {
          currentBarSlot = null;
          dropSlot = null;
          dropIndicatorX = null;
        }
      } else {
        dragGhost = null;
        currentBarSlot = null;
        dropSlot = null;
        dropIndicatorX = null;
        if (fallbackPopupEl) {
          const rowEls = Array.from(
            fallbackPopupEl.querySelectorAll<HTMLElement>(".bookmarks-overflow-item")
          );
          let slot = rowEls.length;
          for (let i = 0; i < rowEls.length; i++) {
            const rect = rowEls[i].getBoundingClientRect();
            if (moveEvent.clientY < rect.top + rect.height / 2) {
              slot = i;
              break;
            }
          }
          currentLocalSlot = slot;
          overflowDropSlot =
            slot === fromLocalIndex || slot === fromLocalIndex + 1 ? null : slot;
        }
      }
    };

    const finish = (commit: boolean) => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      activeDragCleanup = null;

      if (active) {
        suppressClickUntil = Date.now() + 250;
        if (commit) {
          if (draggingOut && currentBarSlot !== null) {
            const clampedSlot = Math.max(0, Math.min(currentBarSlot, visibleItems.length));
            hideOverflowPopup();
            applyOptimisticReorder(url, clampedSlot);
          } else if (
            !draggingOut &&
            currentLocalSlot !== null &&
            currentLocalSlot !== fromLocalIndex &&
            currentLocalSlot !== fromLocalIndex + 1
          ) {
            const toLocal = currentLocalSlot > fromLocalIndex ? currentLocalSlot - 1 : currentLocalSlot;
            reorderOverflowByLocalSlot(url, toLocal);
          }
        }
      }
      resetDragState();
    };

    const onUp = () => finish(true);
    const onCancel = () => finish(false);

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    activeDragCleanup = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
    };
  }

  function openBookmarkMenu(bm: BookmarkEntry, event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    hideOverflowPopup();
    openContextMenu(
      event,
      [
        {
          id: "bm-open",
          label: t("open", lang),
          icon: "arrowRight",
          action: () => onOpenUrl(bm.url, false),
        },
        {
          id: "bm-open-new-tab",
          label: t("openInNewTab", lang),
          icon: "external",
          action: () => onOpenUrl(bm.url, true),
        },
        {
          id: "bm-rename",
          label: t("renameBookmark", lang),
          icon: "pencil",
          action: () => startRename(bm),
        },
        { type: "separator" },
        {
          id: "bm-remove",
          label: t("removeBookmark", lang),
          icon: "trash",
          danger: true,
          action: () => onRemoveBookmark(bm.url),
        },
      ],
      { needsOverlay: needsMenuOverlay }
    );
  }

  function openBarContextMenu(event: MouseEvent) {
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest(".bookmark-chip, .bookmarks-overflow-btn, input")) return;
    event.preventDefault();
    event.stopPropagation();
    hideOverflowPopup();
    openContextMenu(
      event,
      [
        {
          id: "bm-bar-add",
          label: t("addToBookmarks", lang),
          icon: "star",
          disabled: !canBookmarkCurrent,
          action: () => onAddCurrentBookmark(),
        },
        { type: "separator" },
        {
          id: "bm-bar-hide",
          label: t("hideBookmarksBar", lang),
          icon: "close",
          action: () => onHideBookmarksBar(),
        },
      ],
      { needsOverlay: needsMenuOverlay }
    );
  }
</script>

{#if visible}
  <div
    id="bookmarks-bar"
    class={["bookmarks-bar", (draggingUrl !== null || overflowDraggingUrl !== null) && "is-dragging"]}
    role="navigation"
    aria-label={t("bookmarksBar", lang)}
    bind:this={barEl}
    oncontextmenu={openBarContextMenu}
    transition:popover={{ y: -6, startScale: 1, duration: 150 }}
    onintrostart={(e) => unpinForIntro(e.currentTarget)}
    onoutrostart={(e) => pinForOutro(e.currentTarget)}
  >
    {#if items.length === 0}
      <span class="bookmarks-bar-empty" in:fade={{ duration: motionDuration(140) }}>
        <Icon name="star" />
        <span>{t("bookmarksBarEmpty", lang)}</span>
      </span>
    {:else}
      <div class="bookmarks-bar-measure" aria-hidden="true" bind:this={measureEl}>
        {#each items as item (item.bm.id || item.bm.url)}
          <span class="bookmark-chip">
            <span class="bookmark-chip-icon"></span>
            <span class="bookmark-chip-title">{entryTitle(item.bm)}</span>
          </span>
        {/each}
      </div>

      <div class="bookmarks-bar-items" bind:this={itemsEl}>
        {#each visibleItems as item, idx (item.bm.id || item.bm.url)}
          <div
            class={[
              "bookmark-chip",
              renamingUrl === item.bm.url && "renaming",
              draggingUrl === item.bm.url && "is-dragging",
            ]}
            style:transform={chipTransform(idx)}
            data-bm-url={item.bm.url}
            draggable="false"
            role="button"
            tabindex={renamingUrl === item.bm.url ? -1 : 0}
            title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
            ondragstart={(event) => event.preventDefault()}
            onpointerdown={(event) => startChipPointerDrag(item.bm.url, idx, event)}
            onclick={(event) => {
              if (Date.now() < suppressClickUntil) {
                event.preventDefault();
                return;
              }
              if (renamingUrl !== item.bm.url) onOpenUrl(item.bm.url, event.ctrlKey || event.metaKey);
            }}
            onkeydown={(event) => {
              if (renamingUrl !== item.bm.url && (event.key === "Enter" || event.key === " ")) {
                event.preventDefault();
                onOpenUrl(item.bm.url, event.ctrlKey || event.metaKey);
              }
            }}
            onmousedown={(event) => {
              if (renamingUrl !== item.bm.url && event.button === 1) event.preventDefault();
            }}
            onauxclick={(event) => {
              if (renamingUrl !== item.bm.url && event.button === 1) {
                event.preventDefault();
                onOpenUrl(item.bm.url, true);
              }
            }}
            oncontextmenu={(event) => {
              if (renamingUrl === item.bm.url) return;
              openBookmarkMenu(item.bm, event);
            }}
            animate:flipTranslate
            transition:chipPopover
          >
            <span class="bookmark-chip-icon" aria-hidden="true">
              {#if item.iconSrc}
                <img
                  class="bookmark-favicon"
                  draggable="false"
                  src={item.iconSrc}
                  alt=""
                  loading="lazy"
                  decoding="async"
                  referrerpolicy="no-referrer"
                  onerror={() => markFaviconFailed(item.iconSrc)}
                />
              {:else if item.monogram}
                <span class="tab-monogram">{item.monogram}</span>
              {:else}
                <Icon name="globe" />
              {/if}
            </span>
            {#if renamingUrl === item.bm.url}
              <span class="bookmark-rename-wrap">
                <span class="bookmark-rename-sizer" aria-hidden="true">{renameValue || " "}</span>
                <input
                  class="bookmark-rename-input"
                  type="text"
                  maxlength="120"
                  aria-label={t("renameBookmark", lang)}
                  bind:this={renameInputEl}
                  bind:value={renameValue}
                  onclick={(event) => event.stopPropagation()}
                  onkeydown={(event) => {
                    if (event.key === "Enter") {
                      event.preventDefault();
                      event.stopPropagation();
                      finishRename(item.bm.url, true);
                    } else if (event.key === "Escape") {
                      event.preventDefault();
                      event.stopPropagation();
                      finishRename(item.bm.url, false);
                    }
                  }}
                  onblur={() => {
                    if (isContextMenuOpen()) return;
                    finishRename(item.bm.url, true);
                  }}
                />
              </span>
            {:else}
              <span class="bookmark-chip-title">{entryTitle(item.bm)}</span>
            {/if}
          </div>
        {/each}

        {#if dropIndicatorX !== null && dropSlot !== null}
          <span
            class="bookmark-drop-indicator"
            aria-hidden="true"
            style:transform={`translate3d(${dropIndicatorX}px, 0, 0)`}
          ></span>
        {/if}
      </div>

      {#if overflowItems.length > 0}
        <button
          id="bookmarks-overflow-btn"
          class={[
            "bookmarks-overflow-btn",
            overflowOpen && "active",
            overflowBtnDropTarget && "is-drop-target",
          ]}
          type="button"
          title={t("moreBookmarks", lang)}
          aria-label={t("moreBookmarks", lang)}
          aria-haspopup="menu"
          aria-expanded={overflowOpen}
          bind:this={overflowBtnEl}
          onclick={toggleOverflowPopup}
        >
          <Icon name="moreHorizontal" />
        </button>
      {/if}
    {/if}
  </div>

  {#if dragGhost && ghostItem}
    <div
      class="bookmark-drag-ghost"
      aria-hidden="true"
      style:transform={`translate3d(${dragGhost.x}px, ${dragGhost.y}px, 0) scale(var(--ghost-scale, 1.04))`}
    >
      <span class="bookmark-chip-icon" aria-hidden="true">
        {#if ghostItem.iconSrc}
          <img
            class="bookmark-favicon"
            draggable="false"
            src={ghostItem.iconSrc}
            alt=""
            decoding="async"
            referrerpolicy="no-referrer"
          />
        {:else if ghostItem.monogram}
          <span class="tab-monogram">{ghostItem.monogram}</span>
        {:else}
          <Icon name="globe" />
        {/if}
      </span>
      <span class="bookmark-chip-title">{entryTitle(ghostItem.bm)}</span>
    </div>
  {/if}

  {#if overflowOpen && nativeOverflowSupported === false && overflowItems.length > 0}
    <div
      id="bookmarks-overflow-popup"
      class={["bookmarks-overflow-popup", overflowDragOut && "is-dragging-out"]}
      role="menu"
      style:left={`${fallbackPos.x}px`}
      style:top={`${fallbackPos.y}px`}
      bind:this={fallbackPopupEl}
      transition:popover={{ y: -4, startScale: 0.96, duration: 140 }}
    >
      {#each overflowItems as item, idx (item.bm.id || item.bm.url)}
        <button
          class={[
            "bookmarks-overflow-item",
            overflowDraggingUrl === item.bm.url && overflowDragFromIndex !== null && "is-dragging",
            !overflowDragOut && overflowDropSlot === idx && "is-drop-before",
            !overflowDragOut && overflowDropSlot === overflowItems.length && idx + 1 === overflowItems.length && "is-drop-after",
          ]}
          type="button"
          role="menuitem"
          title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
          onpointerdown={(event) => startFallbackOverflowDrag(item.bm.url, idx, event)}
          onclick={(event) => {
            if (Date.now() < suppressClickUntil) {
              event.preventDefault();
              return;
            }
            hideOverflowPopup();
            onOpenUrl(item.bm.url, event.ctrlKey || event.metaKey);
          }}
          onauxclick={(event) => {
            if (event.button === 1) {
              event.preventDefault();
              hideOverflowPopup();
              onOpenUrl(item.bm.url, true);
            }
          }}
          oncontextmenu={(event) => openBookmarkMenu(item.bm, event)}
        >
          <span class="bookmark-chip-icon" aria-hidden="true">
            {#if item.iconSrc}
              <img
                class="bookmark-favicon"
                draggable="false"
                src={item.iconSrc}
                alt=""
                loading="lazy"
                decoding="async"
                referrerpolicy="no-referrer"
                onerror={() => markFaviconFailed(item.iconSrc)}
              />
            {:else if item.monogram}
              <span class="tab-monogram">{item.monogram}</span>
            {:else}
              <Icon name="globe" />
            {/if}
          </span>
          <span class="bookmark-chip-title">{entryTitle(item.bm)}</span>
        </button>
      {/each}
    </div>
  {/if}
{/if}
