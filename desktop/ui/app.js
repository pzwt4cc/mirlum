const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
const progressBar = document.getElementById("progress-bar");
const tabList = document.getElementById("tab-list");
const newTabBtn = document.getElementById("new-tab-btn");

let currentUrl = "";
let activeTabId = null;

function setLoading(loading) {
  progressBar.classList.toggle("active", loading);
}

function applyNavState(payload) {
  currentUrl = payload.url || "";
  if (document.activeElement !== input) {
    input.value = currentUrl;
  }
  setLoading(Boolean(payload.loading));
  backBtn.disabled = !payload.can_go_back;
  forwardBtn.disabled = !payload.can_go_forward;
  reloadBtn.disabled = currentUrl.length === 0;
}

function tabLabel(tab) {
  const title = (tab.title || "").trim();
  if (title) {
    return title;
  }
  if (tab.url) {
    try {
      return new URL(tab.url).hostname || tab.url;
    } catch {
      return tab.url;
    }
  }
  return "New Tab";
}

function renderTabs(snapshot) {
  if (!snapshot || !Array.isArray(snapshot.tabs)) {
    return;
  }
  const activeId = snapshot.active_tab_id;
  activeTabId = activeId;
  tabList.replaceChildren();

  for (const tab of snapshot.tabs) {
    const isActive = tab.id === activeId;
    const item = document.createElement("div");
    item.className = isActive ? "tab active" : "tab";
    item.setAttribute("role", "tab");
    item.setAttribute("aria-selected", String(isActive));
    item.title = tab.title || tab.url || "New Tab";

    const titleSpan = document.createElement("span");
    titleSpan.className = "tab-title";
    titleSpan.textContent = tabLabel(tab);

    const closeBtn = document.createElement("button");
    closeBtn.className = "tab-close";
    closeBtn.type = "button";
    closeBtn.setAttribute("aria-label", "Close tab");
    closeBtn.textContent = "\u00d7";
    closeBtn.addEventListener("click", (event) => {
      event.stopPropagation();
      invoke("tab_close", { id: tab.id }).catch(() => {});
    });

    item.addEventListener("click", () => {
      if (!isActive) {
        invoke("tab_switch", { id: tab.id }).catch(() => {});
      }
    });

    item.append(titleSpan, closeBtn);
    tabList.append(item);
  }

  const activeTab = snapshot.tabs.find((tab) => tab.id === activeId);
  if (activeTab) {
    applyNavState(activeTab);
  }
}

listen("tabs-state", ({ payload }) => {
  renderTabs(payload);
});

listen("nav-state", ({ payload }) => {
  applyNavState(payload);
});

listen("focus-address", () => {
  input.focus();
  input.select();
});

document.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey && !event.altKey;
  const alt = event.altKey && !event.ctrlKey && !event.shiftKey;

  if (ctrl && event.key === "Tab") {
    event.preventDefault();
    invoke("tab_cycle", { forward: !event.shiftKey }).catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "t" || key === "е")) {
    event.preventDefault();
    invoke("tab_create", { url: null }).then(() => {
      input.focus();
      input.select();
    }).catch(() => {});
  } else if (ctrl && !event.shiftKey && (key === "w" || key === "ц")) {
    event.preventDefault();
    if (activeTabId !== null) {
      invoke("tab_close", { id: activeTabId }).catch(() => {});
    }
  } else if (ctrl && !event.shiftKey && (key === "l" || key === "д")) {
    event.preventDefault();
    input.focus();
    input.select();
  } else if (ctrl && !event.shiftKey && (key === "r" || key === "к")) {
    event.preventDefault();
    setLoading(true);
    invoke("reload").catch(() => setLoading(false));
  } else if (!event.ctrlKey && !event.altKey && !event.shiftKey && event.key === "F5") {
    event.preventDefault();
    setLoading(true);
    invoke("reload").catch(() => setLoading(false));
  } else if (alt && event.key === "ArrowLeft") {
    event.preventDefault();
    invoke("go_back").catch(() => {});
  } else if (alt && event.key === "ArrowRight") {
    event.preventDefault();
    invoke("go_forward").catch(() => {});
  }
});

newTabBtn.addEventListener("click", () => {
  invoke("tab_create", { url: null })
    .then(() => {
      input.focus();
    })
    .catch(() => {});
});

input.addEventListener("blur", () => {
  input.value = currentUrl;
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const value = input.value.trim();
  if (!value) {
    return;
  }
  input.blur();
  setLoading(true);
  try {
    await invoke("navigate", { url: value });
  } catch {
    setLoading(false);
  }
});

backBtn.addEventListener("click", () => {
  invoke("go_back").catch(() => {});
});

forwardBtn.addEventListener("click", () => {
  invoke("go_forward").catch(() => {});
});

reloadBtn.addEventListener("click", () => {
  setLoading(true);
  invoke("reload").catch(() => setLoading(false));
});

invoke("get_tabs_state")
  .then(renderTabs)
  .catch(() => {});
