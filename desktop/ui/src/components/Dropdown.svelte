<script>
  import Icon from "./Icon.svelte";
  import { popover } from "../lib/motion.js";

  let {
    id = "",
    triggerId = "",
    valueId = "",
    menuId = "",
    labelId = "",
    options = [],
    value = "",
    onChange = () => {},
  } = $props();

  let rootEl = $state(null);
  let triggerEl = $state(null);
  let open = $state(false);
  let highlighted = $state(-1);

  let currentLabel = $derived(
    options.find((opt) => opt.value === value)?.label || options[0]?.label || ""
  );

  export function isOpen() {
    return open;
  }

  export function close() {
    if (!open) return;
    open = false;
    highlighted = -1;
  }

  export function contains(target) {
    return Boolean(rootEl && rootEl.contains(target));
  }

  function openMenu() {
    if (open) return;
    open = true;
    const idx = options.findIndex((opt) => opt.value === value);
    highlighted = idx >= 0 ? idx : 0;
  }

  function choose(next) {
    const changed = next !== value;
    close();
    triggerEl?.focus();
    if (changed) onChange(next);
  }

  function onTriggerKeydown(event) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (!open) openMenu();
      else if (options.length) highlighted = (highlighted + 1) % options.length;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (!open) openMenu();
      else if (options.length) highlighted = highlighted <= 0 ? options.length - 1 : highlighted - 1;
    } else if (event.key === "Enter" || event.key === " ") {
      if (open && highlighted >= 0 && options[highlighted]) {
        event.preventDefault();
        choose(options[highlighted].value);
      } else if (!open) {
        event.preventDefault();
        openMenu();
      }
    } else if (event.key === "Escape" && open) {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  }
</script>

<div id={id} class={["custom-select", open && "open"]} data-value={value} bind:this={rootEl}>
  <button
    id={triggerId}
    class="custom-select-trigger"
    type="button"
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-labelledby={labelId ? `${labelId} ${valueId}` : undefined}
    bind:this={triggerEl}
    onclick={(event) => {
      event.stopPropagation();
      if (open) close();
      else openMenu();
    }}
    onkeydown={onTriggerKeydown}
  >
    <span id={valueId} class="custom-select-value">{currentLabel}</span>
    <span class="custom-select-chevron" aria-hidden="true">
      <Icon name="chevronDown" />
    </span>
  </button>
  {#if open}
    <div
      id={menuId}
      class="custom-select-menu"
      role="listbox"
      aria-labelledby={labelId || undefined}
      transition:popover={{ y: -6, startScale: 0.95, duration: 170 }}
      onintrostart={(e) => {
        e.currentTarget.style.pointerEvents = "";
      }}
      onoutrostart={(e) => {
        e.currentTarget.style.pointerEvents = "none";
      }}
    >
      {#each options as opt, idx}
        <button
          type="button"
          class={["custom-select-option", opt.value === value && "selected", idx === highlighted && "highlighted"]}
          role="option"
          aria-selected={opt.value === value}
          onmouseenter={() => (highlighted = idx)}
          onclick={(event) => {
            event.stopPropagation();
            choose(opt.value);
          }}
        >
          <span>{opt.label}</span>
          <span class="custom-select-check" aria-hidden="true">
            <Icon name="check" />
          </span>
        </button>
      {/each}
    </div>
  {/if}
</div>
