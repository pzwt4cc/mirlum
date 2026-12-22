export const INTERNAL_HISTORY = "mirlum://history";
export const INTERNAL_BOOKMARKS = "mirlum://bookmarks";
export const INTERNAL_SETTINGS = "mirlum://settings";
export const INTERNAL_DOWNLOADS = "mirlum://downloads";

export const SUGGESTION_ROW_HEIGHT = 40;
export const SUGGESTION_MAX_HEIGHT = 300;
export const FIND_BAR_HEIGHT = 40;
export const MENU_OVERLAY_HEIGHT = 220;
export const MAX_NEWTAB_TILES = 8;

export const SEARCH_ENGINES = [
  { value: "duckduckgo", label: "DuckDuckGo" },
  { value: "brave", label: "Brave" },
  { value: "google", label: "Google" },
  { value: "startpage", label: "Startpage" },
];

export const UI_SCALE_OPTIONS = [
  { value: 0.9, label: "90%" },
  { value: 1, label: "100%" },
  { value: 1.1, label: "110%" },
  { value: 1.25, label: "125%" },
  { value: 1.5, label: "150%" },
];

export const PAGE_ZOOM_OPTIONS = [0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3].map(
  (value) => ({ value, label: `${Math.round(value * 100)}%` })
);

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

export function tabLabel(tab) {
  const title = (tab?.title || "").trim();
  if (title) return title;
  if (tab?.url) return hostFromUrl(tab.url);
  return "New Tab";
}
