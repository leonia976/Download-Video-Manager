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
  @import '$lib/styles/ErrorToast.css';
</style>

