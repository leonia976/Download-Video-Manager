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
  function isNightlyEnabled(): boolean {
    try {
      const raw = localStorage.getItem('dvm_settings');
      return raw ? JSON.parse(raw).ytdlp_nightly === true : false;
    } catch {
      return false;
    }
  }
  async function updateYtdlp() {
    if (isUpdatingYtdlp) return;
    isUpdatingYtdlp = true;
    showStatus(t('tools.updating_msg'), false);
    try {
      const res = await invoke<string>('update_ytdlp', { nightly: isNightlyEnabled() });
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

         <!-- <button class="close-btn" onclick={() => closeModal()} title={t('titlebar.close')}>
            <X size={16} />
          </button> -->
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
  @import '$lib/styles/ToolsPage.css';
</style>

