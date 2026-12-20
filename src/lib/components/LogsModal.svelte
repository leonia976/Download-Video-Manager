<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { X, Search, Terminal } from '@lucide/svelte';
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
  let logDir = $state('');
  let logSizeKb = $state('0.00 KB');
  let isClosing = $state(false);
  let originStyle = $state('0px 100%');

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
      refreshLogInfo();
      const btn = document.getElementById('nav-btn-logs');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(820, window.innerWidth * 0.94);
        const modalH = window.innerHeight * 0.82;
        const ox = r.left + r.width / 2 - (window.innerWidth - modalW) / 2;
        const oy = r.top + r.height / 2 - (window.innerHeight - modalH) / 2;
        originStyle = `${ox}px ${oy}px`;
      }
    }
  });


  function closeModal() {
    if (isClosing) return;
    isClosing = true;
    setTimeout(() => {
      isClosing = false;
      open = false;
    }, 430);
  }

  let filteredLogs = $derived(
    logs.filter((entry) => {
      const matchLevel = levelFilter === 'ALL' || entry.level === levelFilter;
      const q = filterText.trim().toLowerCase();
      const matchText =
        !q ||
        entry.message.toLowerCase().includes(q) ||
        entry.source.toLowerCase().includes(q);
      return matchLevel && matchText;
    })
  );

  async function openLogFolder() {
    if (!logDir) await refreshLogInfo();
    if (logDir) {
      await invoke('open_folder_in_explorer', { path: logDir });
    }
  }

  async function clearAllLogs() {
    logs = [];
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
      onclick={(e) => e.stopPropagation()}
    >
      <div class="header">
        <Terminal size={17} color="#00aeec" />
        <span>{t('logs.title')}</span>
        <button class="close-btn" onclick={closeModal} title={t('about.close')}>
          <X size={16} />
        </button>
      </div>

      <div class="toolbar">
        <div class="search-box">
          <Search size={13} color="#9ca3af" />
          <input type="text" bind:value={filterText} placeholder={t('logs.filter_placeholder')} />
          {#if filterText}
            <button class="clear-x" onclick={() => (filterText = '')}>
              <X size={12} />
            </button>
          {/if}
        </div>

        <select class="level-select" bind:value={levelFilter}>
          <option value="ALL">{t('logs.level_all')}</option>
          <option value="DEBUG">{t('logs.level_debug')}</option>
          <option value="INFO">{t('logs.level_info')}</option>
          <option value="WARN">{t('logs.level_warn')}</option>
          <option value="ERROR">{t('logs.level_error')}</option>
        </select>

        <button class="open-file-btn" onclick={openLogFolder}>{t('logs.open_folder')}</button>
      </div>

      <div class="console">
        {#if filteredLogs.length === 0}
          <div class="empty">{t('logs.empty')}</div>
        {:else}
          {#each filteredLogs as entry, i (i)}
            <div class="log-item">
              <span class="ts">{entry.ts}</span>
              <span class="badge {entry.level.toLowerCase()}">{entry.level}</span>
              <span class="src">{entry.source}:</span>
              <span class="msg">{entry.message}</span>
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

        <button class="clear-btn" onclick={clearAllLogs}>{t('logs.clear')}</button>
      </div>
    </div>
  </div>
{/if}


<style>
  @import '$lib/styles/LogsModal.css';
</style>



