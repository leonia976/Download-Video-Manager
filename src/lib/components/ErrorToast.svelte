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
    background: #18181b;
    border: 1px solid #27272a;
    border-radius: 8px;
    padding: 14px 16px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.7);
    display: flex;
    gap: 12px;
    z-index: 100;
    color: #f4f4f5;
  }
  .badge {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: rgba(239, 68, 68, 0.16);
    border: 1px solid rgba(248, 113, 113, 0.35);
    color: #f87171;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    margin-top: 1px;
  }
  .content {
    flex: 1;
    overflow: hidden;
  }
  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
    font-size: 14px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .close-btn {
    background: none;
    border: none;
    cursor: pointer;
    color: #a1a1aa;
    display: flex;
    padding: 4px;
    border-radius: 4px;
    transition: all 0.12s;
  }
  .close-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }
  .stack {
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 11.5px;
    color: #a1a1aa;
    white-space: pre-wrap;
    line-height: 1.45;
  }
</style>

