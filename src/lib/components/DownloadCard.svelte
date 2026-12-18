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
    Package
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
    onCancel
  }: {
    task: DownloadTask;
    onPause?: (task: DownloadTask) => void;
    onResume?: (task: DownloadTask) => void;
    onCancel?: (task: DownloadTask) => void;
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
        <span>
          {#if task.status === 'merging'}
            {task.speed || t('dl.ffmpeg_processing')}
          {:else if task.status === 'paused'}
            {t('dl.paused')} ({task.progress.toFixed(1)}%)
          {:else if task.progress === 0}
            {t('dl.connecting')}
          {:else}
            {task.progress.toFixed(1)}%
          {/if}
        </span>
        <span>{task.sizeStr}</span>
        <span
          class="speed-txt"
          class:paused-txt={task.status === 'paused'}
          class:merging-txt={task.status === 'merging'}
          style="display: inline-flex; align-items: center; gap: 6px;"
        >
          <span>{task.status === 'merging' ? 'FFmpeg' : task.speed}</span>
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
        </span>
        <span>{task.status === 'merging' ? t('dl.wait') : `ETA ${task.eta}`}</span>
      </div>

    {/if}
  </div>
</div>

<style>
  .dl-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    color: #f4f4f5;
    user-select: none;
  }
  .dl-card.paused {
    background: #111113;
    border-color: #202023;
  }
  .thumb {
    width: 112px;
    height: 63px;
    border-radius: 6px;
    overflow: hidden;
    background: #1c1c1f;
    flex-shrink: 0;
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .details {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .top-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .title {
    flex: 1;
    min-width: 0;
    color: #f4f4f5;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }

  .err-text {
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .right-controls {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-shrink: 0;
  }
  .fmt-tag {
    font-size: 11px;
    background: #222226;
    border: 1px solid #2e2e33;
    color: #a1a1aa;
    padding: 2px 6px;
    border-radius: 4px;
    margin-right: 4px;
  }
  .ctrl-btn {
    width: 24px;
    height: 24px;
    border: 1px solid #27272a;
    background: #1c1c1f;
    color: #a1a1aa;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .ctrl-btn:hover {
    border-color: rgba(56, 189, 248, 0.4);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .ctrl-btn.resume:hover {
    border-color: rgba(52, 211, 153, 0.4);
    color: #34d399;
    background: rgba(16, 185, 129, 0.12);
  }
  .ctrl-btn.cancel:hover {
    border-color: rgba(248, 113, 113, 0.4);
    color: #f87171;
    background: rgba(239, 68, 68, 0.12);
  }
  .progress-track {
    width: 100%;
    height: 6px;
    background: #27272a;
    border-radius: 99px;
    overflow: hidden;
    margin: 2px 0;
  }
  .progress-fill {
    height: 100%;
    background: var(--primary-blue, #38bdf8);
    transition: width 0.18s linear;
  }
  .progress-fill.paused-fill {
    background: #52525b;
  }
  .stats-row {
    display: flex;
    justify-content: space-between;
    font-size: 11.5px;
    color: #a1a1aa;
    font-variant-numeric: tabular-nums;
  }
  .speed-txt {
    color: var(--primary-blue, #38bdf8);
    font-weight: 500;
  }
  .speed-txt.paused-txt {
    color: #71717a;
  }
  .done-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .done-badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: #34d399;
    font-weight: 500;
  }
  .open-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 4px;
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .open-btn:hover {
    background: rgba(56, 189, 248, 0.24);
  }
  .err-line {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: #f87171;
  }
  .progress-fill.indeterminate {
    width: 100% !important;
    background: linear-gradient(90deg, #0284c7 0%, #38bdf8 50%, #0284c7 100%);
    background-size: 200% 100%;
    animation: shimmer 1.4s linear infinite;
  }

  @keyframes shimmer {
    0% { background-position: 200% 0; }
    100% { background-position: -200% 0; }
  }
  .thumb-placeholder {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    background: linear-gradient(135deg, #18181b 0%, #222226 100%);
    color: #71717a;
    font-size: 8.5px;
    font-weight: 700;
    letter-spacing: 0.04em;
  }
  .thumb-placeholder.aria2-badge {
    color: #38bdf8;
  }
  .progress-fill.merging-fill {
    background: #fbbf24;
  }
  .speed-txt.merging-txt {
    color: #fbbf24;
    font-weight: 600;
  }
</style>

