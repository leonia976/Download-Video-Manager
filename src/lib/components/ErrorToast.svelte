<script lang="ts">
  import { X } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    visible = $bindable(true),
    title = '',
    details = ''
  }: {
    visible?: boolean;
    title?: string;
    details?: string;
  } = $props();

  let displayTitle = $derived(title || t('toast.error_title'));
  let displayDetails = $derived(details || t('toast.error_default'));
</script>

{#if visible}
  <div class="toast">
    <div class="badge"><X size={13} strokeWidth={2.5} /></div>
    <div class="content">
      <div class="header">
        <strong>{displayTitle}</strong>
        <button class="close-btn" onclick={() => (visible = false)} title={t('about.close')}>
          <X size={15} />
        </button>
      </div>
      <pre class="stack">{displayDetails}</pre>
    </div>
  </div>
{/if}

<style>
  .toast {
    position: fixed;
    bottom: 16px;
    right: 16px;
    width: 380px;
    background: #fff;
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 14px 16px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.12);
    display: flex;
    gap: 12px;
    z-index: 100;
  }
  .badge {
    width: 22px; height: 22px; border-radius: 50%;
    background: #ef4444; color: white;
    display: flex; align-items: center; justify-content: center;
    flex-shrink: 0; margin-top: 1px;
  }
  .content { flex: 1; overflow: hidden; }
  .header {
    display: flex; justify-content: space-between;
    align-items: center; margin-bottom: 6px; font-size: 14px;
  }
  .close-btn {
    background: none; border: none; cursor: pointer;
    color: #9ca3af; display: flex;
  }
  .close-btn:hover { color: #4b5563; }
  .stack {
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 11.5px; color: #6b7280; white-space: pre-wrap; line-height: 1.45;
  }
</style>
