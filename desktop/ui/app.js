const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
const progressBar = document.getElementById("progress-bar");
const viewport = document.getElementById("viewport");

const historyEntries = [];
let historyIndex = -1;

function resolveTargetUrl(raw) {
  const value = raw.trim();
  if (!value) {
    return null;
  }

  if (/^https?:\/\//i.test(value)) {
    return value;
  }

  const looksLikeDomain =
    !/\s/.test(value) &&
    value.includes(".") &&
    !value.startsWith(".") &&
    !value.endsWith(".");

  if (looksLikeDomain) {
    return `https://${value}`;
  }

  return `https://duckduckgo.com/?q=${encodeURIComponent(value)}`;
}

function updateControls() {
  backBtn.disabled = historyIndex <= 0;
  forwardBtn.disabled = historyIndex < 0 || historyIndex >= historyEntries.length - 1;
  reloadBtn.disabled = historyIndex < 0;
}

function loadUrl(url) {
  progressBar.classList.add("active");
  viewport.hidden = false;
  viewport.src = url;
  if (document.activeElement !== input) {
    input.value = url;
  }
  updateControls();
}

function navigate(url) {
  historyEntries.splice(historyIndex + 1);
  historyEntries.push(url);
  historyIndex = historyEntries.length - 1;
  input.value = url;
  loadUrl(url);
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const target = resolveTargetUrl(input.value);
  if (!target) {
    return;
  }
  input.blur();
  navigate(target);
});

backBtn.addEventListener("click", () => {
  if (historyIndex <= 0) {
    return;
  }
  historyIndex -= 1;
  const url = historyEntries[historyIndex];
  input.value = url;
  loadUrl(url);
});

forwardBtn.addEventListener("click", () => {
  if (historyIndex >= historyEntries.length - 1) {
    return;
  }
  historyIndex += 1;
  const url = historyEntries[historyIndex];
  input.value = url;
  loadUrl(url);
});

reloadBtn.addEventListener("click", () => {
  if (historyIndex < 0) {
    return;
  }
  loadUrl(historyEntries[historyIndex]);
});

viewport.addEventListener("load", () => {
  progressBar.classList.remove("active");
});

updateControls();
