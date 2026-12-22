<script lang="ts">
  import Icon from "./Icon.svelte";
  import { invoke } from "../lib/api.js";
  import { t } from "../lib/i18n.js";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import { easeOutExpo, motionDuration, popover } from "../lib/motion.js";
  import type { DownloadItem, Language } from "../lib/types.js";

  interface Props {
    open?: boolean;
    downloads?: DownloadItem[];
    lang?: Language | string;
    left?: number;
    top?: number;
    popupEl?: HTMLDivElement | null;
    onClose?: () => void;
    onShowAll?: () => void;
    onOutroEnd?: () => void;
  }

  let {
    open = false,
    downloads = [],
    lang = "en",
    left = 8,
    top = 82,
    popupEl = $bindable(null),
    onClose = () => {},
    onShowAll = () => {},
    onOutroEnd = () => {},
  }: Props = $props();

  let recentDownloads = $derived(downloads.slice(0, 8));

  function formatBytes(bytes: number): string {
    if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
    if (bytes < 1024) return `${Math.round(bytes)} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  function statusLine(dl: DownloadItem): string {
    if (dl.status === "downloading") {
      const pct = `${Math.round(Math.max(0, Math.min(1, dl.progress || 0)) * 100)}%`;
      if (dl.total > 0) return `${pct} · ${formatBytes(dl.received)} / ${formatBytes(dl.total)}`;
      if (dl.received > 0) return `${pct} · ${formatBytes(dl.received)}`;
      return pct;
    }
    const base =
      dl.status === "done"
        ? t("dlDone", lang)
        : dl.status === "canceled"
          ? t("dlCanceled", lang)
          : dl.status === "failed"
            ? t("dlFailed", lang)
            : dl.status;
    if (dl.status === "done" && dl.total > 0) return `${base} · ${formatBytes(dl.total)}`;
    return base;
  }
</script>

{#if open}
  <div
    id="downloads-popup"
    class="downloads-popup"
    role="dialog"
    tabindex="-1"
    aria-label={t("downloads", lang)}
    style:left={`${left}px`}
    style:top={`${top}px`}
    bind:this={popupEl}
    transition:popover={{ y: -8, startScale: 0.95, duration: 180 }}
    onintrostart={(e) => {
      e.currentTarget.style.pointerEvents = "";
    }}
    onoutrostart={(e) => {
      e.currentTarget.style.pointerEvents = "none";
    }}
    onoutroend={() => onOutroEnd()}
    onkeydown={(event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }
    }}
  >
    <div class="downloads-popup-head">
      <span class="downloads-popup-title">{t("downloads", lang)}</span>
      <button
        class="icon-btn downloads-popup-dir-btn"
        type="button"
        title={t("openFolder", lang)}
        aria-label={t("openFolder", lang)}
        onclick={() => invoke("downloads_open_dir").catch(() => {})}
      >
        <Icon name="folder" />
      </button>
    </div>

    <div class="downloads-popup-list" role="list">
      {#if recentDownloads.length === 0}
        <p class="downloads-popup-empty" in:fade={{ duration: motionDuration(140) }}>{t("noDownloads", lang)}</p>
      {:else}
        {#each recentDownloads as dl (dl.id)}
          <div
            class="downloads-popup-row"
            role="listitem"
            animate:flip={{ duration: motionDuration(180), easing: easeOutExpo }}
            transition:popover={{ y: -4, startScale: 0.97, duration: 150 }}
          >
            <div class="downloads-popup-meta">
              <span class="downloads-popup-name" title={dl.filename}>{dl.filename}</span>
              <span class="downloads-popup-status">{statusLine(dl)}</span>
              {#if dl.status === "downloading"}
                <div class="download-progress downloads-popup-progress">
                  <div
                    class="download-progress-fill"
                    style:transform={`scaleX(${Math.max(0.04, Math.min(1, dl.progress || 0))})`}
                  ></div>
                </div>
              {/if}
            </div>
            <div class="downloads-popup-actions">
              {#if dl.status === "downloading"}
                <button
                  class="icon-btn downloads-popup-action"
                  type="button"
                  title={t("cancel", lang)}
                  aria-label={t("cancel", lang)}
                  onclick={() => invoke("download_cancel", { id: dl.id }).catch(() => {})}
                >
                  <Icon name="close" />
                </button>
              {:else}
                {#if dl.status === "done"}
                  <button
                    class="icon-btn downloads-popup-action"
                    type="button"
                    title={t("openFile", lang)}
                    aria-label={t("openFile", lang)}
                    onclick={() => invoke("download_open", { id: dl.id }).catch(() => {})}
                  >
                    <Icon name="external" />
                  </button>
                {/if}
                {#if dl.path}
                  <button
                    class="icon-btn downloads-popup-action"
                    type="button"
                    title={t("showInFolder", lang)}
                    aria-label={t("showInFolder", lang)}
                    onclick={() => invoke("download_reveal", { id: dl.id }).catch(() => {})}
                  >
                    <Icon name="folder" />
                  </button>
                {/if}
              {/if}
            </div>
          </div>
        {/each}
      {/if}
    </div>

    <div class="downloads-popup-foot">
      <button
        id="downloads-popup-open-all"
        class="text-btn downloads-popup-all-btn"
        type="button"
        onclick={() => onShowAll()}
      >{t("showAllDownloads", lang)}</button>
    </div>
  </div>
{/if}
