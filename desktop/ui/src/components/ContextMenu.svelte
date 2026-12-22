<script>
  import { onMount, tick } from "svelte";
  import Icon from "./Icon.svelte";
  import { closeContextMenu, contextMenuState } from "../lib/contextMenu.svelte.ts";

  let menuEl = $state(null);
  let left = $state(8);
  let top = $state(8);
  let hasIconCol = $derived(
    contextMenuState.items.some(
      (it) => it.type !== "separator" && it.type !== "label" && (it.icon || it.checked !== undefined)
    )
  );

  $effect(() => {
    if (!contextMenuState.open) return;
    const rawX = contextMenuState.x;
    const rawY = contextMenuState.y;
    const _len = contextMenuState.items.length;
    left = Math.max(8, Math.min(rawX, window.innerWidth - 208));
    top = Math.max(8, Math.min(rawY, window.innerHeight - 128));
    tick().then(() => {
      if (!menuEl || !contextMenuState.open) return;
      const w = menuEl.offsetWidth || 180;
      const h = menuEl.offsetHeight || 120;
      left = Math.max(8, Math.min(rawX, window.innerWidth - w - 8));
      top = Math.max(8, Math.min(rawY, window.innerHeight - h - 8));
    });
  });

  function onDocumentPointerDown(event) {
    if (!contextMenuState.open) return;
    if (menuEl && menuEl.contains(event.target)) return;
    closeContextMenu();
  }

  function onWindowClose() {
    if (contextMenuState.open) closeContextMenu();
  }

  onMount(() => {
    document.addEventListener("pointerdown", onDocumentPointerDown, true);
    window.addEventListener("blur", onWindowClose);
    window.addEventListener("resize", onWindowClose);
    return () => {
      document.removeEventListener("pointerdown", onDocumentPointerDown, true);
      window.removeEventListener("blur", onWindowClose);
      window.removeEventListener("resize", onWindowClose);
    };
  });
</script>

{#if contextMenuState.open}
  <div
    id="context-menu"
    class="popover-menu context-menu"
    role="menu"
    tabindex="-1"
    style:left={`${left}px`}
    style:top={`${top}px`}
    bind:this={menuEl}
    onmousedown={(event) => {
      if (contextMenuState.preserveFocus) event.preventDefault();
    }}
    oncontextmenu={(event) => event.preventDefault()}
  >
    {#each contextMenuState.items as item, idx (`${item.type || "item"}-${item.id || item.label || idx}`)}
      {#if item.type === "separator"}
        <div class="ctx-divider" role="separator"></div>
      {:else if item.type === "label"}
        <div class="ctx-label">{item.label}</div>
      {:else}
        <button
          id={item.id}
          class={["ctx-item", item.danger && "danger"]}
          type="button"
          role={item.checked !== undefined ? "menuitemradio" : "menuitem"}
          aria-checked={item.checked !== undefined ? item.checked : undefined}
          disabled={Boolean(item.disabled)}
          onclick={() => {
            const action = item.action;
            closeContextMenu();
            action?.();
          }}
        >
          {#if hasIconCol}
            <span class={item.checked !== undefined ? "ctx-icon-slot ctx-check" : "ctx-icon-slot"}>
              {#if item.checked === true}
                <Icon name="check" />
              {:else if item.checked === undefined && item.icon}
                <Icon name={item.icon} />
              {/if}
            </span>
          {/if}
          <span class="ctx-item-label">{item.label}</span>
        </button>
      {/if}
    {/each}
  </div>
{/if}
