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
  @import '$lib/styles/PlaylistsPage.css';
</style>

