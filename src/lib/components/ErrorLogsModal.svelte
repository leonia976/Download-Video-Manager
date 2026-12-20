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
  @import '$lib/styles/ErrorLogsModal.css';
</style>
