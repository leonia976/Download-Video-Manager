<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { X, Radar, Play, Square, Download, Copy, Check, Trash2 } from '@lucide/svelte';

  export interface StreamVariant {
    label: string;
    url: string;
  }

  export interface SniffedStream {
    id: string;
    url: string;
    streamType: string;
    referer: string;
    title: string;
    isMaster?: boolean;
    variants?: StreamVariant[];
  }

  let {
    open = $bindable(false),
    onDownloadStream
  }: {
    open: boolean;
    onDownloadStream: (stream: SniffedStream) => void;
  } = $props();

  let targetUrl = $state('');
  let isSniffing = $state(false);
  let errorMsg = $state('');
  let streams = $state<SniffedStream[]>([]);
  let copiedId = $state<string | null>(null);

  let isClosing = $state(false);
  let originStyle = $state('0px 100%');

  $effect(() => {
    if (open) {
      isClosing = false;
      const btn = document.getElementById('nav-btn-sniffer');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(680, window.innerWidth * 0.94);
        const modalH = Math.min(500, window.innerHeight * 0.88);
        const modalLeft = (window.innerWidth - modalW) / 2;
        const modalTop = (window.innerHeight - modalH) / 2;
        originStyle = `${r.left + r.width / 2 - modalLeft}px ${r.top + r.height / 2 - modalTop}px`;
      }
    }
  });

  onMount(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      unlisten = await listen<{
        url: string;
        stream_type: string;
        referer: string;
        title: string;
        is_master: boolean;
        variants: StreamVariant[];
      }>('sniffed-stream', (event) => {
        const p = event.payload;
        if (streams.some((s) => s.url === p.url)) return;

        // Ignora sub-playlist se abbiamo già catturato il Master che le contiene
        if (!p.is_master && streams.some((s) => s.variants?.some((v) => v.url === p.url))) {
          return;
        }

        const newItem: SniffedStream = {
          id: `${Date.now()}-${Math.random()}`,
          url: p.url,
          streamType: p.stream_type,
          referer: p.referer,
          title: p.title,
          isMaster: p.is_master,
          variants: p.variants || []
        };

        // Se arriva il Master dopo una sub-playlist, rimuove i duplicati inferiori
        let filtered = streams;
        if (p.is_master && p.variants.length > 0) {
          const variantUrls = new Set(p.variants.map((v) => v.url));
          filtered = streams.filter((s) => !variantUrls.has(s.url));
        }

        // Posiziona sempre i flussi Master in cima alla lista
        streams = p.is_master ? [newItem, ...filtered] : [...filtered, newItem];
      });
    })();

    return () => {
      if (unlisten) unlisten();
      invoke('stop_web_sniffer').catch(() => {});
    };
  });

  async function toggleSniffer() {
    errorMsg = '';
    if (isSniffing) {
      await invoke('stop_web_sniffer').catch(() => {});
      isSniffing = false;
      return;
    }

    const clean = targetUrl.trim();
    if (!clean) return;
    const normalized = clean.startsWith('http') ? clean : `https://${clean}`;

    try {
      isSniffing = true;
      await invoke('start_web_sniffer', { targetUrl: normalized });
    } catch (e) {
      isSniffing = false;
      errorMsg = String(e);
    }
  }

  async function closeModal() {
    if (isClosing) return;
    isClosing = true;
    if (isSniffing) {
      await invoke('stop_web_sniffer').catch(() => {});
      isSniffing = false;
    }
    setTimeout(() => {
      isClosing = false;
      open = false;
    }, 430);
  }

  async function copyUrl(url: string, id: string) {
    await navigator.clipboard.writeText(url);
    copiedId = id;
    setTimeout(() => (copiedId = null), 1500);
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
          <Radar size={16} color="#00aeec" />
          <span>Sniffer Web Streams (HLS/DASH/MP4)</span>
          {#if isSniffing}
            <span class="live-badge">Listening...</span>
          {/if}
        </div>
        <button class="close-btn" onclick={closeModal} title="Close">
          <X size={16} />
        </button>
      </div>

       <div class="bar-row">
        <div class="url-box">
          <input
            type="text"
            bind:value={targetUrl}
            placeholder="Paste the URL of the webpage to be analyzed (eX. https://...)"
            onkeydown={(e) => e.key === 'Enter' && toggleSniffer()}
          />
          {#if targetUrl}
            <button
              type="button"
              class="clear-x"
              onclick={() => (targetUrl = '')}
              title="Clear URL"
            >
              <X size={13} />
            </button>
          {/if}
        </div>
        <button
          type="button"
          class="scan-btn"
          class:stop={isSniffing}
          onclick={toggleSniffer}
        >
          {#if isSniffing}
            <Square size={13} />
            <span>Stop</span>
          {:else}
            <Play size={13} />
            <span>Start Sniffer</span>
          {/if}
        </button>
        {#if streams.length > 0}
          <button
            type="button"
            class="clear-btn"
            onclick={() => (streams = [])}
            title="Clear list"
          >
            <Trash2 size={14} />
          </button>
        {/if}
      </div>


      {#if errorMsg}
        <div class="err-banner">{errorMsg}</div>
      {/if}

      <div class="streams-list">
        {#if streams.length === 0}
          <div class="empty">
            {isSniffing
              ? 'Analyzing the page in the background... Please wait a few seconds for the player to start the stream.'
              : 'Enter the URL of a page containing an embedded video and press Start Sniffer.'}
          </div>
        {:else}
          {#each streams as s (s.id)}
            <div class="stream-card" class:master-card={s.isMaster}>
              <div class="stream-info">
                <div class="stream-top">
                  <span class="type-badge" class:master={s.isMaster}>{s.streamType}</span>
                  <span class="stream-title" title={s.title}>{s.title}</span>
                </div>
                <div class="stream-url" title={s.url}>{s.url}</div>

                {#if s.variants && s.variants.length > 0}
                  <div class="variants-row">
                    {#each s.variants as v}
                      <button
                        type="button"
                        class="res-pill"
                        title="Download to {v.label}"
                        onclick={() => {
                          onDownloadStream({
                            ...s,
                            url: v.url,
                            streamType: `${s.streamType} (${v.label})`
                          });
                          closeModal();
                        }}
                      >
                        <Download size={11} />
                        <span>{v.label}</span>
                      </button>
                    {/each}
                  </div>
                {/if}
              </div>

              <div class="stream-actions">
                <button
                  type="button"
                  class="act-btn"
                  onclick={() => copyUrl(s.url, s.id)}
                  title="Copy direct URL"
                >
                  {#if copiedId === s.id}
                    <Check size={14} color="#10b981" />
                  {:else}
                    <Copy size={14} />
                  {/if}
                </button>
                <button
                  type="button"
                  class="dl-btn"
                  onclick={() => {
                    onDownloadStream(s);
                    closeModal();
                  }}
                >
                  <Download size={14} />
                  <span>{s.isMaster ? 'Auto (Max)' : 'Download'}</span>
                </button>
              </div>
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
    background: rgba(0, 0, 0, 0.04);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 215;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing {
    animation: gifFadeOut 0.45s ease forwards;
  }

  .modal {
    width: 680px;
    max-width: 94vw;
    height: 500px;
    max-height: 88vh;
    background: #ffffff;
    border: 1px solid #eef0f4;
    border-radius: 8px;
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.1);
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
    0% { opacity: 0; transform: scale(0.15); }
    100% { opacity: 1; transform: scale(1); }
  }
  @keyframes gifScaleOut {
    0% { opacity: 1; transform: scale(1); }
    100% { opacity: 0; transform: scale(0.15); }
  }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #f0f0f0;
  }
  .title-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    color: #18191c;
  }
  .live-badge {
    font-size: 11px;
    font-weight: 500;
    background: #ecfdf5;
    color: #059669;
    padding: 2px 8px;
    border-radius: 99px;
  }
  .close-btn {
    background: none;
    border: none;
    color: #6b7280;
    cursor: pointer;
    display: flex;
    padding: 4px;
    border-radius: 4px;
  }
  .close-btn:hover {
    background: #f3f4f6;
    color: #18191c;
  }

  .bar-row {
    display: flex;
    gap: 8px;
    padding: 12px 16px;
    border-bottom: 1px solid #f5f5f5;
    background: #fafafa;
  }
  .url-box {
    flex: 1;
    min-width: 0;
    height: 34px;
    border: 1px solid #d1d5db;
    border-radius: 5px;
    padding: 0 8px 0 10px;
    background: #ffffff;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .url-box:focus-within {
    border-color: var(--primary-blue);
  }
  .url-box input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    font-size: 12.5px;
    background: transparent;
  }
  .clear-x {
    background: none;
    border: none;
    color: #9ca3af;
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .clear-x:hover {
    color: #dc2626;
    background: #fee2e2;
  }

  .scan-btn {
    height: 32px;
    padding: 0 14px;
    border: none;
    border-radius: 5px;
    background: var(--primary-blue);
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    flex-shrink: 0;
  }
  .scan-btn.stop {
    background: #ef4444;
  }
  .clear-btn {
    width: 32px;
    height: 32px;
    border: 1px solid #dcdfe6;
    background: #ffffff;
    color: #6b7280;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .clear-btn:hover {
    color: #dc2626;
    border-color: #fca5a5;
  }

  .err-banner {
    background: #fef2f2;
    color: #dc2626;
    font-size: 12px;
    padding: 7px 16px;
    border-bottom: 1px solid #fecaca;
  }

  .streams-list {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .empty {
    margin: auto;
    text-align: center;
    font-size: 13px;
    color: #9ca3af;
    max-width: 420px;
    line-height: 1.5;
  }
  .stream-card {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #f9fafb;
    border: 1px solid #eef0f4;
    border-radius: 7px;
  }
  .stream-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .stream-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .type-badge {
    font-size: 10.5px;
    font-weight: 600;
    background: #e0f5fe;
    color: var(--primary-blue);
    padding: 2px 7px;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .stream-title {
    font-size: 12.5px;
    font-weight: 500;
    color: #18191c;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .stream-url {
    font-family: Consolas, monospace;
    font-size: 11px;
    color: #6b7280;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .stream-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }
  .act-btn {
    width: 30px;
    height: 30px;
    border: 1px solid #dcdfe6;
    background: #ffffff;
    color: #4b5563;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }
  .act-btn:hover {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
  }
  .dl-btn {
    height: 30px;
    padding: 0 12px;
    border: none;
    border-radius: 5px;
    background: var(--primary-blue);
    color: #ffffff;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
  }
  .dl-btn:hover {
    background: #009cd6;
  }
</style>
