<script>
  import { ICONS } from "../lib/icons.js";

  let { name } = $props();
  let shapes = $derived(ICONS[name] || []);
</script>

<svg viewBox="0 0 24 24" shape-rendering="geometricPrecision" aria-hidden="true">
  {#each shapes as s}
    {#if s.tag === "circle"}
      <circle cx={s.cx} cy={s.cy} r={s.r} />
    {:else if s.tag === "rect"}
      <rect x={s.x} y={s.y} width={s.width} height={s.height} rx={s.rx} />
    {:else if s.tag === "ellipse"}
      <ellipse cx={s.cx} cy={s.cy} rx={s.rx} ry={s.ry} />
    {:else}
      <path d={s.d} />
    {/if}
  {/each}
</svg>
