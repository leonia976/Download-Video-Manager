<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { X, Radar, Play, Square, Download, Copy, Check, Trash2 } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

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
  let isValidTargetUrl = $derived.by(() => {
    const clean = targetUrl.trim();
    if (!clean || /\s/.test(clean) || !clean.includes('.')) return false;
    try {
      const normalized = /^https?:\/\//i.test(clean) ? clean : `https://${clean}`;
      const u = new URL(normalized);
      return (u.protocol === 'http:' || u.protocol === 'https:') && u.hostname.includes('.');
    } catch {
      return false;
    }
  });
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

        let filtered = streams;
        if (p.is_master && p.variants.length > 0) {
          const variantUrls = new Set(p.variants.map((v) => v.url));
          filtered = streams.filter((s) => !variantUrls.has(s.url));
        }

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

    if (/\s/.test(clean) || !clean.includes('.')) {
      errorMsg = t('sniffer.invalid_url');
      return;
    }

    const normalized = /^https?:\/\//i.test(clean) ? clean : `https://${clean}`;

    try {
      const parsed = new URL(normalized);
      if ((parsed.protocol !== 'http:' && parsed.protocol !== 'https:') || !parsed.hostname.includes('.')) {
        errorMsg = t('sniffer.invalid_url');
        return;
      }
      isSniffing = true;
      await invoke('start_web_sniffer', { targetUrl: parsed.href });
    } catch {
      isSniffing = false;
      errorMsg = t('sniffer.invalid_url');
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
    <div class="backdrop" class:closing={isClosing}>

    <div
      class="modal"
      class:closing={isClosing}
      style="transform-origin: {originStyle};"
      onclick={(e) => e.stopPropagation()}
    >
      <div class="modal-header">
        <div class="title-wrap">
          <Radar size={16} color="#00aeec" />
          <span>{t('sniffer.title')}</span>
          {#if isSniffing}
            <span class="live-badge">{t('sniffer.listening')}</span>
          {/if}
        </div>
        <button class="close-btn" onclick={closeModal} title={t('about.close')}>
          <X size={16} />
        </button>
      </div>
      <div class="bar-row">
        <div class="url-box">
          <input
            type="text"
            bind:value={targetUrl}
            placeholder={t('sniffer.placeholder')}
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
            <span>{t('sniffer.stop')}</span>
          {:else}
            <Play size={13} />
            <span>{t('sniffer.start')}</span>
          {/if}
        </button>
        {#if streams.length > 0}
          <button
            type="button"
            class="clear-btn"
            onclick={() => (streams = [])}
            title={t('search.clear')}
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
              ? t('sniffer.empty_listening')
              : t('sniffer.empty_idle')}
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
                        title="{t('card.download')} {v.label}"
                        onclick={() => {
                          onDownloadStream({
                            ...s,
                            url: v.url,
                            streamType: `${s.streamType} (${v.label})`
                          });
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
                  title={t('sniffer.copy_url')}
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
                  }}
                >
                  <Download size={14} />
                  <span>{s.isMaster ? t('sniffer.auto_max') : t('card.download')}</span>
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
    background: rgba(0, 0, 0, 0.72);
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
    background: #18181b;
    border-bottom: 1px solid #27272a;
  }
  .title-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .live-badge {
    font-size: 11px;
    font-weight: 500;
    background: rgba(16, 185, 129, 0.14);
    border: 1px solid rgba(52, 211, 153, 0.28);
    color: #34d399;
    padding: 2px 8px;
    border-radius: 99px;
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

  .bar-row {
    display: flex;
    gap: 8px;
    padding: 12px 16px;
    border-bottom: 1px solid #27272a;
    background: #111113;
  }
  .url-box {
    flex: 1;
    min-width: 0;
    height: 34px;
    border: 1px solid #27272a;
    border-radius: 5px;
    padding: 0 8px 0 10px;
    background: #1c1c1f;
    display: flex;
    align-items: center;
    gap: 6px;
    transition: border-color 0.15s;
  }
  .url-box:focus-within {
    border-color: var(--primary-blue, #38bdf8);
  }
  .url-box input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    font-size: 12.5px;
    background: transparent;
    color: #f4f4f5;
  }
  .url-box input::placeholder {
    color: #71717a;
  }
  .clear-x {
    background: none;
    border: none;
    color: #71717a;
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .clear-x:hover {
    color: #f87171;
    background: rgba(239, 68, 68, 0.14);
  }

  .scan-btn {
    height: 32px;
    padding: 0 14px;
    border: none;
    border-radius: 5px;
    background: #0284c7;
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s;
  }
  .scan-btn:hover {
    background: #0369a1;
  }
  .scan-btn.stop {
    background: #dc2626;
  }
  .scan-btn.stop:hover {
    background: #b91c1c;
  }
  .clear-btn {
    width: 32px;
    height: 32px;
    border: 1px solid #27272a;
    background: #1c1c1f;
    color: #a1a1aa;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .clear-btn:hover {
    color: #f87171;
    border-color: rgba(248, 113, 113, 0.4);
    background: rgba(239, 68, 68, 0.12);
  }

  .err-banner {
    background: rgba(239, 68, 68, 0.12);
    color: #fca5a5;
    font-size: 12px;
    padding: 7px 16px;
    border-bottom: 1px solid rgba(248, 113, 113, 0.28);
  }

  .streams-list {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    color-scheme: dark;
  }
  .empty {
    margin: auto;
    text-align: center;
    font-size: 13px;
    color: #71717a;
    max-width: 420px;
    line-height: 1.5;
  }
  .stream-card {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 7px;
    transition: border-color 0.15s;
  }
  .stream-card:hover {
    border-color: #3f3f46;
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
    background: rgba(56, 189, 248, 0.14);
    border: 1px solid rgba(56, 189, 248, 0.25);
    color: var(--primary-blue, #38bdf8);
    padding: 2px 7px;
    border-radius: 4px;
    flex-shrink: 0;
  }
  .stream-title {
    font-size: 12.5px;
    font-weight: 500;
    color: #f4f4f5;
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
    color: #a1a1aa;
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
    border: 1px solid #2e2e33;
    background: #141416;
    color: #a1a1aa;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.12s;
  }
  .act-btn:hover {
    border-color: rgba(56, 189, 248, 0.45);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .dl-btn {
    height: 30px;
    padding: 0 12px;
    border: none;
    border-radius: 5px;
    background: #0284c7;
    color: #ffffff;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    transition: background 0.12s;
  }
  .dl-btn:hover {
    background: #0369a1;
  }
</style>

