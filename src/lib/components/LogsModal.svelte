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
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 260;
    animation: fadeIn 0.35s ease forwards;
  }
  .backdrop.closing { animation: fadeOut 0.35s ease forwards; }
  .modal {
    width: 820px;
    max-width: 94vw;
    height: 82vh;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 10px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.75);
    color: #f4f4f5;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: scaleIn 0.4s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }
  .modal.closing { animation: scaleOut 0.4s cubic-bezier(0.25, 0.1, 0.25, 1) forwards; }

  @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
  @keyframes fadeOut { from { opacity: 1; } to { opacity: 0; } }
  @keyframes scaleIn { from { opacity: 0; transform: scale(0.15); } to { opacity: 1; transform: scale(1); } }
  @keyframes scaleOut { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(0.15); } }

  .header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
    font-size: 14.5px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .close-btn {
    margin-left: auto;
    background: none;
    border: none;
    cursor: pointer;
    color: #a1a1aa;
    display: flex;
    padding: 4px;
    border-radius: 5px;
    transition: all 0.12s;
  }
  .close-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }
  .toolbar {
    display: flex;
    gap: 8px;
    padding: 0 16px 10px;
  }
  .search-box {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 5px;
    padding: 0 8px;
    height: 32px;
    color: #a1a1aa;
    transition: border-color 0.15s;
  }
  .search-box:focus-within {
    border-color: #38bdf8;
  }
  .search-box input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: #f4f4f5;
    font-size: 12.5px;
  }
  .search-box input::placeholder {
    color: #71717a;
  }
  .clear-x {
    background: none;
    border: none;
    color: #71717a;
    cursor: pointer;
    display: flex;
  }
  .clear-x:hover {
    color: #f4f4f5;
  }
  .level-select {
    height: 32px;
    border: 1px solid #27272a;
    border-radius: 5px;
    padding: 0 10px;
    font-size: 12.5px;
    background: #1c1c1f;
    color: #f4f4f5;
    color-scheme: dark;
    outline: none;
    cursor: pointer;
  }
  .level-select:focus {
    border-color: #38bdf8;
  }
  .open-file-btn {
    height: 32px;
    padding: 0 14px;
    border: none;
    border-radius: 5px;
    background: #0284c7;
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .open-file-btn:hover { background: #0369a1; }

  .console {
    flex: 1;
    margin: 0 16px;
    padding: 14px;
    background: #050805;
    color: #00ff41;
    border: 1px solid #0f2912;
    border-radius: 6px;
    overflow: auto;
    font-family: ui-monospace, Consolas, 'Courier New', monospace;
    font-size: 12.5px;
    line-height: 1.6;
    text-shadow: 0 0 4px rgba(0, 255, 65, 0.25);
    user-select: text;
    -webkit-user-select: text;
    color-scheme: dark;
  }
  .empty {
    color: #166534;
    text-align: center;
    margin-top: 40px;
  }
  .log-item {
    margin-bottom: 6px;
    word-break: break-word;
  }
  .ts {
    color: #15803d;
    margin-right: 6px;
  }
  .badge {
    padding: 1px 6px;
    border-radius: 3px;
    font-size: 10.5px;
    font-weight: 700;
    margin-right: 6px;
    background: #052e16;
    border: 1px solid #166534;
    color: #4ade80;
  }
  .badge.info {
    color: #00ff41;
    border-color: #00ff41;
  }
  .badge.warn {
    color: #facc15;
    border-color: #ca8a04;
    background: #1c1917;
  }
  .badge.error {
    color: #ff3333;
    border-color: #dc2626;
    background: #1f0909;
    text-shadow: 0 0 5px rgba(255, 51, 51, 0.4);
  }
  .src {
    color: #22c55e;
    font-weight: 600;
    margin-right: 5px;
  }
  .msg {
    color: #86efac;
  }

  .footer {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
  }
  .chk {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: #a1a1aa;
    cursor: pointer;
  }
  .chk input { accent-color: #38bdf8; }
  .size-badge {
    font-size: 11.5px;
    color: #a1a1aa;
    background: #1c1c1f;
    border: 1px solid #27272a;
    padding: 2px 8px;
    border-radius: 4px;
  }
  .clear-btn {
    margin-left: auto;
    height: 30px;
    padding: 0 12px;
    border: 1px solid rgba(248, 113, 113, 0.25);
    background: rgba(239, 68, 68, 0.1);
    color: #f87171;
    border-radius: 5px;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .clear-btn:hover {
    background: rgba(239, 68, 68, 0.18);
    border-color: rgba(248, 113, 113, 0.4);
  }
</style>



