<script lang="ts">
  import {
    Search, ListVideo, Clock, Download,
    Wrench, Settings, Radar, Info, FolderOpen, HelpCircle, Terminal, RotateCcw
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    activeTab = 'search',
    onSelect,
    activeDownloadsCount = 0,
    historyCount = 0
  }: {
    activeTab?: string;
    onSelect?: (id: string) => void;
    activeDownloadsCount?: number;
    historyCount?: number;
  } = $props();

  let topItems = $derived([
    { id: 'search', icon: Search, label: t('nav.search') },
    { id: 'playlists', icon: ListVideo, label: t('nav.playlists') },
    { id: 'sniffer', icon: Radar, label: t('nav.sniffer') },
    { id: 'history', icon: Clock, label: t('nav.history') },
    { id: 'downloads', icon: Download, label: t('nav.downloads') },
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
        {:else if item.id === 'history' && historyCount > 0}
          <span class="nav-badge hist-dl">{historyCount}</span>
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
  .sidebar {
    position: relative;
    z-index: 10;
    width: 50px;
    border-right: 1px solid #27272a;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    background: #111113;
    flex-shrink: 0;
  }
  .group { display: flex; flex-direction: column; gap: 6px; }
  .nav-btn {
    position: relative;
    width: 36px; height: 36px;
    border: none; background: none;
    border-radius: 6px; cursor: pointer;
    color: #a1a1aa;
    display: flex; align-items: center; justify-content: center;
    transition: background-color 0.15s ease, color 0.15s ease;
  }
  .nav-btn:hover {
    background: #1c1c1f;
    color: #f4f4f5;
  }
  .nav-btn.active {
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
  }

  .tooltip {
    position: absolute;
    left: calc(100% + 10px);
    top: 50%;
    transform: translateY(-50%);
    background: #18181b;
    border: 1px solid #27272a;
    color: #f4f4f5;
    font-size: 14.5px;
    font-weight: 500;
    line-height: 1.4;
    padding: 12px 18px;
    border-radius: 6px;
    white-space: nowrap;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.65);
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.15s ease;
    z-index: 100;
  }
  .nav-btn:hover .tooltip { visibility: visible; opacity: 1; }
  .nav-badge {
    position: absolute;
    top: -3px;
    right: -4px;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 700;
    line-height: 16px;
    text-align: center;
    color: #ffffff;
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.55);
    pointer-events: none;
  }
  .nav-badge.active-dl {
    background: #0284c7;
  }
  .nav-badge.hist-dl {
    background: #3f3f46;
    color: #e4e4e7;
  }
</style>


