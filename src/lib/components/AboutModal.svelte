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
      <button class="close-btn" onclick={closeModal} title={t('about.close')}>
        <X size={18} />
      </button>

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
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 220;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing {
    animation: gifFadeOut 0.45s ease forwards;
  }

  .modal {
    position: relative;
    width: 440px;
    max-width: 92vw;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 12px;
    box-shadow: 0 12px 36px rgba(0, 0, 0, 0.7);
    padding: 28px 26px 22px 26px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 18px;
    will-change: transform, opacity;
    animation: gifScaleIn 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }
  .modal.closing {
    animation: gifScaleOut 0.45s cubic-bezier(0.25, 0.1, 0.25, 1) forwards;
  }
  .modal p,
  .modal span,
  .modal .footer-note {
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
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

  .close-btn {
    position: absolute;
    top: 14px;
    right: 14px;
    background: none;
    border: none;
    color: #a1a1aa;
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
    display: flex;
    transition: all 0.12s;
  }
  .close-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }

  .hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
  }
  .logo-box {
    width: 76px;
    height: 76px;
    border-radius: 18px;
    background: rgba(56, 189, 248, 0.1);
    border: 1px solid rgba(56, 189, 248, 0.22);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 4px;
  }
  .app-name {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: #f4f4f5;
  }
  .subtitle {
    margin: 0;
    font-size: 12.5px;
    color: #a1a1aa;
    line-height: 1.5;
    max-width: 340px;
  }

  .info-list {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .info-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    background: #1c1c1f;
    border: 1px solid #27272a;
    border-radius: 8px;
    padding: 11px 16px;
    font-size: 13px;
  }
  .row-label {
    color: #a1a1aa;
    font-weight: 500;
  }
  .row-value {
    color: #f4f4f5;
    font-weight: 500;
  }
  .link-btn {
    background: none;
    border: none;
    padding: 0;
    color: var(--primary-blue, #38bdf8);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    text-decoration: underline;
  }
  .link-btn:hover {
    color: #7dd3fc;
  }

  .footer-note {
    text-align: center;
    font-size: 11.5px;
    color: #71717a;
    line-height: 1.6;
    margin-top: 2px;
  }
</style>
