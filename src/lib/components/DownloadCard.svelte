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
        <span class="speed-txt" class:paused-txt={task.status === 'paused'} class:merging-txt={task.status === 'merging'}>
          {task.status === 'merging' ? 'FFmpeg' : task.speed}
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
    background: #ffffff;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
    user-select: none;
  }
  .dl-card.paused {
    background: #fafafa;
    border-color: #e2e8f0;
  }
  .thumb {
    width: 112px;
    height: 63px;
    border-radius: 6px;
    overflow: hidden;
    background: #f1f5f9;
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
    background: #f3f4f6;
    color: #4b5563;
    padding: 2px 6px;
    border-radius: 4px;
    margin-right: 4px;
  }
  .ctrl-btn {
    width: 24px;
    height: 24px;
    border: 1px solid #e2e8f0;
    background: #f8fafc;
    color: #475569;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .ctrl-btn:hover {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
    background: #f0f9ff;
  }
  .ctrl-btn.resume:hover {
    border-color: #10b981;
    color: #059669;
    background: #ecfdf5;
  }
  .ctrl-btn.cancel:hover {
    border-color: #fca5a5;
    color: #dc2626;
    background: #fef2f2;
  }
  .progress-track {
    width: 100%;
    height: 6px;
    background: #eef2f6;
    border-radius: 99px;
    overflow: hidden;
    margin: 2px 0;
  }
  .progress-fill {
    height: 100%;
    background: var(--primary-blue);
    transition: width 0.18s linear;
  }
  .progress-fill.paused-fill {
    background: #94a3b8;
  }
  .stats-row {
    display: flex;
    justify-content: space-between;
    font-size: 11.5px;
    color: #6b7280;
    font-variant-numeric: tabular-nums;
  }
  .speed-txt {
    color: var(--primary-blue);
    font-weight: 500;
  }
  .speed-txt.paused-txt {
    color: #94a3b8;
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
    color: #059669;
    font-weight: 500;
  }
  .open-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    background: #e0f5fe;
    color: var(--primary-blue);
    border: none;
    border-radius: 4px;
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .open-btn:hover {
    background: #bae6fd;
  }
  .err-line {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: #dc2626;
  }
    .progress-fill.indeterminate {
    width: 100% !important;
    background: linear-gradient(90deg, #00aeec 0%, #7dd3fc 50%, #00aeec 100%);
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
  background: linear-gradient(135deg, #f1f5f9 0%, #e2e8f0 100%);
  color: #94a3b8;
  font-size: 8.5px;
  font-weight: 700;
  letter-spacing: 0.04em;
}
:global(:root[data-theme='dark']) .thumb-placeholder {
  background: linear-gradient(135deg, #1e222a 0%, #272c36 100%);
  color: #64748b;
}
  .thumb-placeholder.aria2-badge {
    color: #00aeec;
  }
    .progress-fill.merging-fill { background: #f59e0b; }
  .speed-txt.merging-txt { color: #d97706; font-weight: 600; }
</style>
