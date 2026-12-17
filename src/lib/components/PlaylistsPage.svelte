<script lang="ts">
  import { onMount } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { Plus, PlaySquare, ExternalLink, Trash2, ListVideo, X } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface SavedChannel {
    id: string;
    name: string;
    url: string;
    type: 'Channel' | 'Playlist';
  }

  let { onExplore }: { onExplore: (url: string) => void } = $props();

  let items = $state<SavedChannel[]>([]);
  let newName = $state('');
  let newUrl = $state('');

  onMount(() => {
    try {
      const raw = localStorage.getItem('dvm_saved_playlists');
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) items = parsed;
      }
    } catch {}
  });

  function persist(updated: SavedChannel[]) {
    items = updated;
    try {
      localStorage.setItem('dvm_saved_playlists', JSON.stringify(updated));
    } catch {}
  }

  function addEntry() {
    const cleanUrl = newUrl.trim();
    if (!cleanUrl) return;

    const isPl = cleanUrl.includes('list=');
    const label = newName.trim() || (isPl ? t('pl.saved_playlist') : t('pl.saved_channel'));

    const entry: SavedChannel = {
      id: `${Date.now()}`,
      name: label,
      url: cleanUrl,
      type: isPl ? 'Playlist' : 'Channel'
    };

    persist([entry, ...items]);
    newName = '';
    newUrl = '';
  }

  function removeEntry(id: string) {
    persist(items.filter((i) => i.id !== id));
  }
</script>


<div class="playlists-page">
  <div class="add-bar">
    <div class="input-wrap name-wrap">
      <input
        type="text"
        bind:value={newName}
        placeholder={t('pl.name_placeholder')}
      />
      {#if newName}
        <button type="button" class="clear-btn" onclick={() => (newName = '')} title="Clear">
          <X size={12} />
        </button>
      {/if}
    </div>

    <div class="input-wrap url-wrap">
      <input
        type="text"
        bind:value={newUrl}
        onkeydown={(e) => e.key === 'Enter' && addEntry()}
        placeholder={t('pl.url_placeholder')}
      />
      {#if newUrl}
        <button type="button" class="clear-btn" onclick={() => (newUrl = '')} title="Clear">
          <X size={12} />
        </button>
      {/if}
    </div>

    <button class="add-btn" disabled={!newUrl.trim()} onclick={addEntry}>
      <Plus size={15} />
      <span>{t('pl.add')}</span>
    </button>
  </div>


  <div class="list">
    {#if items.length === 0}
      <div class="empty">
        <ListVideo size={28} color="#cbd5e1" />
        <span>{t('pl.empty')}</span>
      </div>
    {:else}
      {#each items as item (item.id)}
        <div class="card">
          <div class="icon-box">
            <PlaySquare size={20} color="#00aeec" />
          </div>

          <div class="info">
            <div class="top">
              <span class="name">{item.name}</span>
              <span class="badge">{item.type === 'Playlist' ? t('pl.type_playlist') : t('pl.type_channel')}</span>
            </div>
            <div class="url" title={item.url}>{item.url}</div>
          </div>

          <div class="actions">
            <button
              class="icon-btn"
              onclick={() => openUrl(item.url)}
              title={t('pl.open_browser')}
            >
              <ExternalLink size={14} />
            </button>
            <button class="explore-btn" onclick={() => onExplore(item.url)}>
              {t('pl.explore')}
            </button>
            <button class="del-btn" onclick={() => removeEntry(item.id)} title={t('pl.remove')}>
              <Trash2 size={14} />
            </button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</div>


<style>
  .playlists-page {
    display: flex;
    flex-direction: column;
    height: 100%;
    gap: 12px;
    overflow: hidden;
  }
  .add-bar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .input-wrap {
    display: flex;
    align-items: center;
    height: 34px;
    border: 1px solid var(--border-color);
    border-radius: 4px;
    padding: 0 8px 0 10px;
    background: #ffffff;
    gap: 4px;
  }
  .input-wrap:focus-within {
    border-color: var(--primary-blue);
  }
  .name-wrap {
    width: 190px;
  }
  .url-wrap {
    flex: 1;
    min-width: 0;
  }
  .input-wrap input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    font-size: 12.5px;
    background: transparent;
  }
  .clear-btn {
    background: none;
    border: none;
    color: #9ca3af;
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .clear-btn:hover {
    color: #dc2626;
    background: #fee2e2;
  }
  .add-btn {
    height: 34px;
    padding: 0 14px;
    border: none;
    border-radius: 4px;
    background: var(--primary-blue);
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    flex-shrink: 0;
  }
  .add-btn:hover:not(:disabled) {
    background: #009cd6;
  }
  .add-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .list {
    flex: 1;
    overflow-y: auto;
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
    text-align: center;
  }
  .card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #ffffff;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
    flex-shrink: 0;
    overflow: hidden;
  }
  .icon-box {
    width: 40px;
    height: 40px;
    border-radius: 8px;
    background: #f0f9ff;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .info {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    font-size: 13.5px;
    font-weight: 600;
    color: #18191c;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .badge {
    font-size: 11px;
    background: #f3f4f6;
    color: #4b5563;
    padding: 1px 6px;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .url {
    font-size: 11.5px;
    color: #6b7280;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }
  .icon-btn {
    width: 28px;
    height: 28px;
    border: 1px solid #e2e8f0;
    background: #f8fafc;
    color: #475569;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .icon-btn:hover {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
  }
  .explore-btn {
    height: 28px;
    padding: 0 12px;
    border: none;
    border-radius: 5px;
    background: #e0f5fe;
    color: var(--primary-blue);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .explore-btn:hover {
    background: #bae6fd;
  }
  .del-btn {
    width: 28px;
    height: 28px;
    border: none;
    background: none;
    color: #9ca3af;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .del-btn:hover {
    background: #fee2e2;
    color: #dc2626;
  }
</style>
