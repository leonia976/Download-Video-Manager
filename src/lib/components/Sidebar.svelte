<script lang="ts">
  import {
    Search, ListVideo, Code2, Clock, Download, FileJson, ListOrdered,
    Wrench, Settings, Radar, Info, FolderOpen, HelpCircle, Terminal, RotateCcw
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    activeTab = 'search',
    onSelect,
    activeDownloadsCount = 0,
    queuedCount = 0,
    historyCount = 0,
    logsCount = 0
  }: {
    activeTab?: string;
    onSelect?: (id: string) => void;
    activeDownloadsCount?: number;
    queuedCount?: number;
    historyCount?: number;
    logsCount?: number;
  } = $props();

  let topItems = $derived([
    { id: 'search', icon: Search, label: t('nav.search') },
    { id: 'playlists', icon: ListVideo, label: t('nav.playlists') },
    { id: 'sniffer', icon: Radar, label: t('nav.sniffer') },
    { id: 'inspector', icon: FileJson, label: t('nav.inspector') },
    { id: 'history', icon: Clock, label: t('nav.history') },
    { id: 'queue', icon: ListOrdered, label: t('nav.queue') || 'Queue' },
    { id: 'downloads', icon: Download, label: t('nav.downloads') },
    { id: 'source', icon: Code2, label: t('nav.source') },
    { id: 'logs', icon: Terminal, label: t('nav.logs') }
  ]);

  let bottomItems = $derived([
    { id: 'folder', icon: FolderOpen, label: t('nav.folder') },
    { id: 'tools', icon: Wrench, label: t('nav.tools') },
    { id: 'settings', icon: Settings, label: t('nav.settings') },
    { id: 'info', icon: Info, label: t('nav.about') },
    { id: 'help', icon: HelpCircle, label: t('nav.help') },
    { id: 'reset', icon: RotateCcw, label: t('nav.reset') }
  ]);

  function selectItem(id: string) {
    onSelect?.(id);
  }
</script>

<aside class="sidebar">
  <div class="group">
    {#each topItems as item (item.id)}
      {@const Icon = item.icon}
      <button
        id="nav-btn-{item.id}"
        class="nav-btn"
        class:active={activeTab === item.id}
        onclick={() => selectItem(item.id)}
      >
        <Icon size={23} strokeWidth={1.8} />

        {#if item.id === 'downloads' && activeDownloadsCount > 0}
          <span class="nav-badge active-dl">{activeDownloadsCount}</span>
        {:else if item.id === 'queue' && queuedCount > 0}
          <span class="nav-badge hist-dl">{queuedCount}</span>
        {:else if item.id === 'history' && historyCount > 0}
          <span class="nav-badge hist-dl">{historyCount}</span>
        {:else if item.id === 'logs' && logsCount > 0}
          <span class="nav-badge hist-dl">{logsCount > 99 ? '99+' : logsCount}</span>
        {/if}

        <span class="tooltip">{item.label}</span>
      </button>
    {/each}
  </div>

  <div class="group">
    {#each bottomItems as item (item.id)}
      {@const Icon = item.icon}
      <button
        id="nav-btn-{item.id}"
        class="nav-btn"
        class:active={activeTab === item.id}
        onclick={() => selectItem(item.id)}
      >
        <Icon size={23} strokeWidth={1.8} />
        <span class="tooltip">{item.label}</span>
      </button>
    {/each}
  </div>
</aside>

<style>
  @import '$lib/styles/Sidebar.css';
</style>
