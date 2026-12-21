const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const form = document.getElementById("address-form");
const input = document.getElementById("address-input");
const backBtn = document.getElementById("back-btn");
const forwardBtn = document.getElementById("forward-btn");
const reloadBtn = document.getElementById("reload-btn");
const progressBar = document.getElementById("progress-bar");

let currentUrl = "";

function setLoading(loading) {
  progressBar.classList.toggle("active", loading);
}

listen("nav-state", ({ payload }) => {
  currentUrl = payload.url || "";
  if (document.activeElement !== input) {
    input.value = currentUrl;
  }
  setLoading(Boolean(payload.loading));
  backBtn.disabled = !payload.can_go_back;
  forwardBtn.disabled = !payload.can_go_forward;
  reloadBtn.disabled = currentUrl.length === 0;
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
