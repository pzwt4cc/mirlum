import { ICONS, createSvgIcon } from "./icons.js";

const SUGGEST_DEBOUNCE_MS = 70;

function buildSuggestionRow(item, isSelected, entryTitle, onPick) {
  const row = document.createElement("div");
  row.className = isSelected ? "suggestion-row selected" : "suggestion-row";
  row.setAttribute("role", "option");
  row.setAttribute("aria-selected", String(isSelected));
  row.title = item.url || item.title;

  const icon = document.createElement("span");
  icon.className = "suggestion-icon";
  if (item.kind === "tab") {
    icon.append(createSvgIcon(ICONS.tab));
  } else if (item.is_bookmark) {
    icon.append(createSvgIcon(ICONS.star));
  } else if (item.kind === "search") {
    icon.append(createSvgIcon(ICONS.search));
  } else {
    icon.append(createSvgIcon(ICONS.globe));
  }

  const text = document.createElement("div");
  text.className = "suggestion-inline-text";

  const title = document.createElement("span");
  title.className = "suggestion-title";
  title.textContent = entryTitle(item);
  text.append(title);

  if (item.url) {
    const urlSpan = document.createElement("span");
    urlSpan.className = "suggestion-url";
    urlSpan.textContent = item.url;
    text.append(urlSpan);
  }

  row.append(icon, text);

  if (item.kind === "tab") {
    const kind = document.createElement("span");
    kind.className = "suggestion-kind";
    kind.textContent = "Switch";
    row.append(kind);
  } else if (item.is_bookmark) {
    const kind = document.createElement("span");
    kind.className = "suggestion-kind";
    kind.textContent = "Bookmark";
    row.append(kind);
  }

  row.addEventListener("mousedown", (event) => {
    event.preventDefault();
    onPick(item, event.ctrlKey || event.metaKey);
  });
  return row;
}

export function createSuggestionsController({
  inputEl,
  wrapEl,
  boxEl,
  cardEl,
  invoke,
  getTabs,
  getHistory,
  tabLabel,
  entryTitle,
  isEnabled,
  isOverlay,
  requireQuery = false,
  onSyncOverlay,
  onOpen,
  onSwitchTab,
  onOpenUrl,
  onBlur,
}) {
  let items = [];
  let selected = -1;
  let requestId = 0;
  let debounceTimer = null;

  function clearDebounce() {
    if (debounceTimer !== null) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
  }

  function syncOverlay() {
    if (isOverlay && onSyncOverlay) onSyncOverlay();
  }

  function matchTabSuggestions(needle) {
    const matches = [];
    for (const tab of getTabs()) {
      if (!tab.url && !tab.title) continue;
      const hay = `${tab.title || ""} ${tab.url || ""}`.toLowerCase();
      if (!needle || hay.includes(needle)) {
        matches.push({
          kind: "tab",
          tabId: tab.id,
          title: tabLabel(tab),
          url: tab.url || "",
          is_bookmark: false,
        });
      }
      if (matches.length >= 3) break;
    }
    return matches;
  }

  function hide() {
    clearDebounce();
    requestId += 1;
    items = [];
    selected = -1;
    boxEl.hidden = true;
    cardEl.replaceChildren();
    inputEl.setAttribute("aria-expanded", "false");
    syncOverlay();
  }

  function openItem(item, inNewTab) {
    hide();
    inputEl.blur();
    if (onOpen) onOpen();
    if (item.kind === "tab") {
      onSwitchTab(item.tabId);
      return;
    }
    onOpenUrl(item.url, inNewTab);
  }

  function render() {
    cardEl.replaceChildren();
    if (!isEnabled() || items.length === 0) {
      boxEl.hidden = true;
      inputEl.setAttribute("aria-expanded", "false");
      syncOverlay();
      return;
    }
    items.forEach((item, index) => {
      cardEl.append(buildSuggestionRow(item, index === selected, entryTitle, openItem));
    });
    boxEl.hidden = false;
    inputEl.setAttribute("aria-expanded", "true");
    syncOverlay();
  }

  function setSelected(nextIndex) {
    selected = nextIndex;
    const rows = cardEl.children;
    for (let i = 0; i < rows.length; i += 1) {
      const active = i === selected;
      rows[i].classList.toggle("selected", active);
      rows[i].setAttribute("aria-selected", String(active));
    }
  }

  function refresh(rawQuery) {
    if (!isEnabled()) {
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
      for (const h of getHistory()) {
        if (tabMatches.length + extras.length >= 6) break;
        if (!seen.has(h.url)) {
          seen.add(h.url);
          extras.push({ kind: "history", title: h.title, url: h.url, is_bookmark: false });
        }
      }
      items = [...tabMatches, ...extras];
      selected = -1;
      render();
      return;
    }
    const currentRequest = requestId + 1;
    requestId = currentRequest;
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      if (currentRequest !== requestId || document.activeElement !== inputEl || !isEnabled()) return;
      invoke("get_suggestions", { query })
        .then((remoteItems) => {
          if (currentRequest !== requestId || document.activeElement !== inputEl || !isEnabled()) return;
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
          render();
        })
        .catch(() => {
          if (currentRequest === requestId && isEnabled()) {
            items = tabMatches;
            selected = -1;
            render();
          }
        });
    }, SUGGEST_DEBOUNCE_MS);
  }

  inputEl.addEventListener("focus", () => refresh(inputEl.value));
  inputEl.addEventListener("input", () => refresh(inputEl.value));
  inputEl.addEventListener("keydown", (event) => {
    if (items.length === 0 || boxEl.hidden) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((selected + 1) % items.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected(selected <= 0 ? items.length - 1 : selected - 1);
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      hide();
    } else if (event.key === "Enter" && selected >= 0) {
      const item = items[selected];
      if (item) {
        event.preventDefault();
        openItem(item, event.ctrlKey || event.metaKey);
      }
    }
  });
  inputEl.addEventListener("blur", () => {
    hide();
    if (onBlur) onBlur();
  });

  return {
    hide,
    refresh,
    count: () => items.length,
    isOpen: () => items.length > 0 || !boxEl.hidden,
    contains: (target) => wrapEl.contains(target),
  };
}
