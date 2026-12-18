<script lang="ts">
  import { openPath, openUrl } from '@tauri-apps/plugin-opener';
  import DownloadHeatmap from './DownloadHeatmap.svelte';
  import {
    Play,
    Trash2,
    Search,
    History,
    RotateCcw,
    Copy,
    Check,
    ExternalLink,
    PlaySquare
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface HistoryEntry {
    id: string;
    title: string;
    url: string;
    thumbnail: string;
    format_id: string;
    format_label: string;
    size_str: string;
    file_path: string;
    downloaded_at: string;
  }

  let {
    entries = $bindable<HistoryEntry[]>([]),
    onClear,
    onRemove,
    onRequeue
  }: {
    entries: HistoryEntry[];
    onClear: () => void;
    onRemove: (id: string) => void;
    onRequeue: (entry: HistoryEntry) => void;
  } = $props();

  let filterText = $state('');
  let copiedId = $state<string | null>(null);
  let failedThumbs = $state<Record<string, boolean>>({});

  let filteredEntries = $derived(
    entries.filter(
      (e) =>
        e.title.toLowerCase().includes(filterText.trim().toLowerCase()) ||
        (e.url && e.url.toLowerCase().includes(filterText.trim().toLowerCase()))
    )
  );

  async function openFile(path: string) {
    if (!path || !path.trim()) {
      alert(t('hist.no_path'));
      return;
    }
    try {
      await openPath(path);
    } catch (err) {
      const folder = path.replace(/\\[^\\]+$/, '');
      if (folder && folder !== path) {
        try {
          await openPath(folder);
          return;
        } catch {}
      }
      alert(`${t('hist.open_error')}\n${path}\n\n${t('hist.moved_or_deleted')}`);
    }
  }

  async function copyLink(item: HistoryEntry) {
    if (!item.url) return;
    await navigator.clipboard.writeText(item.url);
    copiedId = item.id;
    setTimeout(() => {
      if (copiedId === item.id) copiedId = null;
    }, 1500);
  }
</script>

<div class="history-page">
  <div class="top-bar">
    <div class="search-box">
      <Search size={14} color="#9ca3af" />
      <input
        type="text"
        bind:value={filterText}
        placeholder={t('hist.filter_placeholder')}
      />
    </div>

    {#if entries.length > 0}
      <button class="clear-btn" onclick={onClear}>
        <Trash2 size={13} />
        <span>{t('hist.clear')}</span>
      </button>
    {/if}
  </div>

  <div class="list">
  <DownloadHeatmap {entries} />
    {#if filteredEntries.length === 0}
      <div class="empty">
        <History size={28} color="#cbd5e1" />
        <span>{t('hist.empty')}</span>
      </div>
    {:else}
      {#each filteredEntries as item (item.id)}
        <div class="row-card">
          <div class="thumb">
            {#if item.thumbnail && !failedThumbs[item.id]}
              <img
                src={item.thumbnail}
                alt={item.title}
                loading="lazy"
                referrerpolicy="no-referrer"
                onerror={() => (failedThumbs[item.id] = true)}
              />
            {:else}
              <div class="thumb-placeholder">
                <PlaySquare size={20} color="#94a3b8" />
                <span>NO PREVIEW</span>
              </div>
            {/if}
          </div>

          <div class="meta">
            <div class="title" title={item.title}>{item.title}</div>
            <div class="sub">
              <span class="tag">{item.format_label}</span>
              {#if item.size_str}
                <span>{item.size_str}</span>
              {/if}
              <span>{item.downloaded_at}</span>
            </div>
          </div>

          <div class="actions">
            {#if item.url}
              <button
                class="icon-action requeue"
                onclick={() => onRequeue(item)}
                title={t('hist.requeue')}
              >
                <RotateCcw size={14} />
              </button>

              <button
                class="icon-action"
                onclick={() => copyLink(item)}
                title={t('hist.copy_link')}
              >
                {#if copiedId === item.id}
                  <Check size={14} color="#059669" />
                {:else}
                  <Copy size={14} />
                {/if}
              </button>

              <button
                class="icon-action"
                onclick={() => openUrl(item.url)}
                title={t('pl.open_browser')}
              >
                <ExternalLink size={14} />
              </button>
            {/if}

            {#if item.file_path}
              <button class="play-btn" onclick={() => openFile(item.file_path)} title={t('dl.open')}>
                <Play size={13} />
                <span>{t('dl.open')}</span>
              </button>
            {/if}

            <button class="del-btn" onclick={() => onRemove(item.id)} title={t('hist.remove')}>
              <Trash2 size={14} />
            </button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</div>
<style>
  .history-page {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    min-width: 0; /* Impedisce alla pagina di allargarsi oltre la finestra */
    gap: 10px;
    overflow: hidden;
    color: #f4f4f5;
  }
  .top-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .search-box {
    flex: 1;
    min-width: 0;
    height: 32px;
    border: 1px solid #27272a;
    border-radius: 4px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    gap: 8px;
    background: #141416;
    color: #a1a1aa;
    transition: border-color 0.15s ease;
  }
  .search-box:focus-within {
    border-color: var(--primary-blue, #38bdf8);
  }
  .search-box input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: #f4f4f5;
    font-size: 12.5px;
  }
  .search-box input::placeholder {
    color: #71717a;
  }
  .clear-btn {
    height: 32px;
    padding: 0 12px;
    border: 1px solid rgba(248, 113, 113, 0.25);
    background: rgba(239, 68, 68, 0.1);
    color: #f87171;
    border-radius: 4px;
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .clear-btn:hover {
    background: rgba(239, 68, 68, 0.18);
    border-color: rgba(248, 113, 113, 0.4);
  }
  .list {
    flex: 1;
    min-width: 0; /* Vincola la lista alla larghezza disponibile */
    overflow-y: auto;
    overflow-x: hidden;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-bottom: 12px;
    color-scheme: dark;
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: #71717a;
    font-size: 13px;
  }
  .row-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    min-height: 70px;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    transition: border-color 0.15s ease, background-color 0.15s ease, box-shadow 0.15s ease;
  }
  .row-card:hover {
    border-color: rgba(56, 189, 248, 0.45);
    background-color: #19191c;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.4);
  }
  .thumb {
    width: 96px;
    height: 54px;
    border-radius: 5px;
    overflow: hidden;
    background: #1c1c1f;
    flex-shrink: 0;
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform 0.2s ease;
  }
  .row-card:hover .thumb img {
    transform: scale(1.06);
  }
  .meta {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .title {
    flex: 1;
    min-width: 0;
    font-size: 13.5px;
    line-height: 1.4;
    color: #f4f4f5;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .sub {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    font-size: 11.5px;
    color: #a1a1aa;
  }
  /* Tronca eventuali testi/URL lunghi dentro .sub */
  .sub > span:not(.tag) {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tag {
    background: #222226;
    border: 1px solid #2e2e33;
    color: #a1a1aa;
    padding: 1px 6px;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }
  .icon-action {
    background: #1c1c1f;
    border: 1px solid #27272a;
    color: #a1a1aa;
    width: 28px;
    height: 28px;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .icon-action:hover {
    border-color: rgba(56, 189, 248, 0.4);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .play-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 5px;
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    margin-left: 2px;
    transition: background 0.12s;
  }
  .play-btn:hover {
    background: rgba(56, 189, 248, 0.24);
  }
  .del-btn {
    background: none;
    border: none;
    color: #71717a;
    width: 28px;
    height: 28px;
    border-radius: 5px;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: all 0.12s;
  }
  .del-btn:hover {
    background: rgba(239, 68, 68, 0.14);
    color: #f87171;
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
</style>



