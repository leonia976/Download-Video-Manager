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
  @import '$lib/styles/SnifferModal.css';
</style>

