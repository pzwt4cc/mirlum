<script>
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { listen } from "../lib/api.js";
  import { t } from "../lib/i18n.js";

  let { mode = "full", lang = "en" } = $props();
  let maximized = $state(false);

  function currentWindow() {
    return window.__TAURI__?.window?.getCurrentWindow?.() ?? null;
  }

  function syncMaximized() {
    const win = currentWindow();
    if (!win?.isMaximized) return;
    win.isMaximized()
      .then((value) => {
        maximized = Boolean(value);
      })
      .catch(() => {});
  }

  onMount(() => {
    syncMaximized();

    let disposed = false;
    let unlisten = null;
    listen("window-maximized", ({ payload }) => {
      maximized = Boolean(payload);
    })
      .then((fn) => {
        if (disposed) fn();
        else unlisten = fn;
      })
      .catch(() => {});

    return () => {
      disposed = true;
      if (unlisten) unlisten();
    };
  });

  function onMinimize() {
    currentWindow()?.minimize?.().catch(() => {});
  }

  function onToggleMaximize() {
    const win = currentWindow();
    if (!win?.toggleMaximize) return;
    win.toggleMaximize()
      .then(syncMaximized)
      .catch(() => {});
  }

  function onClose() {
    currentWindow()?.close?.().catch(() => {});
  }
</script>

<div class="window-controls" aria-label={t("windowControls", lang)}>
  {#if mode === "full"}
    <button
      id="win-minimize-btn"
      class="window-ctrl-btn"
      type="button"
      aria-label={t("minimizeWindow", lang)}
      title={t("minimize", lang)}
      onclick={onMinimize}
    >
      <Icon name="winMinimize" />
    </button>
    <button
      id="win-maximize-btn"
      class="window-ctrl-btn"
      type="button"
      aria-label={maximized ? t("restoreWindow", lang) : t("maximizeWindow", lang)}
      title={maximized ? t("restore", lang) : t("maximize", lang)}
      onclick={onToggleMaximize}
    >
      <Icon name={maximized ? "winRestore" : "winMaximize"} />
    </button>
  {/if}
  <button
    id="win-close-btn"
    class="window-ctrl-btn window-ctrl-close"
    type="button"
    aria-label={t("closeWindow", lang)}
    title={t("close", lang)}
    onclick={onClose}
  >
    <Icon name="winClose" />
  </button>
</div>
