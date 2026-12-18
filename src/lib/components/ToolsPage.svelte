<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import {
    X,
    Wrench,
    RefreshCw,
    FolderOpen,
    CheckCircle2,
    AlertTriangle,
    Download,
    Loader2
  } from '@lucide/svelte';
  import type { BinaryTool } from './ToolsSetupModal.svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    open = $bindable(false),
    tools = $bindable<BinaryTool[]>([]),
    onOpenSetup
  }: {
    open: boolean;
    tools: BinaryTool[];
    onOpenSetup: () => void;
  } = $props();

  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let isUpdatingYtdlp = $state(false);
  let statusMsg = $state('');
  let statusTimer: ReturnType<typeof setTimeout> | undefined;

  function showStatus(msg: string, autoHide = true) {
    statusMsg = msg;
    if (statusTimer) clearTimeout(statusTimer);
    if (autoHide && msg) {
      statusTimer = setTimeout(() => {
        statusMsg = '';
      }, 5000);
    }
  }

  $effect(() => {
    if (open) {
      isClosing = false;
      statusMsg = '';
      const btn = document.getElementById('nav-btn-tools');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(640, window.innerWidth * 0.94);
        const modalH = Math.min(480, window.innerHeight * 0.88);
        const modalLeft = (window.innerWidth - modalW) / 2;
        const modalTop = (window.innerHeight - modalH) / 2;
        const ox = r.left + r.width / 2 - modalLeft;
        const oy = r.top + r.height / 2 - modalTop;
        originStyle = `${ox}px ${oy}px`;
      }
    }
  });

  function closeModal(callback?: () => void) {
    if (isClosing) return;
    isClosing = true;
    setTimeout(() => {
      isClosing = false;
      open = false;
      if (callback) callback();
    }, 430);
  }

  async function refreshStatus() {
    try {
      const statuses = await invoke<
        { id: string; installed: boolean; path: string; version: string }[]
      >('check_all_tools');

      tools = tools.map((tool) => {
        const found = statuses.find((s) => s.id === tool.id);
        if (!found) return tool;
        return {
          ...tool,
          path: found.path,
          version: found.version,
          status: found.installed ? 'ready' : 'missing',
          progress: found.installed ? 100 : 0
        };
      });
    } catch (e) {
      statusMsg = `${t('tools.control_error')}: ${String(e)}`;
    }
  }

  async function updateYtdlp() {
    if (isUpdatingYtdlp) return;
    isUpdatingYtdlp = true;
    showStatus(t('tools.updating_msg'), false);
    try {
      const res = await invoke<string>('update_ytdlp');
      showStatus(res || t('tools.updated_msg'));
      await refreshStatus();
    } catch (e) {
      showStatus(`${t('tools.update_error')}: ${String(e)}`);
    } finally {
      isUpdatingYtdlp = false;
    }
  }

  async function openBinFolder() {
    const firstWithPath = tools.find((tool) => tool.path && tool.path.trim().length > 0);
    if (!firstWithPath) return;
    const folder = firstWithPath.path.replace(/\\[^\\]+$/, '');
    if (folder) {
      await invoke('open_folder_in_explorer', { path: folder });
    }
  }

  function toggleAria2c() {
    tools = tools.map((tool) =>
      tool.id === 'aria2c' ? { ...tool, enabled: !tool.enabled } : tool
    );
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" class:closing={isClosing} onclick={() => closeModal()}>
    <div
      class="modal"
      class:closing={isClosing}
      style="transform-origin: {originStyle};"
      onclick={(e) => e.stopPropagation()}
    >
      <div class="modal-header">
        <div class="header-left">
          <Wrench size={16} color="#00aeec" />
          <span class="modal-title">{t('tools.title')}</span>
        </div>

        <div class="header-actions">
          <button
            type="button"
            class="hdr-btn"
            onclick={updateYtdlp}
            disabled={isUpdatingYtdlp}
            title={t('tools.update_tip')}
          >
            {#if isUpdatingYtdlp}
              <Loader2 size={14} class="spin" />
              <span>{t('tools.updating_btn')}</span>
            {:else}
              <RefreshCw size={14} />
              <span>{t('tools.update_btn')}</span>
            {/if}
          </button>

          <button
            type="button"
            class="hdr-btn"
            onclick={openBinFolder}
            title={t('tools.bin_tip')}
          >
            <FolderOpen size={14} />
            <span>{t('tools.bin_btn')}</span>
          </button>

          <button class="close-btn" onclick={() => closeModal()} title={t('titlebar.close')}>
            <X size={16} />
          </button>
        </div>
      </div>

      {#if statusMsg}
        <div class="status-banner">{statusMsg}</div>
      {/if}

      <div class="tools-list">
        {#each tools as tool (tool.id)}
          <div class="tool-card">
            <div class="tool-info">
              <div class="tool-top">
                <span class="tool-name">{tool.name}</span>
                {#if tool.badge}
                  <span class="badge">{t(`tools.badge.${tool.badge.toLowerCase()}`)}</span>
                {/if}
                <span class="version">{tool.version}</span>
              </div>
              <div class="tool-role">{t(`tools.role.${tool.id}`)}</div>

              {#if tool.path}
                <div class="tool-path" title={tool.path}>{tool.path}</div>
              {/if}
            </div>

            <div class="tool-right">
              {#if tool.id === 'aria2c' && tool.status === 'ready'}
                <label class="aria-toggle" title={t('tools.aria_tip')}>
                  <input
                    type="checkbox"
                    checked={tool.enabled ?? false}
                    onchange={toggleAria2c}
                  />
                  <span>{t('tools.active')}</span>
                </label>
              {/if}

              {#if tool.status === 'ready'}
                <span class="state-pill ready">
                  <CheckCircle2 size={13} />
                  <span>{t('tools.ready')}</span>
                </span>
              {:else}
                <span class="state-pill missing">
                  <AlertTriangle size={13} />
                  <span>{t('tools.missing')}</span>
                </span>
              {/if}
            </div>
          </div>
        {/each}
      </div>

      <div class="modal-footer">
        <button
          type="button"
          class="setup-btn"
          onclick={() => closeModal(onOpenSetup)}
        >
          <Download size={14} />
          <span>{t('tools.repair_btn')}</span>
        </button>

        <button type="button" class="done-btn" onclick={() => closeModal()}>
          {t('titlebar.close')}
        </button>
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
    z-index: 210;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing {
    animation: gifFadeOut 0.45s ease forwards;
  }

  .modal {
    width: 680px;
    max-width: 95vw;
    height: 620px;
    max-height: 95vh;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.75);
    color: #f4f4f5;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    will-change: transform, opacity;
    animation: gifScaleIn 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }
  .modal.closing {
    animation: gifScaleOut 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }

  @keyframes gifFadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes gifFadeOut {
    from { opacity: 1; }
    to { opacity: 0; }
  }
  @keyframes gifScaleIn {
    0% {
      opacity: 0;
      transform: scale(0.15);
    }
    100% {
      opacity: 1;
      transform: scale(1);
    }
  }
  @keyframes gifScaleOut {
    0% {
      opacity: 1;
      transform: scale(1);
    }
    100% {
      opacity: 0;
      transform: scale(0.15);
    }
  }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: #18181b;
    border-bottom: 1px solid #27272a;
  }
  .header-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .modal-title {
    font-size: 14px;
    font-weight: 600;
    color: #f4f4f5;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .hdr-btn {
    height: 28px;
    padding: 0 10px;
    border: 1px solid #2e2e33;
    background: #1c1c1f;
    color: #d4d4d8;
    border-radius: 5px;
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .hdr-btn:hover:not(:disabled) {
    border-color: rgba(56, 189, 248, 0.45);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .hdr-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .close-btn {
    background: none;
    border: none;
    color: #a1a1aa;
    cursor: pointer;
    display: flex;
    padding: 4px;
    border-radius: 4px;
    transition: all 0.12s;
  }
  .close-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }

  .status-banner {
    background: rgba(56, 189, 248, 0.12);
    border-bottom: 1px solid rgba(56, 189, 248, 0.25);
    color: #7dd3fc;
    font-size: 12px;
    padding: 7px 16px;
  }

  .tools-list {
    flex: 1;
    overflow-y: auto;
    padding: 10px 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color-scheme: dark;
  }
  .tool-card {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 8px 12px;
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 7px;
    transition: border-color 0.15s;
  }
  .tool-card:hover {
    border-color: #3f3f46;
  }
  .tool-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .tool-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tool-name {
    font-size: 13px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .badge {
    font-size: 10px;
    font-weight: 600;
    background: rgba(56, 189, 248, 0.14);
    border: 1px solid rgba(56, 189, 248, 0.25);
    color: var(--primary-blue, #38bdf8);
    padding: 1px 6px;
    border-radius: 4px;
  }
  .version {
    font-size: 11.5px;
    color: #a1a1aa;
  }
  .tool-role {
    font-size: 12px;
    color: #d4d4d8;
  }
  .tool-path {
    font-size: 11px;
    color: #71717a;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tool-right {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-shrink: 0;
  }
  .aria-toggle {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: #d4d4d8;
    cursor: pointer;
  }
  .aria-toggle input {
    accent-color: var(--primary-blue, #38bdf8);
    color-scheme: dark;
    cursor: pointer;
  }
  .state-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
    font-weight: 500;
    padding: 3px 8px;
    border-radius: 99px;
  }
  .state-pill.ready {
    background: rgba(16, 185, 129, 0.14);
    border: 1px solid rgba(52, 211, 153, 0.28);
    color: #34d399;
  }
  .state-pill.missing {
    background: rgba(239, 68, 68, 0.14);
    border: 1px solid rgba(248, 113, 113, 0.28);
    color: #f87171;
  }

  .modal-footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 16px;
    border-top: 1px solid #27272a;
    background: #18181b;
  }
  .setup-btn {
    height: 32px;
    padding: 0 12px;
    border: 1px solid rgba(56, 189, 248, 0.28);
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    border-radius: 5px;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    transition: background 0.12s;
  }
  .setup-btn:hover {
    background: rgba(56, 189, 248, 0.24);
  }
  .done-btn {
    height: 32px;
    padding: 0 16px;
    border: none;
    background: #0284c7;
    color: #ffffff;
    border-radius: 5px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .done-btn:hover {
    background: #0369a1;
  }
</style>

