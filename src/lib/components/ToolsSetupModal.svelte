<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { Sparkles, Download, X } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface BinaryTool {
    id: string;
    name: string;
    role: string;
    badge?: string;
    version: string;
    size: string;
    status: 'missing' | 'checking' | 'downloading' | 'ready';
    progress: number;
    path: string;
    enabled?: boolean;
  }

  let {
    open = $bindable(true),
    tools = $bindable<BinaryTool[]>([])
  } = $props();

  let phase = $state<'prompt' | 'installing'>('prompt');
  let logs = $state<string[]>([]);

  let pendingTools = $derived(tools.filter((tool) => tool.status !== 'ready'));
  let isReinstall = $derived(pendingTools.length === 0);

  let overallProgress = $derived.by(() => {
    if (tools.length === 0) return 100;
    const sum = tools.reduce((acc, tool) => acc + tool.progress, 0);
    return Math.round(sum / tools.length);
  });

  let activeTool = $derived(
    tools.find((tool) => tool.status === 'downloading') ?? tools[tools.length - 1]
  );

  async function startSetup() {
    phase = 'installing';
    logs = [t('setup.log_init')];

    if (isReinstall) {
      tools = tools.map((tool) => ({ ...tool, status: 'missing', progress: 0 }));
    }

    const unlisten = await listen<{
      id: string;
      status: 'downloading' | 'extracting' | 'ready';
      progress: number;
      message: string;
    }>('tool-progress', (event) => {
      const { id, status, progress, message } = event.payload;
      logs = [...logs.slice(-5), message];

      tools = tools.map((tool) =>
        tool.id === id
          ? { ...tool, status: status === 'extracting' ? 'downloading' : status, progress }
          : tool
      );
    });

    try {
      const isNightly = (() => {
        try {
          const raw = localStorage.getItem('dvm_settings');
          return raw ? JSON.parse(raw).ytdlp_nightly === true : false;
        } catch {
          return false;
        }
      })();

      await invoke('install_all_tools', { force: isReinstall, nightly: isNightly });

      const statuses = await invoke<
        { id: string; installed: boolean; path: string; version: string }[]
      >('check_all_tools');

      tools = tools.map((tool) => {
        const found = statuses.find((s) => s.id === tool.id);
        return found
          ? { ...tool, path: found.path, version: found.version, status: 'ready', progress: 100 }
          : tool;
      });

      setTimeout(() => {
        open = false;
        phase = 'prompt';
      }, 800);
    } catch (err) {
      logs = [...logs, `[Error] ${err}`];
    } finally {
      unlisten();
    }
  }

</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" onclick={() => { if (phase === 'prompt') open = false; }}>
    <div class="setup-card" onclick={(e) => e.stopPropagation()}>
      {#if phase === 'prompt'}
        <div class="card-header">
          <div class="icon-badge"><Sparkles size={18} color="#18191c" /></div>
          <div style="flex: 1;">
            <h3>{t('setup.title')}</h3>
            <p>{t('setup.subtitle')}</p>
          </div>
          <button class="close-x" onclick={() => (open = false)} title={t('titlebar.close')}>
            <X size={16} />
          </button>
        </div>

        <div class="summary-bar">
          <div>
            <span class="meta-label">{t('setup.status_lbl')}</span>
            <strong>
              {isReinstall
                ? t('setup.all_installed')
                : `${pendingTools.length} ${t('setup.pending_install')}`}
            </strong>
          </div>
          <div class="right-meta">
            <span class="meta-label">{t('setup.size_lbl')}</span>
            <strong class="size-num">~198 MB</strong>
          </div>
        </div>

        <div class="tools-grid">
          {#each tools as tool}
            <div class="tool-box">
              <div>
                <div class="tool-name">{tool.name}</div>
                <div class="tool-sub">{tool.size} • {tool.version}</div>
              </div>
              <span class="dot" class:ready={tool.status === 'ready'}></span>
            </div>
          {/each}
        </div>

        <button class="install-btn" onclick={startSetup}>
          <Download size={16} />
          <span>
            {isReinstall
              ? t('setup.reinstall_btn')
              : t('setup.install_btn')}
          </span>
        </button>

      {:else}
<div class="card-header">
  <div class="icon-badge"><Sparkles size={18} color="#18191c" /></div>
  <div>
    <h3>{t('setup.config_title')}</h3>
    <p>{t('setup.config_subtitle')}</p>
  </div>
  <button class="close-btn" onclick={() => (open = false)}>
  <X size={18} />
</button>

</div>

        <div class="overall-box">
          <div class="overall-top">
            <div>
              <span class="meta-label">{t('setup.overall_lbl')}</span>
              <div class="active-wrap">
                <span class="circle-spinner"></span>
                <div class="active-line">
                  {activeTool?.name} • {t('setup.downloading_lbl')}
                </div>
              </div>
            </div>
            <div class="big-pct">{overallProgress}%</div>
          </div>

          <div class="progress-track">
            <div class="progress-fill" style="width: {overallProgress}%"></div>
          </div>

          <div class="stage-grid">
            <div>
              <span class="meta-label">{t('setup.active_tool_lbl')}</span>
              <div class="stage-val">{activeTool?.name}</div>
            </div>
            <div>
              <span class="meta-label">{t('setup.state_lbl')}</span>
              <div class="stage-val">{t('setup.extracting_lbl')}</div>
            </div>
          </div>
        </div>

        <div class="run-list">
          <span class="meta-label">{t('setup.session_tools_lbl')}</span>
          {#each tools as tool}
            <div class="run-row">
              <div class="run-info">
                <span>{tool.name}</span>
                <span class="pct-txt">{tool.progress}%</span>
              </div>
              <div class="mini-track">
                <div class="mini-fill" style="width: {tool.progress}%"></div>
              </div>
            </div>
          {/each}
        </div>

        <div class="mini-console">
          {#each logs as line}
            <div>{line}</div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  @import '$lib/styles/ToolsSetupModal.css';
  .card-header {
  display: flex;
  align-items: flex-start; /* Allinea l'icona X al bordo superiore */
  gap: 12px;
}

.close-btn {
  margin-left: auto; /* Spinge il pulsante completamente a destra */
  background: transparent;
  border: none;
  color: var(--text-muted);
  cursor: pointer;
  padding: 4px;
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: color 0.15s ease, background 0.15s ease;
}

.close-btn:hover {
  color: var(--text-primary);
  background: rgba(255, 255, 255, 0.08);
}

</style>

