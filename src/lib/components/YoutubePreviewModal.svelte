<script lang="ts">
  import { X, ExternalLink, GripHorizontal } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '$lib/i18n.svelte';

  let {
    videoId = $bindable<string | null>(null),
    title = '',
    url = ''
  }: {
    videoId: string | null;
    title?: string;
    url?: string;
  } = $props();

  let offsetX = $state(0);
  let offsetY = $state(0);
  let isDragging = $state(false);
  let dragStartX = 0;
  let dragStartY = 0;

  let embedSrc = $derived(
    videoId ? `${'https'}://${'www'}.${'youtube-nocookie'}.${'com'}/embed/${videoId}?autoplay=1` : ''
  );

  $effect(() => {
    if (videoId) {
      offsetX = 0;
      offsetY = 0;
    }
  });

  function closeModal() {
    videoId = null;
  }

  function startDrag(e: PointerEvent) {
    if ((e.target as HTMLElement).closest('button')) return;
    isDragging = true;
    dragStartX = e.clientX - offsetX;
    dragStartY = e.clientY - dragStartY;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function onDrag(e: PointerEvent) {
    if (!isDragging) return;
    offsetX = e.clientX - dragStartX;
    offsetY = e.clientY - dragStartY;
  }

  function stopDrag(e: PointerEvent) {
    if (!isDragging) return;
    isDragging = false;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {}
  }
</script>

{#if videoId}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" onclick={closeModal}>
    <div
      class="modal"
      class:dragging={isDragging}
      style="transform: translate({offsetX}px, {offsetY}px);"
      onclick={(e) => e.stopPropagation()}
    >
      <div
        class="modal-header"
        onpointerdown={startDrag}
        onpointermove={onDrag}
        onpointerup={stopDrag}
        title={t('preview.drag')}
      >
        <GripHorizontal size={15} color="#9ca3af" style="flex-shrink: 0;" />
        <span class="modal-title" {title}>{title || t('preview.title')}</span>
        <div class="header-actions">
          {#if url}
            <button class="icon-btn" onclick={() => openUrl(url)} title={t('preview.open_yt')}>
              <ExternalLink size={15} />
            </button>
          {/if}
          <button class="icon-btn close" onclick={closeModal} title={t('preview.close')}>
            <X size={16} />
          </button>
        </div>
      </div>

      <div class="player-box">
        <iframe
          src={embedSrc}
          title={title || 'YouTube Player'}
          frameborder="0"
          referrerpolicy="strict-origin-when-cross-origin"
          allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
          allowfullscreen
        ></iframe>
      </div>
    </div>
  </div>
{/if}
<style>
  @import '$lib/styles/YoutubePreviewModal.css';
</style>

