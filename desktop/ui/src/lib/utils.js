export const INTERNAL_HISTORY = "mirlum://history";
export const INTERNAL_BOOKMARKS = "mirlum://bookmarks";
export const INTERNAL_SETTINGS = "mirlum://settings";
export const INTERNAL_DOWNLOADS = "mirlum://downloads";

export const SUGGESTION_ROW_HEIGHT = 40;
export const SUGGESTION_MAX_HEIGHT = 300;
export const FIND_BAR_HEIGHT = 44;
export const MENU_OVERLAY_HEIGHT = 220;
export const ZOOM_POPUP_OVERLAY_HEIGHT = 56;
export const CUSTOMIZE_OVERLAY_HEIGHT = 132;
export const HISTORY_POPUP_OVERLAY_HEIGHT = 348;
export const MAX_TOOLBAR_SPACERS = 8;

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

export const TOOLBAR_SINGLETON_KEYS = [...DEFAULT_TOOLBAR_LAYOUT];

const TOOLBAR_NAV_KEYS = new Set(["back", "forward", "reload"]);
const TOOLBAR_VALID_KEYS = new Set([...TOOLBAR_SINGLETON_KEYS, "new-tab", "spacer"]);

export const TOOLBAR_DRAG_MIME = "application/x-mirlum-toolbar";
export const tbDrag = { kind: null, index: null, key: null };

export function clearTbDrag() {
  tbDrag.kind = null;
  tbDrag.index = null;
  tbDrag.key = null;
}

export function normalizeNewTabPosition(raw) {
  if (raw === "right" || raw === "toolbar") return raw;
  return "tabs-end";
}

export function sanitizeToolbarLayout(raw) {
  if (!Array.isArray(raw)) return [...DEFAULT_TOOLBAR_LAYOUT];
  const out = [];
  let spacers = 0;
  let hasUrlbar = false;
  for (const item of raw) {
    if (typeof item !== "string") continue;
    const key = item.trim().toLowerCase();
    if (!TOOLBAR_VALID_KEYS.has(key)) continue;
    if (key === "spacer") {
      if (spacers >= MAX_TOOLBAR_SPACERS) continue;
      spacers += 1;
      out.push(key);
      continue;
    }
    if (out.includes(key)) continue;
    if (key === "urlbar") hasUrlbar = true;
    out.push(key);
  }
  if (out.length === 0) return [...DEFAULT_TOOLBAR_LAYOUT];
  if (!hasUrlbar) {
    let insertAt = 0;
    for (let i = 0; i < out.length; i++) {
      if (TOOLBAR_NAV_KEYS.has(out[i])) insertAt = i + 1;
      else break;
    }
    out.splice(insertAt, 0, "urlbar");
  }
  return out;
}
export const MAX_NEWTAB_TILES = 8;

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
