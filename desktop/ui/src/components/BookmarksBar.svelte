<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Icon from "./Icon.svelte";
  import { openContextMenu } from "../lib/contextMenu.svelte.js";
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
    onOpenUrl?: (url: string, inNewTab?: boolean) => void;
    onRemoveBookmark?: (url: string) => void;
  }

  let {
    visible = false,
    bookmarks = [],
    tabs = [],
    lang = "en",
    needsMenuOverlay = false,
    onOpenUrl = () => {},
    onRemoveBookmark = () => {},
  }: Props = $props();

  let failedFavicons = $state<Record<string, boolean>>({});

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
    bookmarks.map((bm) => ({
      bm,
      iconSrc: faviconUrl(bm.url),
      monogram: monogramChar(bm.url),
    }))
  );

  function markFaviconFailed(src: string) {
    if (!src || failedFavicons[src]) return;
    failedFavicons = { ...failedFavicons, [src]: true };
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
</script>

{#if visible}
  <div
    id="bookmarks-bar"
    class="bookmarks-bar"
    role="navigation"
    aria-label={t("bookmarksBar", lang)}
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
        <button
          class="bookmark-chip"
          type="button"
          title={item.bm.title ? `${item.bm.title}\n${item.bm.url}` : item.bm.url}
          onclick={(event) => onOpenUrl(item.bm.url, event.ctrlKey || event.metaKey)}
          onmousedown={(event) => {
            if (event.button === 1) event.preventDefault();
          }}
          onauxclick={(event) => {
            if (event.button === 1) {
              event.preventDefault();
              onOpenUrl(item.bm.url, true);
            }
          }}
          oncontextmenu={(event) => openBookmarkMenu(item.bm, event)}
          animate:flip={{ duration: motionDuration(160), easing: easeOutExpo }}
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
          <span class="bookmark-chip-title">{entryTitle(item.bm)}</span>
        </button>
      {/each}
    {/if}
  </div>
{/if}
