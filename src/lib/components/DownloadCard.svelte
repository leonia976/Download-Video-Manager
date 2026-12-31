<script lang="ts">
  import { openPath } from '@tauri-apps/plugin-opener';
  import {
    Play,
    Pause,
    Copy,
    Check,
    X,
    CheckCircle2,
    AlertCircle,
    PlaySquare,
    Package,
    RotateCcw
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface DownloadTask {
    taskId: string;
    title: string;
    url: string;
    thumbnail: string;
    formatId: string;
    formatLabel: string;
    status: 'queued' | 'downloading' | 'paused' | 'merging' | 'completed' | 'error';
    progress: number;
    speed: string;
    eta: string;
    sizeStr: string;
    filePath?: string;
    error?: string;
  }

  let {
    task,
    onPause,
    onResume,
    onCancel,
    onRequeue
  }: {
    task: DownloadTask;
    onPause?: (task: DownloadTask) => void;
    onResume?: (task: DownloadTask) => void;
    onCancel?: (task: DownloadTask) => void;
    onRequeue?: (task: DownloadTask) => void;
  } = $props();

  let copied = $state(false);
  let imgFailed = $state(false);
  let cardSpeedHistory = $state<number[]>([]);

  function parseSpeed(s: string): number {
    if (!s) return 0;
    const m = s.match(/([\d.]+)\s*(KiB|KB|MiB|MB|GiB|GB|B)\/s/i);
    if (!m) return 0;
    const val = parseFloat(m[1]);
    if (isNaN(val)) return 0;
    const unit = m[2].toLowerCase();
    if (unit.startsWith('g')) return val * 1024;
    if (unit.startsWith('m')) return val;
    if (unit.startsWith('k')) return val / 1024;
    return val / (1024 * 1024);
  }

  let cardSparkline = $derived.by(() => {
    if (cardSpeedHistory.length < 2) return '';
    const w = 90;
    const h = 14;
    const pad = 1.5;
    const maxVal = Math.max(...cardSpeedHistory, 0.5);
    return cardSpeedHistory
      .map((val, idx) => {
        const x = (idx / (cardSpeedHistory.length - 1)) * w;
        const y = h - pad - (val / maxVal) * (h - pad * 2);
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  });

  $effect(() => {
    if (task.status !== 'downloading') {
      if (task.status === 'completed' || task.status === 'error') {
        cardSpeedHistory = [];
      }
      return;
    }
    const timer = setInterval(() => {
      cardSpeedHistory = [...cardSpeedHistory.slice(-29), parseSpeed(task.speed)];
    }, 500);
    return () => clearInterval(timer);
  });

  let fileExt = $derived.by(() => {
    const m = task.title?.match(/\.([a-zA-Z0-9]{2,7})$/);
    return m ? m[1].toUpperCase() : 'FILE';
  });

  let shortFormatBadge = $derived.by(() => {
    const lbl = (task.formatLabel || '').trim();
    if (!lbl) return '';
    const resMatch = lbl.match(/(\d{3,4}p|\b[248]k\b|mp3|flac|m4a|opus|wav)/i);
    if (resMatch) return resMatch[1].toUpperCase();
    return lbl.split('•')[0].trim().slice(0, 14);
  });

  async function openDownloadedFile() {
    if (task.filePath) {
      await openPath(task.filePath);
    }
  }

  function handleDoubleClick() {
    if (task.status === 'downloading' && onPause) {
      onPause(task);
    } else if (task.status === 'paused' && onResume) {
      onResume(task);
    }
  }

  async function copyUrl() {
    if (!task?.url) return;
    await navigator.clipboard.writeText(task.url);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function formatSizeClean(raw: string): string {
    if (!raw || raw.includes('N/A')) return '';
    return raw
      .replace(/(\.\d)\d+/g, '$1')
      .replace(/GiB/g, ' GB')
      .replace(/MiB/g, ' MB')
      .replace(/KiB/g, ' KB')
      .replace(/\s*\/\s*/g, ' / ');
  }

  function formatSpeedClean(raw: string): string {
    if (!raw || raw.includes('FFmpeg')) return raw;
    return raw
      .replace(/(\.\d)\d+/g, '$1')
      .replace(/GiB\/s/g, ' GB/s')
      .replace(/MiB\/s/g, ' MB/s')
      .replace(/KiB\/s/g, ' KB/s')
      .replace(/(GB|MB|KB)$/, '$1/s');
  }

  function formatEtaClean(raw: string): string {
    if (!raw || raw === '--:--' || raw === 'Wait...') return '';
    if (raw.includes(':')) {
      const parts = raw.split(':').map(Number);
      if (parts.length === 3) {
        const [h, m] = parts;
        return h > 0 ? `${h} ${t('dl.hr_left')}` : `${m} ${t('dl.min_left')}`;
      }
      if (parts.length === 2) {
        const [m, s] = parts;
        return m > 0 ? `${m} ${t('dl.min_left')}` : `${s} ${t('dl.sec_left')}`;
      }
    }
    if (raw.includes('h')) return `${raw.split('h')[0]} ${t('dl.hr_left')}`;
    if (raw.includes('m')) return `${raw.split('m')[0]} ${t('dl.min_left')}`;
    if (raw.includes('s')) return `${raw.replace('s', '')} ${t('dl.sec_left')}`;
    return `${raw} ${t('dl.left')}`;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="dl-card" class:paused={task.status === 'paused'} ondblclick={handleDoubleClick}>
  <div class="thumb">
    {#if task.thumbnail === 'aria2c-file'}
      <div class="thumb-placeholder aria2-badge">
        <Package size={20} color="#00aeec" />
        <span>{fileExt}</span>
      </div>
    {:else if task.thumbnail && !imgFailed}
      <img
        src={task.thumbnail}
        alt={task.title}
        referrerpolicy="no-referrer"
        onerror={() => (imgFailed = true)}
      />
    {:else}
      <div class="thumb-placeholder">
        <PlaySquare size={20} color="#94a3b8" />
        <span>NO PREVIEW</span>
      </div>
    {/if}
  </div>

  <div class="details">
    <div class="top-row">
      <span class="title" title={task.title} ondblclick={(e) => e.stopPropagation()}>
        {task.title}
      </span>
      <div class="right-controls">
        <span class="fmt-tag">{task.formatLabel}</span>
        {#if onRequeue}
          <button
            type="button"
            class="ctrl-btn"
            onclick={(e) => {
              e.stopPropagation();
              onRequeue(task);
            }}
            ondblclick={(e) => e.stopPropagation()}
            title={t('dl.requeue_tip')}
          >
            <RotateCcw size={13} />
          </button>
        {/if}

        <button
          type="button"
          class="ctrl-btn"
          onclick={(e) => {
            e.stopPropagation();
            copyUrl();
          }}
          ondblclick={(e) => e.stopPropagation()}
          title="Copy URL"
        >
          {#if copied}
            <Check size={13} color="#10b981" />
          {:else}
            <Copy size={13} />
          {/if}
        </button>

        {#if task.status === 'downloading'}
          <button class="ctrl-btn" onclick={() => onPause?.(task)} title={t('dl.pause_all')}>
            <Pause size={13} />
          </button>
          <button class="ctrl-btn cancel" onclick={() => onCancel?.(task)} title={t('dl.cancel_all')}>
            <X size={13} />
          </button>
        {:else if task.status === 'paused'}
          <button class="ctrl-btn resume" onclick={() => onResume?.(task)} title={t('dl.resume_all')}>
            <Play size={13} />
          </button>
          <button class="ctrl-btn cancel" onclick={() => onCancel?.(task)} title={t('dl.cancel_all')}>
            <X size={13} />
          </button>
        {:else if task.status === 'error'}
          <button class="ctrl-btn resume" onclick={() => onResume?.(task)} title={t('dl.resume_all')}>
            <Play size={13} />
          </button>
          <button class="ctrl-btn cancel" onclick={() => onCancel?.(task)} title={t('dl.cancel_all')}>
            <X size={13} />
          </button>
        {/if}
      </div>
    </div>

    {#if task.status === 'error'}
      <div class="err-line" ondblclick={(e) => e.stopPropagation()}>
        <AlertCircle size={13} />
        <span class="err-text">{task.error ?? 'Error during download'}</span>
      </div>
    {:else if task.status === 'completed'}
      <div class="done-row">
        <span class="done-badge">
          <CheckCircle2 size={13} />
          <span>{t('dl.completed')} {task.sizeStr ? `(${task.sizeStr})` : ''}</span>
        </span>

        {#if shortFormatBadge}
          <span class="stats-res-pill">{shortFormatBadge}</span>
        {/if}

        {#if task.filePath}
          <button class="open-btn" onclick={openDownloadedFile} title={t('dl.open')}>
            <Play size={13} />
            <span>{t('dl.open')}</span>
          </button>
        {/if}
      </div>
    {:else}
      <div class="progress-track">
        <div
          class="progress-fill"
          class:paused-fill={task.status === 'paused'}
          class:merging-fill={task.status === 'merging'}
          class:indeterminate={(task.status === 'downloading' && task.progress === 0) || task.status === 'merging'}
          style="width: {task.progress}%"
        ></div>
      </div>

      <div class="stats-row">
        <span
          class="speed-txt"
          class:paused-txt={task.status === 'paused'}
          class:merging-txt={task.status === 'merging'}
          style="display: inline-flex; align-items: center; gap: 6px; flex-wrap: wrap;"
        >
          {#if task.status === 'merging'}
            <span>{task.speed || t('dl.ffmpeg_processing')}</span>
            <span>·</span>
            <span>{t('dl.wait')}</span>
          {:else if task.status === 'paused'}
            <span>{t('dl.paused')} ({task.progress.toFixed(1)}%)</span>
            {#if task.sizeStr}
              <span>·</span>
              <span>{formatSizeClean(task.sizeStr)}</span>
            {/if}
          {:else if task.progress === 0}
            <span>{t('dl.connecting')}</span>
          {:else}
            <span>{t('dl.downloading_video')}</span>

            {#if task.sizeStr}
              <span>·</span>
              <span>{formatSizeClean(task.sizeStr)}</span>
            {/if}

            {#if task.speed}
              <span>·</span>
              <span>{formatSpeedClean(task.speed)}</span>
            {/if}

            {#if task.eta && task.eta !== '--:--'}
              <span>·</span>
              <span>{formatEtaClean(task.eta)}</span>
            {/if}
          {/if}
        </span>

        <span style="display: inline-flex; align-items: center; gap: 8px; margin-left: auto;">
          {#if task.status === 'downloading' && cardSparkline}
            <svg width="75" height="13" viewBox="0 0 90 14" style="overflow: visible;">
              <polyline
                fill="none"
                stroke="#00aeec"
                stroke-width="1.1"
                stroke-linecap="round"
                stroke-linejoin="round"
                points={cardSparkline}
              />
            </svg>
          {/if}

          {#if shortFormatBadge}
            <span class="stats-res-pill">{shortFormatBadge}</span>
          {/if}
        </span>
      </div>
    {/if}
  </div>
</div>

<style>
  @import '$lib/styles/DownloadCard.css';

  .stats-res-pill {
    display: inline-flex;
    align-items: center;
    padding: 1px 7px;
    border-radius: 4px;
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.03em;
    background: rgba(56, 189, 248, 0.14);
    color: var(--accent, #38bdf8);
    border: 1px solid rgba(56, 189, 248, 0.25);
  }
  :global([data-theme='light']) .stats-res-pill {
    background: #e0f2fe;
    color: #0369a1;
    border-color: #7dd3fc;
  }
</style>
