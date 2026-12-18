<script lang="ts">
  import { X, AlertCircle, Trash2, Copy, Check } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface ErrorLogEntry {
    id: string;
    time: string;
    context: string;
    message: string;
  }

  let {
    open = $bindable(false),
    errors = $bindable<ErrorLogEntry[]>([])
  }: {
    open: boolean;
    errors: ErrorLogEntry[];
  } = $props();

  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let copied = $state(false);

  $effect(() => {
    if (open) {
      isClosing = false;
      const btn = document.getElementById('nav-btn-errors');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(580, window.innerWidth * 0.94);
        const modalH = Math.min(440, window.innerHeight * 0.88);
        const modalLeft = (window.innerWidth - modalW) / 2;
        const modalTop = (window.innerHeight - modalH) / 2;
        originStyle = `${r.left + r.width / 2 - modalLeft}px ${r.top + r.height / 2 - modalTop}px`;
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

  async function copyAll() {
    if (errors.length === 0) return;
    const text = errors.map((e) => `[${e.time}] (${e.context}) ${e.message}`).join('\n');
    await navigator.clipboard.writeText(text);
    copied = true;
    setTimeout(() => (copied = false), 1500);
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
      <div class="modal-header">
        <div class="title-wrap">
          <AlertCircle size={16} color="#dc2626" />
          <span>{t('errlog.title')} ({errors.length})</span>
        </div>

        <div class="actions">
          <button class="hdr-btn" onclick={copyAll} disabled={errors.length === 0}>
            {#if copied}
              <Check size={14} color="#10b981" />
              <span>{t('errlog.copied')}</span>
            {:else}
              <Copy size={14} />
              <span>{t('errlog.copy')}</span>
            {/if}
          </button>

          <button class="hdr-btn danger" onclick={() => (errors = [])} disabled={errors.length === 0}>
            <Trash2 size={14} />
            <span>{t('errlog.clean')}</span>
          </button>

          <button class="close-btn" onclick={closeModal} title={t('titlebar.close')}>
            <X size={16} />
          </button>
        </div>
      </div>

      <div class="list">
        {#if errors.length === 0}
          <div class="empty">{t('errlog.empty')}</div>
        {:else}
          {#each errors as err (err.id)}
            <div class="err-card">
              <div class="err-top">
                <span class="context">{err.context}</span>
                <span class="time">{err.time}</span>
              </div>
              <div class="msg">{err.message}</div>
            </div>
          {/each}
        {/if}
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
    z-index: 215;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing { animation: gifFadeOut 0.45s ease forwards; }

  .modal {
    width: 580px;
    max-width: 94vw;
    height: 440px;
    max-height: 88vh;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    box-shadow: 0 12px 36px rgba(0, 0, 0, 0.7);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: gifScaleIn 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }
  .modal.closing { animation: gifScaleOut 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards; }

  @keyframes gifFadeIn { from { opacity: 0; } to { opacity: 1; } }
  @keyframes gifFadeOut { from { opacity: 1; } to { opacity: 0; } }
  @keyframes gifScaleIn { 0% { opacity: 0; transform: scale(0.15); } 100% { opacity: 1; transform: scale(1); } }
  @keyframes gifScaleOut { 0% { opacity: 1; transform: scale(1); } 100% { opacity: 0; transform: scale(0.15); } }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #27272a;
    background: #18181b;
  }
  .title-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .actions { display: flex; align-items: center; gap: 8px; }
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
    border-color: rgba(56, 189, 248, 0.4);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .hdr-btn.danger:hover:not(:disabled) {
    border-color: rgba(248, 113, 113, 0.4);
    color: #f87171;
    background: rgba(239, 68, 68, 0.12);
  }
  .hdr-btn:disabled { opacity: 0.4; cursor: not-allowed; }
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
  .close-btn:hover { background: #27272a; color: #f4f4f5; }

  .list {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    color-scheme: dark;
  }
  .empty { margin: auto; font-size: 13px; color: #71717a; }
  .err-card {
    background: rgba(239, 68, 68, 0.08);
    border: 1px solid rgba(248, 113, 113, 0.25);
    border-radius: 6px;
    padding: 9px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .err-top { display: flex; justify-content: space-between; font-size: 11.5px; }
  .context { font-weight: 600; color: #fca5a5; }
  .time { color: #f87171; }
  .msg { font-family: Consolas, monospace; font-size: 12px; color: #fecaca; word-break: break-word; }
</style>
