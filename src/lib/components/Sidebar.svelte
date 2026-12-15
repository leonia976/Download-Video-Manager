<script lang="ts">
  import {
    Search, ListVideo, Clock, Download,
    Wrench, Settings, Radar, Info, FolderOpen, HelpCircle, Terminal, RotateCcw
  } from '@lucide/svelte';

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

  const topItems = [
    { id: 'search', icon: Search, label: 'Extract URL / Search' },
    { id: 'playlists', icon: ListVideo, label: 'Playlists & Channels' },
    { id: 'sniffer', icon: Radar, label: 'Web Traffic Sniffer' },
    { id: 'history', icon: Clock, label: 'Chronology' },
    { id: 'downloads', icon: Download, label: 'Download' },
    { id: 'logs', icon: Terminal, label: 'Real-time Logs' }
  ];

  const bottomItems = [
    { id: 'folder', icon: FolderOpen, label: 'Open Downloads Folder' },
    { id: 'tools', icon: Wrench, label: 'Tools' },
    { id: 'settings', icon: Settings, label: 'YT-DLP settings' },
    { id: 'info', icon: Info, label: 'Info' },
    { id: 'help', icon: HelpCircle, label: 'YT-DLP Help' },
    { id: 'reset', icon: RotateCcw, label: 'Reset App' }
  ];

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
  border-right: 1px solid #dadada;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  align-items: center;
  padding: 8px 0;
  background: #f9f9f9;
  flex-shrink: 0;
}
  .group { display: flex; flex-direction: column; gap: 6px; }
  .nav-btn {
    position: relative;
    width: 36px; height: 36px;
    border: none; background: none;
    border-radius: 6px; cursor: pointer;
    color: #18191c;
    display: flex; align-items: center; justify-content: center;
    transition: background-color 0.15s ease;
  }
  .nav-btn:hover { background: #e5e7eb; }
  .nav-btn.active { background: #e0f5fe; color: var(--primary-blue); }

  .tooltip {
    position: absolute;
    left: calc(100% + 10px);
    top: 50%;
    transform: translateY(-50%);
    background: #222222;
    color: #ffffff;
    font-size: 14.5px;
    font-weight: 500;
    line-height: 1.4;
    padding: 12px 18px;
    border-radius: 4px;
    white-space: nowrap;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.2);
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
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
    pointer-events: none;
  }
  .nav-badge.active-dl {
    background: #00aeec;
  }
  .nav-badge.hist-dl {
    background: #64748b;
  }
</style>

