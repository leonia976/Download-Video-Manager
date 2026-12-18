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
      await invoke('install_all_tools', { force: isReinstall });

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
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 300;
  }
  .setup-card,
  .setup-card * {
    -webkit-user-select: text;
    user-select: text;
  }

  .setup-card {
    width: 480px;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 14px;
    padding: 20px;
    box-shadow: 0 20px 48px rgba(0, 0, 0, 0.8);
    color: #f4f4f5;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .card-header {
    display: flex;
    gap: 12px;
    align-items: flex-start;
  }
  .close-x {
    background: none;
    border: none;
    color: #a1a1aa;
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
    display: flex;
    transition: all 0.12s;
  }
  .close-x:hover {
    background: #27272a;
    color: #f4f4f5;
  }
  .icon-badge {
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: rgba(56, 189, 248, 0.12);
    border: 1px solid rgba(56, 189, 248, 0.25);
    color: #38bdf8;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .card-header h3 {
    font-size: 15px;
    font-weight: 600;
    color: #f4f4f5;
    margin: 0;
  }
  .card-header p {
    font-size: 12px;
    color: #a1a1aa;
    margin-top: 2px;
  }
  .summary-bar {
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 10px;
    padding: 12px 14px;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .meta-label {
    display: block;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.04em;
    color: #71717a;
    margin-bottom: 2px;
  }
  .summary-bar strong {
    font-size: 13px;
    color: #f4f4f5;
  }
  .right-meta { text-align: right; }
  .size-num { font-size: 16px !important; }

  .tools-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .tool-box {
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 10px;
    padding: 10px 12px;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .tool-name {
    font-size: 13px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .tool-sub {
    font-size: 11px;
    color: #a1a1aa;
    margin-top: 2px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #f87171;
    box-shadow: 0 0 6px rgba(248, 113, 113, 0.5);
  }
  .dot.ready {
    background: #34d399;
    box-shadow: 0 0 6px rgba(52, 211, 153, 0.5);
  }

  .install-btn {
    width: 100%;
    height: 40px;
    border: none;
    border-radius: 10px;
    background: #0284c7;
    color: #ffffff;
    font-size: 13.5px;
    font-weight: 500;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    cursor: pointer;
    transition: background 0.15s;
  }
  .install-btn:hover { background: #0369a1; }

  .overall-box, .run-list {
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 10px;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .overall-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .active-line {
    font-size: 13px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .big-pct {
    font-size: 22px;
    font-weight: 700;
    color: #f4f4f5;
  }
  .progress-track {
    height: 6px;
    background: #27272a;
    border-radius: 99px;
    overflow: hidden;
  }
  .progress-fill {
    height: 100%;
    background: #38bdf8;
    transition: width 0.2s ease;
  }
  .stage-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    padding-top: 4px;
  }
  .stage-val {
    font-size: 12px;
    color: #d4d4d8;
    font-weight: 500;
  }
  .run-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .run-info {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: #e4e4e7;
  }
  .pct-txt { color: #a1a1aa; font-variant-numeric: tabular-nums; }
  .mini-track {
    height: 4px;
    background: #27272a;
    border-radius: 99px;
    overflow: hidden;
  }
  .mini-fill {
    height: 100%;
    background: #38bdf8;
    transition: width 0.2s ease;
  }
  .mini-console {
    background: #111113;
    color: #a1a1aa;
    border: 1px solid #27272a;
    font-family: ui-monospace, Consolas, monospace;
    font-size: 11px;
    padding: 8px 10px;
    border-radius: 8px;
    line-height: 1.45;
    user-select: text;
    cursor: text;
  }
  .active-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .circle-spinner {
    width: 15px;
    height: 15px;
    border: 2px solid #27272a;
    border-top-color: #38bdf8;
    border-radius: 50%;
    animation: spinCircle 0.75s linear infinite;
    flex-shrink: 0;
  }

  @keyframes spinCircle {
    to {
      transform: rotate(360deg);
    }
  }
</style>

