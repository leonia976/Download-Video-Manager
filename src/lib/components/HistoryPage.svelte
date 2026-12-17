<script lang="ts">
  import { openPath, openUrl } from '@tauri-apps/plugin-opener';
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
    border: 1px solid var(--border-color);
    border-radius: 4px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    gap: 8px;
    background: #ffffff;
  }
  .search-box:focus-within {
    border-color: var(--primary-blue);
  }
  .search-box input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    font-size: 12.5px;
  }
  .clear-btn {
    height: 32px;
    padding: 0 12px;
    border: 1px solid #fecaca;
    background: #fef2f2;
    color: #dc2626;
    border-radius: 4px;
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    flex-shrink: 0;
  }
  .clear-btn:hover {
    background: #fee2e2;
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
  }
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: #9ca3af;
    font-size: 13px;
  }
.row-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 12px;
  min-height: 70px;
  background: #ffffff;
  border: 1px solid #e5e7eb;
  border-radius: 8px;
  width: 100%;
  min-width: 0;
  box-sizing: border-box;
  transition: border-color 0.15s ease, background-color 0.15s ease, box-shadow 0.15s ease;
}
.row-card:hover {
  border-color: var(--primary-blue);
  background-color: #f8fcff;
  box-shadow: 0 3px 10px rgba(0, 174, 236, 0.08);
}
  .thumb {
    width: 96px;
    height: 54px;
    border-radius: 5px;
    overflow: hidden;
    background: #f1f5f9;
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
    color: #6b7280;
  }
  /* Tronca eventuali testi/URL lunghi dentro .sub */
  .sub > span:not(.tag) {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tag {
    background: #f3f4f6;
    color: #4b5563;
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
    background: #f8fafc;
    border: 1px solid #e2e8f0;
    color: #475569;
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
    border-color: var(--primary-blue);
    color: var(--primary-blue);
    background: #f0f9ff;
  }
  .play-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    background: #e0f5fe;
    color: var(--primary-blue);
    border: none;
    border-radius: 5px;
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    margin-left: 2px;
  }
  .play-btn:hover {
    background: #bae6fd;
  }
  .del-btn {
    background: none;
    border: none;
    color: #9ca3af;
    width: 28px;
    height: 28px;
    border-radius: 5px;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .del-btn:hover {
    background: #fee2e2;
    color: #dc2626;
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

</style>


