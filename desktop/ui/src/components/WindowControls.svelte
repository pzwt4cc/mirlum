<script>
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { invoke, listen } from "../lib/api.js";

  let mode = $state("full");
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
    invoke("get_window_controls_mode")
      .then((value) => {
        if (value === "close-only" || value === "full") mode = value;
      })
      .catch(() => {});

    syncMaximized();

    let unlisten = null;
    listen("window-maximized", ({ payload }) => {
      maximized = Boolean(payload);
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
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

<div class="window-controls" aria-label="Window controls">
  {#if mode === "full"}
    <button
      id="win-minimize-btn"
      class="window-ctrl-btn"
      type="button"
      aria-label="Minimize window"
      title="Minimize"
      onclick={onMinimize}
    >
      <Icon name="winMinimize" />
    </button>
    <button
      id="win-maximize-btn"
      class="window-ctrl-btn"
      type="button"
      aria-label={maximized ? "Restore window" : "Maximize window"}
      title={maximized ? "Restore" : "Maximize"}
      onclick={onToggleMaximize}
    >
      <Icon name={maximized ? "winRestore" : "winMaximize"} />
    </button>
  {/if}
  <button
    id="win-close-btn"
    class="window-ctrl-btn window-ctrl-close"
    type="button"
    aria-label="Close window"
    title="Close"
    onclick={onClose}
  >
    <Icon name="winClose" />
  </button>
</div>
