<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { X, Search } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let { open = $bindable(false) }: { open: boolean } = $props();
  let helpText = $state('Loading yt-dlp --help...');
  let hasLoaded = $state(false);
  let filter = $state('');
  let searchInput = $state<HTMLInputElement | null>(null);
  let isClosing = $state(false);
  let originStyle = $state('0px 100%');

  $effect(() => {
    if (open) {
      isClosing = false;
      const btn = document.getElementById('nav-btn-help');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(920, window.innerWidth * 0.95);
        const modalH = window.innerHeight * 0.86;
        const modalLeft = (window.innerWidth - modalW) / 2;
        const modalTop = (window.innerHeight - modalH) / 2;
        const ox = r.left + r.width / 2 - modalLeft;
        const oy = r.top + r.height / 2 - modalTop;
        originStyle = `${ox}px ${oy}px`;
      }

      if (!hasLoaded) {
        helpText = t('help.loading');
        invoke<string>('get_ytdlp_help')
          .then((res) => {
            helpText = res.trim() ? res : t('help.empty_output');
            hasLoaded = true;
          })
          .catch((err) => {
            helpText = `Error: ${err}`;
          });
      }
      setTimeout(() => searchInput?.focus(), 80);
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

  let matchedLines = $derived(
    !filter.trim()
      ? helpText.split('\n')
      : helpText
          .split('\n')
          .filter((line) => line.toLowerCase().includes(filter.toLowerCase()))
  );

  function splitHighlight(line: string, query: string) {
    const q = query.trim();
    if (!q) return [{ text: line, match: false }];
    const escaped = q.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const parts = line.split(new RegExp(`(${escaped})`, 'gi'));
    return parts.map((part) => ({
      text: part,
      match: part.toLowerCase() === q.toLowerCase()
    }));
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
      <div class="header">
        <span>{t('help.title')}</span>

        <div class="search">
          <Search size={13} color="#9ca3af" />
          <input
            bind:this={searchInput}
            type="text"
            bind:value={filter}
            placeholder={t('help.search_placeholder')}
          />
          {#if filter}
            <span class="count">{matchedLines.length}</span>
            <button class="clear-search" onclick={() => (filter = '')} title="Clear">
              <X size={12} />
            </button>
          {/if}
        </div>

        <button class="close-btn" onclick={closeModal} title={t('about.close')}>
          <X size={16} />
        </button>
      </div>

      <pre class="console">{#if matchedLines.length === 0}{t('help.no_matches')}{:else}{#each matchedLines as line, i}{#each splitHighlight(line, filter) as part}{#if part.match}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}{#if i < matchedLines.length - 1}{'\n'}{/if}{/each}{/if}</pre>
    </div>
  </div>
{/if}



<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 260;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing {
    animation: gifFadeOut 0.45s ease forwards;
  }
  .modal {
    width: 920px;
    max-width: 95vw;
    height: 86vh;
    background: #ffffff;
    border-radius: 10px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.25);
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
    0% {
      opacity: 0;
      transform: scale(0.15);
    }
    100% {
      opacity: 1;
      transform: scale(1);
    }
  }
  @keyframes gifScaleOut {
    0% {
      opacity: 1;
      transform: scale(1);
    }
    100% {
      opacity: 0;
      transform: scale(0.15);
    }
  }

  .header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    border-bottom: 1px solid #e5e7eb;
    font-size: 14.5px;
    font-weight: 600;
  }
  .search {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 6px;
    border: 1px solid #d1d5db;
    border-radius: 5px;
    padding: 4px 8px;
    background: #ffffff;
  }
  .search:focus-within {
    border-color: var(--primary-blue);
  }
  .search input {
    border: none;
    outline: none;
    font-size: 12px;
    width: 210px;
  }
  .count {
    font-size: 11px;
    font-weight: 500;
    color: var(--primary-blue);
    background: #e0f5fe;
    padding: 1px 6px;
    border-radius: 4px;
  }
  .clear-search {
    background: none;
    border: none;
    color: #9ca3af;
    cursor: pointer;
    padding: 0;
    display: flex;
  }
  .clear-search:hover {
    color: #4b5563;
  }
  .close-btn {
    background: none;
    border: none;
    cursor: pointer;
    color: #6b7280;
    display: flex;
    padding: 4px;
    border-radius: 5px;
  }
  .close-btn:hover {
    background: #f3f4f6;
    color: #18191c;
  }
  .console {
    flex: 1;
    margin: 0;
    padding: 16px 18px;
    overflow: auto;
    font-family: ui-monospace, Consolas, monospace;
    font-size: 13.5px;
    line-height: 1.6;
    color: #1f2937;
    background: #f8fafc;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .console mark {
    background: #fef08a;
    color: #111827;
    padding: 0 2px;
    border-radius: 3px;
    font-weight: 600;
  }
</style>
