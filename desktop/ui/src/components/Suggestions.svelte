<script>
  import { onMount, untrack } from "svelte";
  import Icon from "./Icon.svelte";
  import { invoke, listen } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { createOverlayHold, popover } from "../lib/motion.js";
  import {
    ANCHOR_GAP,
    POPUP_GAP,
    POPUP_SHADOW_PAD,
    SUGGESTION_CARD_MAX_HEIGHT,
    SUGGESTION_CARD_PAD,
    SUGGESTION_ROW_GAP,
    SUGGESTION_ROW_HEIGHT,
    entryTitle,
    resolveHeaderBottom,
    resolveToolbarBottom,
    tabLabel,
  } from "../lib/utils.js";

  const SUGGEST_DEBOUNCE_MS = 70;
  const SUGGEST_EXIT_MS = 160;

  let {
    id = "suggestions",
    cardId = "suggestions-card",
    extraClass = "",
    tabs = [],
    history = [],
    enabled = true,
    requireQuery = false,
    compact = false,
    isOverlay = false,
    isLeft = false,
    theme = "dark",
    anchorEl = null,
    onStateChange = () => {},
    lang = "en",
    onPick = () => {},
  } = $props();

  let items = $state([]);
  let selected = $state(-1);
  let visible = $state(false);
  let overlayTop = $state(0);
  let overlayLeft = $state(0);
  let overlayWidth = $state(0);
  let requestId = 0;
  let debounceTimer = null;
  let heldHeight = 0;
  let nativeSupported = $state(null);
  let nativeVisible = false;
  let nativePending = false;
  let nativeGen = 0;

  function computeOverlayHeight(count, top) {
    if (!count) return 0;
    const cardHeight = Math.min(
      SUGGESTION_CARD_MAX_HEIGHT,
      count * SUGGESTION_ROW_HEIGHT + Math.max(0, count - 1) * SUGGESTION_ROW_GAP + SUGGESTION_CARD_PAD
    );
    const baseBottom = resolveHeaderBottom();
    return Math.max(0, Math.ceil(top + cardHeight + POPUP_SHADOW_PAD - baseBottom));
  }

  const overlayHold = createOverlayHold(() => {
    if (!visible || items.length === 0) {
      heldHeight = 0;
      onStateChange({ open: false, height: 0 });
    }
  });

  function resolvePopupGeometry() {
    const rect = anchorEl?.getBoundingClientRect() || null;
    const y = rect ? Math.round(rect.bottom + ANCHOR_GAP) : resolveToolbarBottom() + POPUP_GAP;
    if (compact) {
      const leftBound = isLeft ? 228 + 12 : 12;
      const rightBound = window.innerWidth - 12;
      const width = Math.min(640, Math.max(160, rightBound - leftBound));
      const x = Math.round(leftBound + (rightBound - leftBound - width) / 2);
      return { x, y, width };
    }
    return {
      x: rect ? Math.round(rect.left) : 0,
      y,
      width: rect ? Math.round(rect.width) : 320,
    };
  }

  function buildNativeItems() {
    return items.map((item) => ({
      title: entryTitle(item),
      url: item.url || "",
      kind: item.kind || "history",
      is_bookmark: Boolean(item.is_bookmark),
      badge: item.kind === "tab"
        ? t("suggestionSwitch", lang)
        : item.is_bookmark
          ? t("suggestionBookmark", lang)
          : null,
    }));
  }

  function showNativePopup() {
    if (!isOverlay || nativeSupported === false || !visible || items.length === 0) return;
    const { x, y, width } = resolvePopupGeometry();
    const gen = ++nativeGen;
    nativePending = true;
    invoke("show_suggestions_popup", {
      items: buildNativeItems(),
      selectedIndex: selected >= 0 ? selected : null,
      x,
      y,
      width,
      theme: theme === "light" ? "light" : "dark",
    })
      .then((ok) => {
        if (gen !== nativeGen) {
          if (ok && (!visible || items.length === 0)) {
            invoke("hide_suggestions_popup").catch(() => {});
          }
          return;
        }
        nativePending = false;
        if (ok) {
          nativeSupported = true;
          nativeVisible = true;
          heldHeight = 0;
          onStateChange({ open: true, height: 0 });
        } else {
          nativeSupported = false;
          nativeVisible = false;
          if (visible && items.length > 0) {
            overlayTop = y;
            if (!compact) {
              overlayLeft = x;
              overlayWidth = width;
            }
            const nextHeight = computeOverlayHeight(items.length, overlayTop);
            overlayHold.hold();
            heldHeight = nextHeight;
            onStateChange({ open: true, height: nextHeight });
          }
        }
      })
      .catch(() => {
        if (gen !== nativeGen) return;
        nativePending = false;
        nativeSupported = false;
        nativeVisible = false;
        if (visible && items.length > 0) {
          notify();
        }
      });
  }

  function hideNativePopup() {
    if (!isOverlay) return;
    const shouldHide = nativeVisible || nativePending;
    nativeGen += 1;
    nativePending = false;
    nativeVisible = false;
    if (shouldHide) {
      invoke("hide_suggestions_popup").catch(() => {});
    }
  }

  function notify() {
    const open = visible && items.length > 0;
    if (open) {
      if (isOverlay && nativeSupported !== false) {
        showNativePopup();
        overlayHold.hold();
        heldHeight = 0;
        onStateChange({ open: true, height: 0 });
        return;
      }
      let nextHeight = 0;
      if (isOverlay) {
        const rect = anchorEl?.getBoundingClientRect() || null;
        overlayTop = rect ? Math.round(rect.bottom + ANCHOR_GAP) : resolveToolbarBottom() + POPUP_GAP;
        if (!compact && rect) {
          overlayLeft = Math.round(rect.left);
          overlayWidth = Math.round(rect.width);
        }
        nextHeight = computeOverlayHeight(items.length, overlayTop);
      }
      overlayHold.hold();
      heldHeight = nextHeight;
      onStateChange({ open: true, height: nextHeight });
    } else if (isOverlay && nativeSupported !== false) {
      hideNativePopup();
      overlayHold.cancel();
      heldHeight = 0;
      onStateChange({ open: false, height: 0 });
    } else if (isOverlay && heldHeight > 0) {
      onStateChange({ open: false, height: heldHeight });
      overlayHold.release(SUGGEST_EXIT_MS);
    } else {
      heldHeight = 0;
      onStateChange({ open: false, height: 0 });
    }
  }

  function clearDebounce() {
    if (debounceTimer !== null) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
  }

  function matchTabSuggestions(needle) {
    const matches = [];
    for (const tab of tabs) {
      if (!tab.url && !tab.title) continue;
      const hay = `${tab.title || ""} ${tab.url || ""}`.toLowerCase();
      if (!needle || hay.includes(needle)) {
        matches.push({
          kind: "tab",
          tabId: tab.id,
          title: tabLabel(tab, { newTab: t("newTab", lang), settings: t("settings", lang), downloads: t("downloads", lang), history: t("history", lang), bookmarks: t("bookmarks", lang) }),
          url: tab.url || "",
          is_bookmark: false,
        });
      }
      if (matches.length >= 3) break;
    }
    return matches;
  }

  export function isOpen() {
    return visible && items.length > 0;
  }

  export function hide() {
    clearDebounce();
    requestId += 1;
    const changed = visible || items.length > 0 || selected !== -1;
    if (visible) visible = false;
    if (selected !== -1) selected = -1;
    if (items.length > 0) items = [];
    if (changed) notify();
  }

  export function refresh(rawQuery) {
    if (!enabled) {
      hide();
      return;
    }
    clearDebounce();
    const query = (rawQuery || "").trim();
    if (!query && requireQuery) {
      hide();
      return;
    }
    const tabMatches = matchTabSuggestions(query.toLowerCase());
    if (!query) {
      const seen = new Set(tabMatches.map((m) => m.url).filter(Boolean));
      const extras = [];
      for (const h of history) {
        if (tabMatches.length + extras.length >= 6) break;
        if (!seen.has(h.url)) {
          seen.add(h.url);
          extras.push({ kind: "history", title: h.title, url: h.url, is_bookmark: false });
        }
      }
      items = [...tabMatches, ...extras];
      selected = -1;
      visible = items.length > 0;
      notify();
      return;
    }

    const currentRequest = requestId + 1;
    requestId = currentRequest;
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      if (currentRequest !== requestId || !enabled) return;
      invoke("get_suggestions", { query })
        .then((remoteItems) => {
          if (currentRequest !== requestId || !enabled) return;
          const remote = Array.isArray(remoteItems) ? remoteItems : [];
          const seen = new Set(tabMatches.map((m) => m.url).filter(Boolean));
          const merged = [...tabMatches];
          for (const item of remote) {
            if (merged.length >= 6) break;
            if (!seen.has(item.url)) {
              seen.add(item.url);
              merged.push({ ...item, kind: "history" });
            }
          }
          items = merged;
          selected = -1;
          visible = items.length > 0;
          notify();
        })
        .catch(() => {
          if (currentRequest === requestId && enabled) {
            items = tabMatches;
            selected = -1;
            visible = items.length > 0;
            notify();
          }
        });
    }, SUGGEST_DEBOUNCE_MS);
  }

  export function handleKeydown(event) {
    if (!visible || items.length === 0) return false;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      selected = (selected + 1) % items.length;
      if (isOverlay && nativeSupported === true) showNativePopup();
      return true;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      selected = selected <= 0 ? items.length - 1 : selected - 1;
      if (isOverlay && nativeSupported === true) showNativePopup();
      return true;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      hide();
      return true;
    }
    if (event.key === "Enter" && selected >= 0 && items[selected]) {
      event.preventDefault();
      const chosen = items[selected];
      hide();
      onPick(chosen, event.ctrlKey || event.metaKey);
      return true;
    }
    return false;
  }

  function iconName(item) {
    if (item.kind === "tab") return "tab";
    if (item.is_bookmark) return "star";
    if (item.kind === "search") return "search";
    return "globe";
  }

  $effect(() => {
    if (!enabled && (visible || items.length > 0)) {
      untrack(() => hide());
    }
  });

  $effect(() => {
    const _theme = theme;
    if (isOverlay && nativeSupported === true && visible && items.length > 0) {
      untrack(() => showNativePopup());
    }
  });

  onMount(() => {
    let unlistenPick = null;
    if (isOverlay) {
      listen("suggestions-popup-pick", ({ payload }) => {
        if (!payload || !visible) return;
        const idx = payload.index;
        if (typeof idx !== "number" || idx < 0 || idx >= items.length) return;
        const chosen = items[idx];
        const newTab = Boolean(payload.new_tab);
        hide();
        onPick(chosen, newTab);
      })
        .then((fn) => {
          unlistenPick = fn;
        })
        .catch(() => {});
    }
    return () => {
      clearDebounce();
      overlayHold.cancel();
      hideNativePopup();
      if (unlistenPick) unlistenPick();
    };
  });
</script>

{#if visible && items.length > 0 && !(isOverlay && nativeSupported !== false)}
  <div
    {id}
    class={`suggestions ${extraClass}`.trim()}
    role="listbox"
    style:top={isOverlay ? `${overlayTop}px` : undefined}
    style:left={isOverlay && !compact ? `${overlayLeft}px` : undefined}
    style:width={isOverlay && !compact ? `${overlayWidth}px` : undefined}
    transition:popover={{ y: -8, startScale: 0.96, duration: SUGGEST_EXIT_MS }}
    onintrostart={(e) => {
      e.currentTarget.style.pointerEvents = "";
    }}
    onoutrostart={(e) => {
      e.currentTarget.style.pointerEvents = "none";
    }}
    onoutroend={() => {
      if (isOverlay && (!visible || items.length === 0)) overlayHold.now();
    }}
  >
    <div id={cardId} class="suggestions-card">
      {#each items as item, idx}
        <div
          class={["suggestion-row", idx === selected && "selected"]}
          role="option"
          aria-selected={idx === selected}
          tabindex="-1"
          title={item.url || item.title}
          onmousedown={(event) => {
            if (!visible) return;
            event.preventDefault();
            hide();
            onPick(item, event.ctrlKey || event.metaKey);
          }}
        >
          <span class="suggestion-icon">
            <Icon name={iconName(item)} />
          </span>
          <div class="suggestion-inline-text">
            <span class="suggestion-title">{entryTitle(item)}</span>
            {#if item.url}
              <span class="suggestion-url">{item.url}</span>
            {/if}
          </div>
          {#if item.kind === "tab"}
            <span class="suggestion-kind">{t("suggestionSwitch", lang)}</span>
          {:else if item.is_bookmark}
            <span class="suggestion-kind">{t("suggestionBookmark", lang)}</span>
          {/if}
        </div>
      {/each}
    </div>
  </div>
{/if}
