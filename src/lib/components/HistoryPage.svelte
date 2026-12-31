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
    PlaySquare,
    Download,
    X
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
    onRequeue,
    onRequeueBatch
  }: {
    entries: HistoryEntry[];
    onClear: () => void;
    onRemove: (id: string) => void;
    onRequeue: (entry: HistoryEntry) => void;
    onRequeueBatch?: (items: HistoryEntry[]) => void;
  } = $props();


  let filterText = $state('');
  let copiedId = $state<string | null>(null);
  let failedThumbs = $state<Record<string, boolean>>({});
  let selectedIds = $state<Record<string, boolean>>({});

  let filteredEntries = $derived(
    entries.filter(
      (e) =>
        e.title.toLowerCase().includes(filterText.trim().toLowerCase()) ||
        (e.url && e.url.toLowerCase().includes(filterText.trim().toLowerCase()))
    )
  );

  let selectedItems = $derived(entries.filter((e) => selectedIds[e.id]));

  function toggleCardSelect(id: string) {
    selectedIds = {
      ...selectedIds,
      [id]: !selectedIds[id]
    };
  }

  function clearSelection() {
    selectedIds = {};
  }

  function addSelectedToDownloads() {
    const valid = selectedItems.filter((item) => !!item.url);
    if (valid.length === 0) return;

    if (onRequeueBatch) {
      onRequeueBatch(valid);
    } else {
      for (const item of valid) {
        onRequeue(item);
      }
    }
    selectedIds = {};
  }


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
      {#if filterText}
        <button
          type="button"
          class="clear-search-x"
          onclick={() => (filterText = '')}
          title={t('search.clear_search')}
        >
          <X size={13} />
        </button>
      {/if}
    </div>


    {#if selectedItems.length >= 2}
      <button type="button" class="batch-dl-btn" onclick={addSelectedToDownloads}>
        <Download size={13} />
        <span>{t('hist.add_selected_dl')} ({selectedItems.length})</span>
      </button>

      <button type="button" class="cancel-sel-btn" onclick={clearSelection}>
        <X size={13} />
        <span>{t('hist.cancel_selection')}</span>
      </button>
    {/if}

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
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="row-card"
          class:selected={!!selectedIds[item.id]}
          onclick={() => toggleCardSelect(item.id)}
        >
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

          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="actions" onclick={(e) => e.stopPropagation()}>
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

            <button
              class="del-btn"
              onclick={() => {
                const next = { ...selectedIds };
                delete next[item.id];
                selectedIds = next;
                onRemove(item.id);
              }}
              title={t('hist.remove')}
            >
              <Trash2 size={14} />
            </button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  @import '$lib/styles/HistoryPage.css';
</style>



