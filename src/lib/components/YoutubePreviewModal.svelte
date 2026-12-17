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
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 250;
  }
  .modal {
    width: 680px;
    max-width: 92vw;
    background: #ffffff;
    border-radius: 10px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.3);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    user-select: none;
  }
  .modal.dragging .player-box iframe {
    pointer-events: none;
  }
  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 14px;
    border-bottom: 1px solid #f0f0f0;
    cursor: grab;
    background: #fafafa;
  }
  .modal-header:active {
    cursor: grabbing;
  }
  .modal-title {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 600;
    color: #18191c;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .header-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }
  .icon-btn {
    width: 28px;
    height: 28px;
    border: 1px solid #e5e7eb;
    background: #ffffff;
    color: #4b5563;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .icon-btn:hover {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
  }
  .icon-btn.close:hover {
    background: #fee2e2;
    border-color: #fecaca;
    color: #dc2626;
  }
  .player-box {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: #000000;
  }
  .player-box iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: none;
  }
</style>
