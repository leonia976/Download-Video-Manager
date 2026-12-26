<script lang="ts">
  import { untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { X, Search, Trash2, FolderOpen, ChevronDown, Copy, Check } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface LogEntry {
    ts: string;
    level: string;
    source: string;
    message: string;
  }

  let {
    open = $bindable(false),
    logs = $bindable<LogEntry[]>([]),
    writeFileLog = $bindable(true)
  }: {
    open: boolean;
    logs: LogEntry[];
    writeFileLog?: boolean;
  } = $props();

  let filterText = $state('');
  let levelFilter = $state('ALL');
  let sourceFilter = $state('ALL');
  let sourceMenuOpen = $state(false);
  let logDir = $state('');
  let logSizeKb = $state('0.00 KB');
  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let isLive = $state(true);
  let consoleEl = $state<HTMLDivElement | null>(null);
  let copiedIdx = $state<number | null>(null);

  const levels = ['ALL', 'ERROR', 'WARN', 'INFO', 'DEBUG'];

  let errCount = $derived(logs.filter((l) => l.level.toUpperCase() === 'ERROR').length);
  let warnCount = $derived(logs.filter((l) => l.level.toUpperCase() === 'WARN').length);

  let availableSources = $derived.by(() => {
    const set = new Set<string>([
      'app',
      'py-worker',
      'yt-dlp',
      'aria2c',
      'downloader',
      'extractor',
      'torrent',
      'archive',
      'github',
      'podcast',
      'sniffer',
      'tools',
      'queue'
    ]);
    for (const l of logs) {
      if (l.source) set.add(l.source.trim());
    }
    return Array.from(set);
  });

  async function refreshLogInfo() {
    try {
      const [dir, bytes] = await invoke<[string, number]>('get_logs_info');
      logDir = dir;
      logSizeKb = `${(bytes / 1024).toFixed(2)} KB`;

      if (logs.length === 0 && bytes > 0) {
        const raw = await invoke<string>('read_log_file');
        const parsed: LogEntry[] = raw
          .split('\n')
          .filter(Boolean)
          .slice(-400)
          .map((line) => {
            const m = line.match(/^(\S+)\s+\[(\w+)\]\s+([^:]+):\s*(.*)$/);
            return m
              ? { ts: m[1], level: m[2], source: m[3], message: m[4] }
              : { ts: '', level: 'INFO', source: 'app', message: line };
          });
        logs = parsed;
      }
    } catch {}
  }

  $effect(() => {
    if (open) {
      isClosing = false;
      sourceMenuOpen = false;
      untrack(() => {
        refreshLogInfo();
      });
      const btn = document.getElementById('nav-btn-logs');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(880, window.innerWidth * 0.94);
        const modalH = window.innerHeight * 0.84;
        const ox = r.left + r.width / 2 - (window.innerWidth - modalW) / 2;
        const oy = r.top + r.height / 2 - (window.innerHeight - modalH) / 2;
        originStyle = `${ox}px ${oy}px`;
      }
    }
  });

  let filteredLogs = $derived(
    logs.filter((entry) => {
      const lvl = entry.level.toUpperCase();
      const matchLevel = levelFilter === 'ALL' || lvl === levelFilter;
      const matchSource = sourceFilter === 'ALL' || entry.source.trim() === sourceFilter;
      const q = filterText.trim().toLowerCase();
      const matchText =
        !q ||
        entry.message.toLowerCase().includes(q) ||
        entry.source.toLowerCase().includes(q) ||
        entry.ts.toLowerCase().includes(q);
      return matchLevel && matchSource && matchText;
    })
  );

  let visibleLogs = $derived(filteredLogs.slice(-300));

  $effect(() => {
    const len = visibleLogs.length;
    if (open && isLive && consoleEl && len > 0) {
      requestAnimationFrame(() => {
        if (consoleEl) consoleEl.scrollTop = consoleEl.scrollHeight;
      });
    }
  });

  async function copyLogRow(entry: LogEntry, idx: number) {
    const fullLine = `${entry.ts} [${entry.level.toUpperCase()}] [${entry.source}] ${entry.message}`;
    await navigator.clipboard.writeText(fullLine).catch(() => {});
    copiedIdx = idx;
    setTimeout(() => {
      if (copiedIdx === idx) copiedIdx = null;
    }, 1400);
  }

  function deleteLogRow(target: LogEntry) {
    logs = logs.filter((item) => item !== target);
  }

  function closeModal() {
    if (isClosing) return;
    isClosing = true;
    sourceMenuOpen = false;
    setTimeout(() => {
      isClosing = false;
      open = false;
    }, 220);
  }

  async function openLogFolder() {
    if (!logDir) await refreshLogInfo();
    if (logDir) {
      await invoke('open_folder_in_explorer', { path: logDir });
    }
  }

  async function clearAllLogs() {
    logs = [];
    sourceFilter = 'ALL';
    await invoke('clear_log_file');
    await refreshLogInfo();
  }
</script>
{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" class:closing={isClosing} onclick={closeModal}>
    <div
      class="modal"
      class:closing={isClosing}
      style="transform-origin: {originStyle};"
      onclick={(e) => {
        e.stopPropagation();
        sourceMenuOpen = false;
      }}
    >
      <div class="header">
        <div class="header-pills">
          <span class="stat-pill err">{errCount} ERR</span>
          <span class="stat-pill warn">{warnCount} WARN</span>
          <span class="stat-pill total">{logs.length} total</span>
          <button
            type="button"
            class="live-pill"
            class:paused={!isLive}
            onclick={() => (isLive = !isLive)}
            title={isLive ? 'Clicca per mettere in pausa lo scorrimento automatico' : 'Clicca per riattivare lo scorrimento in tempo reale'}
          >
            <i class="live-dot"></i>
            <span>{isLive ? 'Live' : 'Paused'}</span>
          </button>
          <button class="hdr-btn" onclick={clearAllLogs} title={t('logs.clear')}>
            <Trash2 size={13} />
            <span>Clear</span>
          </button>
        </div>
      </div>

      <div class="toolbar">
        <div class="level-pills">
          {#each levels as lvl (lvl)}
            <button
              type="button"
              class="lvl-btn"
              class:active={levelFilter === lvl}
              onclick={() => (levelFilter = lvl)}
            >
              {lvl}
            </button>
          {/each}
        </div>

        <div class="custom-select" onclick={(e) => e.stopPropagation()}>
          <button
            type="button"
            class="select-trigger"
            class:open={sourceMenuOpen}
            onclick={() => (sourceMenuOpen = !sourceMenuOpen)}
          >
            <span>{sourceFilter === 'ALL' ? 'All' : sourceFilter}</span>
            <ChevronDown size={14} class="select-arrow" />
          </button>

          {#if sourceMenuOpen}
            <div class="select-menu">
              <button
                type="button"
                class="select-opt"
                class:selected={sourceFilter === 'ALL'}
                onclick={() => {
                  sourceFilter = 'ALL';
                  sourceMenuOpen = false;
                }}
              >
                All
              </button>
              {#each availableSources as src (src)}
                <button
                  type="button"
                  class="select-opt"
                  class:selected={sourceFilter === src}
                  onclick={() => {
                    sourceFilter = src;
                    sourceMenuOpen = false;
                  }}
                >
                  {src}
                </button>
              {/each}
            </div>
          {/if}
        </div>

        <div class="search-box">
          <Search size={14} />
          <input type="text" bind:value={filterText} placeholder={t('logs.filter_placeholder')} />
          {#if filterText}
            <button class="clear-x" onclick={() => (filterText = '')}>
              <X size={12} />
            </button>
          {/if}
        </div>
      </div>

      <div class="console" bind:this={consoleEl}>
        {#if visibleLogs.length === 0}
          <div class="empty">{t('logs.empty')}</div>
        {:else}
          {#each visibleLogs as entry, i (i)}
            {@const lvl = entry.level.toUpperCase()}
            <div
              class="log-row"
              class:row-err={lvl === 'ERROR'}
              class:row-warn={lvl === 'WARN'}
              onclick={() => copyLogRow(entry, i)}
              title="Clicca per copiare questa riga"
            >
              <span class="ts">{entry.ts}</span>
              <span class="lvl {lvl.toLowerCase()}">{lvl}</span>
              <span class="src">[{entry.source}]</span>
              <span class="msg">{entry.message}</span>
              <div class="row-actions">
                <button
                  type="button"
                  class="row-copy-btn"
                  class:copied={copiedIdx === i}
                  onclick={(e) => {
                    e.stopPropagation();
                    copyLogRow(entry, i);
                  }}
                  title="Copia riga"
                >
                  {#if copiedIdx === i}
                    <Check size={13} />
                  {:else}
                    <Copy size={13} />
                  {/if}
                </button>

                <button
                  type="button"
                  class="row-del-btn"
                  onclick={(e) => {
                    e.stopPropagation();
                    deleteLogRow(entry);
                  }}
                  title="Elimina riga"
                >
                  <X size={13} />
                </button>
              </div>
            </div>
          {/each}
        {/if}
      </div>

      <div class="footer">
        <label class="chk">
          <input type="checkbox" bind:checked={writeFileLog} />
          <span>{t('logs.save_to_file')}</span>
        </label>
        <span class="size-badge">{logSizeKb}</span>

        <button class="open-file-btn" onclick={openLogFolder}>
          <FolderOpen size={13} />
          <span>{t('logs.open_folder')}</span>
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  @import '$lib/styles/LogsModal.css';
</style>
