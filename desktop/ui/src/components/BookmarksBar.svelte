<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import Icon from "./Icon.svelte";
  import { invoke, listen } from "../lib/api.js";
  import { isContextMenuOpen, openContextMenu } from "../lib/contextMenu.svelte.js";
  import { t } from "../lib/i18n";
  import { easeOutExpo, motionDuration, pinForOutro, popover, unpinForIntro } from "../lib/motion.js";
  import { entryTitle, isHttpUrl, monogramChar } from "../lib/utils.js";
  import type { BookmarkEntry, BookmarksOverflowActionPayload, Language, Tab, Theme } from "../lib/types.js";

  const BAR_GAP = 2;
  const OVERFLOW_BTN_WIDTH = 26;
  const OVERFLOW_POPUP_WIDTH = 260;
  const DRAG_THRESHOLD_PX = 5;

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
  }: Props = $props();

  let barEl = $state<HTMLDivElement | null>(null);
  let measureEl = $state<HTMLDivElement | null>(null);
  let overflowBtnEl = $state<HTMLButtonElement | null>(null);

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
  let dropSlot = $state<number | null>(null);
  let dropIndicatorX = $state<number | null>(null);
  let suppressClickUntil = 0;
  let activeDragCleanup: (() => void) | null = null;

  function flipTranslate(_node: Element, { from, to }: { from: DOMRect; to: DOMRect }) {
    const dx = from.left - to.left;
    const dy = from.top - to.top;
    return {
      duration: Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5 ? 0 : motionDuration(160),
      easing: easeOutExpo,
      css: (_t: number, u: number) => `transform: translate3d(${u * dx}px, ${u * dy}px, 0);`,
    };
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

  let layoutSignature = $derived(
    items.map((item) => `${item.bm.url}\0${entryTitle(item.bm)}`).join("\n")
  );

  function recalcOverflow() {
    if (!visible || !barEl || !measureEl || renamingUrl !== null) return;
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
      recalcOverflow();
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
      if (!cancelled) recalcOverflow();
    });
    return () => {
      cancelled = true;
    };
  });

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

  function showOverflowPopup() {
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
    if (overflowOpen) {
      hideOverflowPopup();
    } else {
      showOverflowPopup();
    }
  }

  $effect(() => {
    if (!visible || overflowItems.length === 0) {
      if (overflowOpen || nativeOverflowVisible || nativeOverflowPending) {
        hideOverflowPopup();
      }
    }
  });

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

    sub<number>("bookmarks-overflow-closed", ({ payload }) => {
      if (payload === overflowGen) {
        overflowOpen = false;
        nativeOverflowVisible = false;
        nativeOverflowPending = false;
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

  function cancelDrag() {
    activeDragCleanup?.();
    activeDragCleanup = null;
    draggingUrl = null;
    dropSlot = null;
    dropIndicatorX = null;
  }

  export function handleEscape(): boolean {
    if (draggingUrl !== null) {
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

  function startChipPointerDrag(url: string, fromIndex: number, event: PointerEvent) {
    if (event.button !== 0 || renamingUrl !== null || visibleItems.length < 2) return;
    cancelDrag();

    const startX = event.clientX;
    const startY = event.clientY;
    let active = false;
    let currentSlot: number | null = null;

    const computeDropTarget = (clientX: number) => {
      if (!barEl) return { slot: fromIndex, x: null as number | null };
      const barRect = barEl.getBoundingClientRect();
      const chipEls = Array.from(
        barEl.querySelectorAll<HTMLElement>(".bookmark-chip[data-bm-url]")
      );
      if (chipEls.length === 0) return { slot: fromIndex, x: null as number | null };

      let slot = chipEls.length;
      for (let i = 0; i < chipEls.length; i++) {
        const rect = chipEls[i].getBoundingClientRect();
        if (clientX < rect.left + rect.width / 2) {
          slot = i;
          break;
        }
      }
      if (slot === fromIndex || slot === fromIndex + 1) {
        return { slot, x: null as number | null };
      }

      let x: number;
      if (slot === 0) {
        x = chipEls[0].getBoundingClientRect().left - barRect.left - 1;
      } else if (slot >= chipEls.length) {
        x = chipEls[chipEls.length - 1].getBoundingClientRect().right - barRect.left + 1;
      } else {
        const prevRight = chipEls[slot - 1].getBoundingClientRect().right;
        const nextLeft = chipEls[slot].getBoundingClientRect().left;
        x = (prevRight + nextLeft) / 2 - barRect.left - 1;
      }
      return { slot, x: Math.max(2, Math.min(barRect.width - 4, x)) };
    };

    const onMove = (moveEvent: PointerEvent) => {
      if (!active) {
        if (Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) < DRAG_THRESHOLD_PX) {
          return;
        }
        active = true;
        draggingUrl = url;
        hideOverflowPopup();
      }
      moveEvent.preventDefault();
      const { slot, x } = computeDropTarget(moveEvent.clientX);
      currentSlot = slot;
      dropSlot = slot;
      dropIndicatorX = x;
    };

    const finish = (commit: boolean) => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      activeDragCleanup = null;

      if (active) {
        suppressClickUntil = Date.now() + 250;
        if (commit && currentSlot !== null && currentSlot !== fromIndex && currentSlot !== fromIndex + 1) {
          const toIndex = currentSlot > fromIndex ? currentSlot - 1 : currentSlot;
          const prevUrls = orderedBookmarks.map((b) => b.url);
          const nextUrls = [...prevUrls];
          const actualFrom = nextUrls.indexOf(url);
          if (actualFrom !== -1 && toIndex !== actualFrom) {
            const [moved] = nextUrls.splice(actualFrom, 1);
            nextUrls.splice(Math.min(toIndex, nextUrls.length), 0, moved);
            optimisticOrder = nextUrls;
            Promise.resolve(onReorderBookmark(url, toIndex)).catch(() => {
              optimisticOrder = null;
            });
          }
        }
      }
      draggingUrl = null;
      dropSlot = null;
      dropIndicatorX = null;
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
    class={["bookmarks-bar", draggingUrl !== null && "is-dragging"]}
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

      {#each visibleItems as item, idx (item.bm.id || item.bm.url)}
        <div
          class={[
            "bookmark-chip",
            renamingUrl === item.bm.url && "renaming",
            draggingUrl === item.bm.url && "is-dragging",
          ]}
          data-bm-url={item.bm.url}
          role="button"
          tabindex={renamingUrl === item.bm.url ? -1 : 0}
          title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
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
          transition:popover={{ y: -3, startScale: 0.94, duration: 140 }}
        >
          <span class="bookmark-chip-icon" aria-hidden="true">
            {#if item.iconSrc}
              <img
                class="bookmark-favicon"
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

      {#if overflowItems.length > 0}
        <button
          id="bookmarks-overflow-btn"
          class={["bookmarks-overflow-btn", overflowOpen && "active"]}
          type="button"
          title={t("moreBookmarks", lang)}
          aria-label={t("moreBookmarks", lang)}
          aria-haspopup="menu"
          aria-expanded={overflowOpen}
          bind:this={overflowBtnEl}
          onclick={toggleOverflowPopup}
        >»</button>
      {/if}
    {/if}
  </div>

  {#if overflowOpen && nativeOverflowSupported === false && overflowItems.length > 0}
    <div
      id="bookmarks-overflow-popup"
      class="bookmarks-overflow-popup"
      role="menu"
      style:left={`${fallbackPos.x}px`}
      style:top={`${fallbackPos.y}px`}
      transition:popover={{ y: -4, startScale: 0.96, duration: 140 }}
    >
      {#each overflowItems as item (item.bm.id || item.bm.url)}
        <button
          class="bookmarks-overflow-item"
          type="button"
          role="menuitem"
          title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
          onclick={(event) => {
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
