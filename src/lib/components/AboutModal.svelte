<script lang="ts">
  import { X } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '$lib/i18n.svelte';

  let { open = $bindable(false) }: { open: boolean } = $props();

  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let creatorName = $state('AL');

  const supportedSitesUrl = `${'https'}://${'github'}.${'com'}/yt-dlp/yt-dlp/blob/master/supportedsites.md`;
  const generalOptionsUrl = `${'https'}://${'github'}.${'com'}/yt-dlp/yt-dlp/blob/master/README.md#general-options`;

  $effect(() => {
    if (open) {
      isClosing = false;

      try {
        const raw = localStorage.getItem('dvm_settings');
        if (raw) {
          const parsed = JSON.parse(raw);
          if (typeof parsed.creator_name === 'string' && parsed.creator_name.trim()) {
            creatorName = parsed.creator_name.trim();
          }
        }
      } catch {}

      const btn = document.getElementById('nav-btn-info');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(440, window.innerWidth * 0.92);
        const modalH = 440;
        const modalLeft = (window.innerWidth - modalW) / 2;
        const modalTop = (window.innerHeight - modalH) / 2;
        const ox = r.left + r.width / 2 - modalLeft;
        const oy = r.top + r.height / 2 - modalTop;
        originStyle = `${ox}px ${oy}px`;
      }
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
   <!--   <button class="close-btn" onclick={closeModal} title={t('about.close')}>
        <X size={18} />
      </button> -->

      <div class="hero">
        <div class="logo-box">
          <svg width="56" height="40" viewBox="0 0 28 20" fill="none" aria-hidden="true">
            <rect width="28" height="20" rx="5" fill="#00aeec" />
            <path d="M11 5.5L18.5 10L11 14.5V5.5Z" fill="#FFFFFF" />
            <path d="M21 11.5V15.5H23.5L20 18.8L16.5 15.5H19V11.5H21Z" fill="#FFFFFF" />
          </svg>
        </div>
        <h3 class="app-name">Download Video Manager</h3>
        <p class="subtitle">
          {t('about.subtitle')}
        </p>
      </div>

      <div class="info-list">
        <div class="info-row">
          <span class="row-label">{t('about.created_by')}</span>
          <span class="row-value">{creatorName}</span>
        </div>

        <div class="info-row">
          <span class="row-label">{t('about.version')}</span>
          <span class="row-value">v1.5.0</span>
        </div>

        <div class="info-row">
          <span class="row-label">{t('about.engine')}</span>
          <span class="row-value">yt-dlp + FFmpeg</span>
        </div>

        <div class="info-row">
          <span class="row-label">{t('about.framework')}</span>
          <span class="row-value">Tauri v2 + Svelte 5</span>
        </div>

        <div class="info-row">
          <span class="row-label">{t('about.supported_sites')}</span>
          <button
            type="button"
            class="link-btn"
            onclick={() => openUrl(supportedSitesUrl)}
          >
            {t('about.complete_list')}
          </button>
        </div>

        <div class="info-row">
          <span class="row-label">{t('about.options')}</span>
          <button
            type="button"
            class="link-btn"
            onclick={() => openUrl(generalOptionsUrl)}
          >
            {t('about.ytdlp_options')}
          </button>
        </div>
      </div>

      <div class="footer-note">
        <div>{t('about.footer_personal')}</div>
        <div>{t('about.footer_license')}</div>
      </div>
    </div>
  </div>
{/if}
<style>
  @import '$lib/styles/AboutModal.css';
</style>
