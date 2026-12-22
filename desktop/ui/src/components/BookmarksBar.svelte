<script lang="ts">
  import { tick } from "svelte";
  import { fade } from "svelte/transition";
  import Icon from "./Icon.svelte";
  import { isContextMenuOpen, openContextMenu } from "../lib/contextMenu.svelte.js";
  import { t } from "../lib/i18n.js";
  import { easeOutExpo, motionDuration, pinForOutro, popover, unpinForIntro } from "../lib/motion.js";
  import { entryTitle, isHttpUrl, monogramChar } from "../lib/utils.js";
  import type { BookmarkEntry, Language, Tab } from "../lib/types.js";

  interface Props {
    visible?: boolean;
    bookmarks?: BookmarkEntry[];
    tabs?: Tab[];
    lang?: Language | string;
    needsMenuOverlay?: boolean;
    canBookmarkCurrent?: boolean;
    onOpenUrl?: (url: string, inNewTab?: boolean) => void;
    onAddCurrentBookmark?: () => void;
    onRenameBookmark?: (url: string, title: string) => Promise<unknown> | void;
    onRemoveBookmark?: (url: string) => void;
    onHideBookmarksBar?: () => void;
  }

  let {
    visible = false,
    bookmarks = [],
    tabs = [],
    lang = "en",
    needsMenuOverlay = false,
    canBookmarkCurrent = false,
    onOpenUrl = () => {},
    onAddCurrentBookmark = () => {},
    onRenameBookmark = () => {},
    onRemoveBookmark = () => {},
    onHideBookmarksBar = () => {},
  }: Props = $props();

  let failedFavicons = $state<Record<string, boolean>>({});
  let renamingUrl = $state<string | null>(null);
  let renameValue = $state("");
  let renameInputEl = $state<HTMLInputElement | null>(null);
  let pendingTitles = $state<Record<string, string>>({});

  function flipTranslate(_node: Element, { from, to }: { from: DOMRect; to: DOMRect }) {
    const dx = from.left - to.left;
    const dy = from.top - to.top;
    return {
      duration: Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5 ? 0 : motionDuration(160),
      easing: easeOutExpo,
      css: (_t: number, u: number) => `transform: translate3d(${u * dx}px, ${u * dy}px, 0);`,
    };
  }

  $effect(() => {
    if (!visible && renamingUrl !== null) {
      renamingUrl = null;
    } else if (renamingUrl !== null && !bookmarks.some((b) => b.url === renamingUrl)) {
      renamingUrl = null;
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
    bookmarks.map((bm) => {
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

  function markFaviconFailed(src: string) {
    if (!src || failedFavicons[src]) return;
    failedFavicons = { ...failedFavicons, [src]: true };
  }

  async function startRename(bm: BookmarkEntry) {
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
    if (renamingUrl !== null) {
      finishRename(renamingUrl, false);
      return true;
    }
    return false;
  }

  function openBookmarkMenu(bm: BookmarkEntry, event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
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
    if (target?.closest(".bookmark-chip, input")) return;
    event.preventDefault();
    event.stopPropagation();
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
    class="bookmarks-bar"
    role="navigation"
    aria-label={t("bookmarksBar", lang)}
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
      {#each items as item (item.bm.id || item.bm.url)}
        <div
          class={["bookmark-chip", renamingUrl === item.bm.url && "renaming"]}
          role="button"
          tabindex={renamingUrl === item.bm.url ? -1 : 0}
          title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
          onclick={(event) => {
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
    {/if}
  </div>
{/if}
