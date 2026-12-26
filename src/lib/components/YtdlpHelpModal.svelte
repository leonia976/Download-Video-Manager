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
        <!-- <span>{t('help.title')}</span> -->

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

     <!--   <button class="close-btn" onclick={closeModal} title={t('about.close')}>
          <X size={16} />
        </button> -->
      </div>

      <pre class="console">{#if matchedLines.length === 0}{t('help.no_matches')}{:else}{#each matchedLines as line, i}{#each splitHighlight(line, filter) as part}{#if part.match}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}{#if i < matchedLines.length - 1}{'\n'}{/if}{/each}{/if}</pre>
    </div>
  </div>
{/if}
<style>
  @import '$lib/styles/YtdlpHelpModal.css';
</style>

