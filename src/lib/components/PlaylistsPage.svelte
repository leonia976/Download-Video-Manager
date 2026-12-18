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
    color: #f4f4f5;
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
    border: 1px solid #27272a;
    border-radius: 4px;
    padding: 0 8px 0 10px;
    background: #141416;
    gap: 4px;
    transition: border-color 0.15s ease;
  }
  .input-wrap:focus-within {
    border-color: var(--primary-blue, #38bdf8);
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
    color: #f4f4f5;
  }
  .input-wrap input::placeholder {
    color: #71717a;
  }
  .clear-btn {
    background: none;
    border: none;
    color: #71717a;
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .clear-btn:hover {
    color: #f87171;
    background: rgba(239, 68, 68, 0.14);
  }
  .add-btn {
    height: 34px;
    padding: 0 14px;
    border: none;
    border-radius: 4px;
    background: #0284c7;
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s;
  }
  .add-btn:hover:not(:disabled) {
    background: #0369a1;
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
    text-align: center;
  }
  .card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    flex-shrink: 0;
    overflow: hidden;
    transition: border-color 0.15s ease, background-color 0.15s ease;
  }
  .card:hover {
    border-color: #3f3f46;
    background: #18181b;
  }
  .icon-box {
    width: 40px;
    height: 40px;
    border-radius: 8px;
    background: rgba(56, 189, 248, 0.12);
    border: 1px solid rgba(56, 189, 248, 0.25);
    color: var(--primary-blue, #38bdf8);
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
    color: #f4f4f5;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .badge {
    font-size: 11px;
    background: #222226;
    border: 1px solid #2e2e33;
    color: #a1a1aa;
    padding: 1px 6px;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .url {
    font-size: 11.5px;
    color: #a1a1aa;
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
  .icon-btn:hover {
    border-color: rgba(56, 189, 248, 0.4);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .explore-btn {
    height: 28px;
    padding: 0 12px;
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 5px;
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .explore-btn:hover {
    background: rgba(56, 189, 248, 0.24);
  }
  .del-btn {
    width: 28px;
    height: 28px;
    border: none;
    background: none;
    color: #71717a;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .del-btn:hover {
    background: rgba(239, 68, 68, 0.14);
    color: #f87171;
  }
</style>

