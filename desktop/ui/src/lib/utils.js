export const INTERNAL_HISTORY = "mirlum://history";
export const INTERNAL_BOOKMARKS = "mirlum://bookmarks";
export const INTERNAL_SETTINGS = "mirlum://settings";
export const INTERNAL_DOWNLOADS = "mirlum://downloads";

export const POPUP_GAP = 8;
export const ANCHOR_GAP = 6;
export const POPUP_SHADOW_PAD = 32;
export const SUGGESTION_ROW_HEIGHT = 38;
export const SUGGESTION_ROW_GAP = 2;
export const SUGGESTION_CARD_PAD = 14;
export const SUGGESTION_CARD_MAX_HEIGHT = 268;
export const FIND_BAR_HEIGHT = 44;
export const MENU_OVERLAY_HEIGHT = 220;
export const ZOOM_POPUP_OVERLAY_HEIGHT = 90;
export const CUSTOMIZE_OVERLAY_HEIGHT = 132;
export const HISTORY_POPUP_OVERLAY_HEIGHT = 372;
export const DOWNLOADS_POPUP_OVERLAY_HEIGHT = 392;
const MAX_LAYOUT_SPACERS = 8;

export const DEFAULT_TAB_BAR_LAYOUT = ["tabs", "new-tab"];
export const DEFAULT_TAB_BAR_RIGHT_LAYOUT = [];

export const DEFAULT_TOOLBAR_LAYOUT = [
  "back",
  "forward",
  "reload",
  "urlbar",
  "new-folder",
  "tab-position",
  "adblock",
  "bookmark",
  "downloads",
  "history",
  "settings",
];

const CHROME_SINGLETON_KEYS = [
  "new-tab",
  "back",
  "forward",
  "reload",
  "urlbar",
  "new-folder",
  "tab-position",
  "adblock",
  "bookmark",
  "downloads",
  "history",
  "settings",
];

const NAV_KEYS = new Set(["back", "forward", "reload"]);
const VALID_CHROME_KEYS = new Set(["tabs", ...CHROME_SINGLETON_KEYS, "spacer"]);

export const TOOLBAR_DRAG_MIME = "application/x-mirlum-chrome";
export const tbDrag = { kind: null, zone: null, index: null, key: null };

export function clearTbDrag() {
  tbDrag.kind = null;
  tbDrag.zone = null;
  tbDrag.index = null;
  tbDrag.key = null;
}

function filterZone(raw, allowTabs, allowUrlbar, seen, state) {
  if (!Array.isArray(raw)) return [];
  const out = [];
  for (const item of raw) {
    if (typeof item !== "string") continue;
    const key = item.trim().toLowerCase();
    if (!VALID_CHROME_KEYS.has(key)) continue;
    if (key === "tabs" && !allowTabs) continue;
    if (key === "urlbar" && !allowUrlbar) continue;
    if (key === "spacer") {
      if (state.spacers >= MAX_LAYOUT_SPACERS) continue;
      state.spacers += 1;
      out.push(key);
      continue;
    }
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(key);
  }
  return out;
}

function insertUrlbar(toolbar) {
  let insertAt = 0;
  for (let i = 0; i < toolbar.length; i++) {
    if (NAV_KEYS.has(toolbar[i])) insertAt = i + 1;
    else break;
  }
  toolbar.splice(insertAt, 0, "urlbar");
}

export function sanitizeChromeLayouts(rawTabBar, rawTabBarRight, rawToolbar, priority = "tab-bar") {
  const safeBar = Array.isArray(rawTabBar) ? rawTabBar : DEFAULT_TAB_BAR_LAYOUT;
  const safeRight = Array.isArray(rawTabBarRight) ? rawTabBarRight : DEFAULT_TAB_BAR_RIGHT_LAYOUT;
  const safeTb = Array.isArray(rawToolbar) ? rawToolbar : DEFAULT_TOOLBAR_LAYOUT;
  const seen = new Set();
  const state = { spacers: 0 };
  let tabBar;
  let tabBarRight;
  let toolbar;

  if (priority === "tab-bar-right") {
    tabBarRight = filterZone(safeRight, false, false, seen, state);
    tabBar = filterZone(safeBar, true, true, seen, state);
    toolbar = filterZone(safeTb, false, true, seen, state);
  } else if (priority === "toolbar") {
    toolbar = filterZone(safeTb, false, true, seen, state);
    tabBar = filterZone(safeBar, true, true, seen, state);
    tabBarRight = filterZone(safeRight, false, false, seen, state);
  } else {
    tabBar = filterZone(safeBar, true, true, seen, state);
    tabBarRight = filterZone(safeRight, false, false, seen, state);
    toolbar = filterZone(safeTb, false, true, seen, state);
  }

  if (tabBar.length === 0) {
    for (const key of DEFAULT_TAB_BAR_LAYOUT) {
      if (!seen.has(key)) {
        seen.add(key);
        tabBar.push(key);
      }
    }
  }

  if (!tabBar.includes("tabs")) {
    tabBar.unshift("tabs");
    seen.add("tabs");
  }

  const urlbarInBar = tabBar.includes("urlbar");
  const urlbarInTb = toolbar.includes("urlbar");

  if (toolbar.length === 0 && !urlbarInBar) {
    for (const key of DEFAULT_TOOLBAR_LAYOUT) {
      if (!seen.has(key)) {
        seen.add(key);
        toolbar.push(key);
      }
    }
  } else if (!urlbarInBar && !urlbarInTb) {
    insertUrlbar(toolbar);
  }

  return { tab_bar_layout: tabBar, tab_bar_right_layout: tabBarRight, toolbar_layout: toolbar };
}

export function buildLayoutEntries(layout) {
  let spacerCount = 0;
  return layout.map((key, index) => ({
    key,
    index,
    uid: key === "spacer" ? `spacer-${spacerCount++}` : key,
  }));
}

function countLayoutSpacers(tabBar, tabBarRight, toolbar) {
  let total = 0;
  for (const k of tabBar) if (k === "spacer") total += 1;
  for (const k of tabBarRight) if (k === "spacer") total += 1;
  for (const k of toolbar) if (k === "spacer") total += 1;
  return total;
}

export function hiddenChromeKeys(tabBar, tabBarRight, toolbar) {
  const present = new Set([...tabBar, ...tabBarRight, ...toolbar]);
  const items = CHROME_SINGLETON_KEYS.filter((k) => k !== "urlbar" && !present.has(k));
  if (countLayoutSpacers(tabBar, tabBarRight, toolbar) < MAX_LAYOUT_SPACERS) items.push("spacer");
  return items;
}

function zoneArray(zone, bar, right, tb) {
  if (zone === "tab-bar") return bar;
  if (zone === "tab-bar-right") return right;
  if (zone === "toolbar") return tb;
  return null;
}

export function moveChromeItem(tabBar, tabBarRight, toolbar, drag, toZone, toIndex) {
  const nextBar = [...tabBar];
  const nextRight = [...tabBarRight];
  const nextTb = [...toolbar];
  const unchanged = () => ({ tab_bar_layout: [...tabBar], tab_bar_right_layout: [...tabBarRight], toolbar_layout: [...toolbar] });
  if (!drag?.key || drag.key === "tabs") return unchanged();
  if (toZone === "tab-bar-right" && drag.key === "urlbar") return unchanged();
  const toArr = zoneArray(toZone, nextBar, nextRight, nextTb);
  if (!toArr) return unchanged();

  if (drag.kind === "palette") {
    if (drag.key === "spacer" && countLayoutSpacers(nextBar, nextRight, nextTb) >= MAX_LAYOUT_SPACERS) {
      return unchanged();
    }
    if (
      drag.key !== "spacer" &&
      (nextBar.includes(drag.key) || nextRight.includes(drag.key) || nextTb.includes(drag.key))
    ) {
      return unchanged();
    }
    const insertAt = Math.max(0, Math.min(toArr.length, toIndex));
    toArr.splice(insertAt, 0, drag.key);
    return sanitizeChromeLayouts(nextBar, nextRight, nextTb, toZone);
  }

  if (drag.kind !== "item") return unchanged();
  const fromArr = zoneArray(drag.zone, nextBar, nextRight, nextTb);
  if (!fromArr) return unchanged();
  const fromIdx = drag.index;
  if (fromIdx === null || fromIdx < 0 || fromIdx >= fromArr.length) return unchanged();
  const [moved] = fromArr.splice(fromIdx, 1);
  if (!moved || moved === "tabs") return unchanged();
  if (toZone === "tab-bar-right" && moved === "urlbar") return unchanged();

  let insertAt = toIndex;
  if (drag.zone === toZone && fromIdx < insertAt) insertAt -= 1;
  insertAt = Math.max(0, Math.min(toArr.length, insertAt));
  if (drag.zone === toZone && insertAt === fromIdx) return unchanged();
  toArr.splice(insertAt, 0, moved);
  return sanitizeChromeLayouts(nextBar, nextRight, nextTb, toZone);
}

function pushZoneDropSlots(candidates, zone, rects, maxRightX, emptyX) {
  if (rects.length === 0) {
    candidates.push({ zone, index: 0, x: emptyX });
    return;
  }
  candidates.push({ zone, index: 0, x: rects[0].left - 2 });
  for (let i = 0; i < rects.length - 1; i++) {
    candidates.push({ zone, index: i + 1, x: (rects[i].right + rects[i + 1].left) / 2 });
  }
  candidates.push({
    zone,
    index: rects.length,
    x: Math.min(maxRightX - 3, rects[rects.length - 1].right + 2),
  });
}

export function pickHeaderDropSlot(clientX, barRects, rightRects, maxRightX, allowRight = true) {
  const candidates = [];
  pushZoneDropSlots(candidates, "tab-bar", barRects, maxRightX, 8);
  if (allowRight) {
    pushZoneDropSlots(candidates, "tab-bar-right", rightRects, maxRightX, maxRightX - 3);
  }

  let best = candidates[0];
  let bestDist = Math.abs(clientX - best.x);
  for (let i = 1; i < candidates.length; i++) {
    const c = candidates[i];
    const dist = Math.abs(clientX - c.x);
    if (dist < bestDist || (dist === bestDist && c.zone === "tab-bar-right")) {
      best = c;
      bestDist = dist;
    }
  }
  return best;
}

export function removeChromeItem(tabBar, tabBarRight, toolbar, zone, index) {
  const nextBar = [...tabBar];
  const nextRight = [...tabBarRight];
  const nextTb = [...toolbar];
  const arr = zoneArray(zone, nextBar, nextRight, nextTb);
  if (!arr) return { tab_bar_layout: nextBar, tab_bar_right_layout: nextRight, toolbar_layout: nextTb };
  const key = arr[index];
  if (!key || key === "tabs" || key === "urlbar") {
    return { tab_bar_layout: nextBar, tab_bar_right_layout: nextRight, toolbar_layout: nextTb };
  }
  arr.splice(index, 1);
  return sanitizeChromeLayouts(nextBar, nextRight, nextTb);
}

const BTN_TO_KEY = {
  "back-btn": "back",
  "forward-btn": "forward",
  "reload-btn": "reload",
  "new-folder-btn": "new-folder",
  "tab-position-btn": "tab-position",
  "adblock-btn": "adblock",
  "bookmark-btn": "bookmark",
  "downloads-btn": "downloads",
  "library-btn": "history",
  "settings-btn": "settings",
  "new-tab-btn": "new-tab",
};

export function resolveChromeTarget(el, containerEl, layout) {
  const btn = el?.closest("button");
  if (btn && BTN_TO_KEY[btn.id]) {
    const key = BTN_TO_KEY[btn.id];
    const index = layout.indexOf(key);
    if (index >= 0) return { key, index };
  }
  const sp = el?.closest(".tb-spacer");
  if (sp && containerEl) {
    const all = Array.from(containerEl.querySelectorAll(".tb-spacer"));
    const nth = all.indexOf(sp);
    if (nth >= 0) {
      let seen = 0;
      for (let i = 0; i < layout.length; i++) {
        if (layout[i] === "spacer") {
          if (seen === nth) return { key: "spacer", index: i };
          seen += 1;
        }
      }
    }
  }
  return null;
}

export function chromeItemMeta(key, tr) {
  switch (key) {
    case "tabs":
      return { label: tr("tabs"), icon: "tab" };
    case "back":
      return { label: tr("back"), icon: "chevronLeft" };
    case "forward":
      return { label: tr("forward"), icon: "chevronRight" };
    case "reload":
      return { label: tr("reload"), icon: "reload" };
    case "urlbar":
      return { label: tr("tbUrlbar"), icon: "search" };
    case "new-folder":
      return { label: tr("newFolder"), icon: "folderPlus" };
    case "tab-position":
      return { label: tr("tbTabPosition"), icon: "sidebar" };
    case "adblock":
      return { label: tr("tbAdblock"), icon: "shield" };
    case "bookmark":
      return { label: tr("bookmark"), icon: "star" };
    case "downloads":
      return { label: tr("downloads"), icon: "download" };
    case "history":
      return { label: tr("history"), icon: "clock" };
    case "settings":
      return { label: tr("settings"), icon: "settings" };
    case "new-tab":
      return { label: tr("newTab"), icon: "plus" };
    case "spacer":
      return { label: tr("tbSpacer"), icon: "arrowRight" };
    default:
      return { label: key, icon: "compass" };
  }
}

export function buildChromeContextMenu({
  key,
  index,
  isEditing,
  settings,
  tr,
  onCustomizeStart,
  onCustomizeDone,
  onRemove,
  onReset,
  onUpdateSetting,
  onNewIncognito,
}) {
  const items = [];
  const removable = key && key !== "tabs" && key !== "urlbar";

  if (removable && key === "downloads") {
    items.push(
      {
        id: "chrome-ctx-dl-always",
        label: tr("downloadsAlways"),
        checked: settings.downloads_button_mode !== "auto",
        action: () => onUpdateSetting({ downloads_button_mode: "always" }),
      },
      {
        id: "chrome-ctx-dl-auto",
        label: tr("downloadsAuto"),
        checked: settings.downloads_button_mode === "auto",
        action: () => onUpdateSetting({ downloads_button_mode: "auto" }),
      }
    );
  } else if (removable && key === "history") {
    items.push(
      {
        id: "chrome-ctx-history-popup",
        label: tr("historyModePopup"),
        checked: settings.history_open_mode === "popup",
        action: () => onUpdateSetting({ history_open_mode: "popup" }),
      },
      {
        id: "chrome-ctx-history-tab",
        label: tr("historyModeTab"),
        checked: settings.history_open_mode !== "popup",
        action: () => onUpdateSetting({ history_open_mode: "tab" }),
      }
    );
  }

  if (removable) {
    items.push({
      id: "chrome-ctx-remove",
      label: tr("removeFromToolbar"),
      icon: "close",
      action: () => {
        if (index !== null && index >= 0) onRemove(index);
      },
    });
  }

  if (!isEditing) {
    if (items.length > 0) items.push({ type: "separator" });
    if (typeof onNewIncognito === "function") {
      items.push({
        id: "chrome-ctx-incognito",
        label: tr("newIncognitoWindow"),
        icon: "incognito",
        action: () => onNewIncognito(),
      });
    }
    items.push({
      id: "chrome-ctx-customize",
      label: tr("customizeToolbar"),
      icon: "pencil",
      action: () => onCustomizeStart(),
    });
    return items;
  }

  if (!removable) {
    items.push({
      id: "chrome-ctx-reset",
      label: tr("resetDefaults"),
      icon: "reload",
      action: () => onReset(),
    });
  } else {
    items.push({ type: "separator" });
  }
  items.push({
    id: "chrome-ctx-done",
    label: tr("done"),
    icon: "check",
    action: () => onCustomizeDone(),
  });
  return items;
}

const DEFAULT_NEWTAB_SHORTCUTS_LIMIT = 8;
const MIN_NEWTAB_SHORTCUTS_LIMIT = 4;
const MAX_NEWTAB_SHORTCUTS_LIMIT = 12;
export const NEWTAB_SHORTCUTS_PRESETS = [4, 6, 8, 12];

export function normalizeTheme(raw) {
  const value = typeof raw === "string" ? raw.trim().toLowerCase() : "";
  if (value === "light" || value === "crimson") return value;
  return "dark";
}

export function normalizeNewTabShortcutsMode(raw) {
  const value = typeof raw === "string" ? raw.trim().toLowerCase() : "";
  if (value === "custom" || value === "recent" || value === "mixed") return value;
  return "mixed";
}

export function clampNewTabShortcutsLimit(raw) {
  const num = Number(raw);
  if (!Number.isFinite(num)) return DEFAULT_NEWTAB_SHORTCUTS_LIMIT;
  return Math.max(MIN_NEWTAB_SHORTCUTS_LIMIT, Math.min(MAX_NEWTAB_SHORTCUTS_LIMIT, Math.trunc(num)));
}

export function normalizeTileUrl(url) {
  const trimmed = typeof url === "string" ? url.trim() : "";
  if (!trimmed) return "";
  let schemeHost = "";
  let rest = trimmed;
  const schemeIdx = trimmed.indexOf("://");
  if (schemeIdx >= 0) {
    const scheme = trimmed.slice(0, schemeIdx).toLowerCase();
    const after = trimmed.slice(schemeIdx + 3);
    const endMatch = after.search(/[/?#]/);
    const hostEnd = endMatch >= 0 ? endMatch : after.length;
    const host = after.slice(0, hostEnd).toLowerCase();
    schemeHost = `${scheme}://${host}`;
    rest = after.slice(hostEnd);
  }
  const suffixIdx = rest.search(/[?#]/);
  const path = suffixIdx >= 0 ? rest.slice(0, suffixIdx) : rest;
  const suffix = suffixIdx >= 0 ? rest.slice(suffixIdx) : "";
  return `${schemeHost}${path.replace(/\/+$/, "")}${suffix}`;
}

export function buildNewTabTiles(shortcuts, history, mode, limit) {
  const activeMode = normalizeNewTabShortcutsMode(mode);
  const cap = clampNewTabShortcutsLimit(limit);
  const seen = new Set();
  const out = [];

  if (activeMode === "custom" || activeMode === "mixed") {
    for (const s of Array.isArray(shortcuts) ? shortcuts : []) {
      if (out.length >= cap) break;
      const key = normalizeTileUrl(s?.url);
      if (key && !seen.has(key)) {
        seen.add(key);
        out.push({ entry: s, isCustom: true });
      }
    }
  }

  if ((activeMode === "recent" || activeMode === "mixed") && out.length < cap) {
    const sorted = [...(Array.isArray(history) ? history : [])].sort((a, b) => {
      const freqDiff = (b.visit_count || 1) - (a.visit_count || 1);
      if (freqDiff !== 0) return freqDiff;
      return (b.visited_at || 0) - (a.visited_at || 0);
    });
    for (const h of sorted) {
      if (out.length >= cap) break;
      const key = normalizeTileUrl(h?.url);
      if (key && !seen.has(key)) {
        seen.add(key);
        out.push({ entry: h, isCustom: false });
      }
    }
  }

  return out;
}

export const SEARCH_ENGINES = [
  { value: "duckduckgo", label: "DuckDuckGo" },
  { value: "brave", label: "Brave" },
  { value: "google", label: "Google" },
  { value: "startpage", label: "Startpage" },
];

export function isBlankUrl(url) {
  const trimmed = (url || "").trim().toLowerCase();
  return trimmed === "" || trimmed === "about:blank";
}

export function isHttpUrl(url) {
  return Boolean(url) && (url.startsWith("http://") || url.startsWith("https://"));
}

export function isZoomModified(zoom) {
  return Math.abs((zoom ?? 1) - 1) > 0.005;
}

export function isUnloadedFolderTab(tab) {
  return tab?.folder_id !== null && Boolean(tab?.unloaded);
}

export function isChromeDrag(event) {
  if (tbDrag.kind !== null) return tbDrag.key !== "tabs";
  const types = event.dataTransfer?.types;
  return Boolean(types && Array.from(types).includes(TOOLBAR_DRAG_MIME));
}

export function matchesHistoryQuery(entry, needle) {
  return (
    (entry.title || "").toLowerCase().includes(needle) ||
    (entry.url || "").toLowerCase().includes(needle)
  );
}

export function hostFromUrl(url) {
  try {
    return new URL(url).hostname.replace(/^www\./, "") || url;
  } catch {
    return url;
  }
}

export function monogramChar(url) {
  const host = hostFromUrl(url || "");
  const match = host.match(/[a-zA-Z0-9]/);
  return match ? match[0].toUpperCase() : "";
}

export function internalPageForUrl(url) {
  const normalized = (url || "").trim().replace(/\/+$/, "").toLowerCase();
  if (
    normalized === INTERNAL_HISTORY ||
    normalized === INTERNAL_BOOKMARKS ||
    normalized === INTERNAL_SETTINGS ||
    normalized === INTERNAL_DOWNLOADS
  ) {
    return normalized;
  }
  return "";
}

export function entryTitle(entry) {
  const title = (entry?.title || "").trim();
  if (title) return title;
  if (entry?.url) return hostFromUrl(entry.url);
  return "Untitled";
}

export function tabLabel(tab, labels = null) {
  const page = internalPageForUrl(tab?.url || "");
  if (page && labels) {
    if (page === INTERNAL_SETTINGS && labels.settings) return labels.settings;
    if (page === INTERNAL_DOWNLOADS && labels.downloads) return labels.downloads;
    if (page === INTERNAL_HISTORY && labels.history) return labels.history;
    if (page === INTERNAL_BOOKMARKS && labels.bookmarks) return labels.bookmarks;
  }
  const title = (tab?.title || "").trim();
  if (title) return title;
  if (tab?.url) return hostFromUrl(tab.url);
  return labels?.newTab || "New Tab";
}

export function resolveToolbarBottom() {
  const chromeEl = document.getElementById("chrome");
  const isLeft = chromeEl?.dataset.tabPosition === "left";
  const toolbarEl = document.querySelector(".toolbar");
  if (toolbarEl && (isLeft || !toolbarEl.classList.contains("collapsed"))) {
    return Math.round(toolbarEl.getBoundingClientRect().bottom);
  }
  const tabBarEl = document.querySelector(".tab-bar");
  if (tabBarEl) return Math.round(tabBarEl.getBoundingClientRect().bottom);
  return 0;
}

export function resolveHeaderBottom() {
  const chromeEl = document.getElementById("chrome");
  if (chromeEl?.dataset.bookmarksBar === "true") {
    const bookmarksEl = document.querySelector(".bookmarks-bar");
    if (bookmarksEl) return Math.round(bookmarksEl.getBoundingClientRect().bottom);
  }
  return resolveToolbarBottom();
}

export function normalizeBookmarksBarMode(raw) {
  return raw === "new_tab" || raw === "hidden" ? raw : "always";
}

export function formatBytes(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  if (bytes < 1024) return `${Math.round(bytes)} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function formatDownloadStatus(dl, tr) {
  if (dl.status === "downloading") {
    const pct = `${Math.round(Math.max(0, Math.min(1, dl.progress || 0)) * 100)}%`;
    if (dl.total > 0) return `${pct} · ${formatBytes(dl.received)} / ${formatBytes(dl.total)}`;
    if (dl.received > 0) return `${pct} · ${formatBytes(dl.received)}`;
    return pct;
  }
  const base =
    dl.status === "done"
      ? tr("dlDone")
      : dl.status === "canceled"
        ? tr("dlCanceled")
        : dl.status === "failed"
          ? tr("dlFailed")
          : dl.status;
  if (dl.status === "done" && dl.total > 0) return `${base} · ${formatBytes(dl.total)}`;
  return base;
}
