<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Minus, Square, X, Eye } from '@lucide/svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { t } from '$lib/i18n.svelte';

  const appWindow = getCurrentWindow();
  let appVersion = $state('');
  let creatorName = $state('AL');

  function loadCreator() {
    try {
      const raw = localStorage.getItem('dvm_settings');
      if (raw) {
        const parsed = JSON.parse(raw);
        if (typeof parsed.creator_name === 'string' && parsed.creator_name.trim()) {
          creatorName = parsed.creator_name.trim();
        }
      }
    } catch {}
  }

  $effect(() => {
    getVersion()
      .then((v) => (appVersion = v))
      .catch(() => (appVersion = '1.5.0'));

    loadCreator();
    window.addEventListener('storage', loadCreator);
    window.addEventListener('focus', loadCreator);
    window.addEventListener('dvm-settings-updated', loadCreator);
    return () => {
      window.removeEventListener('storage', loadCreator);
      window.removeEventListener('focus', loadCreator);
      window.removeEventListener('dvm-settings-updated', loadCreator);
    };
  });
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="left" data-tauri-drag-region>
    <Eye size={22} color="currentColor" data-tauri-drag-region />
    <span class="app-title" data-tauri-drag-region>
      Download Video Manager
      {#if appVersion}
        <span class="version-badge" data-tauri-drag-region>v{appVersion}</span>
      {/if}
      {#if creatorName}
        <span class="creator-tag" data-tauri-drag-region>• {t('titlebar.by')} {creatorName}</span>
      {/if}
    </span>
  </div>

  <div class="right">
    <button class="win-btn" onclick={() => appWindow.minimize()} title={t('titlebar.minimize')}>
      <Minus size={15} />
    </button>
    <button class="win-btn" onclick={() => appWindow.toggleMaximize()} title={t('titlebar.maximize')}>
      <Square size={13} />
    </button>
    <button class="win-btn close" onclick={() => appWindow.close()} title={t('titlebar.close')}>
      <X size={16} />
    </button>
  </div>
</header>



<style>
  .version-badge {
    font-size: 11px;
    font-weight: 500;
    color: #a1a1aa;
    background: #1c1c1f;
    border: 1px solid #27272a;
    padding: 1px 6px;
    border-radius: 4px;
    margin-left: 6px;
    vertical-align: middle;
  }
  .titlebar {
    height: 42px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 8px 0 14px;
    background: #111113;
    border-bottom: 1px solid #27272a;
    color: #f4f4f5;
  }
  .left, .right {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .win-btn {
    background: none;
    border: none;
    width: 30px;
    height: 30px;
    cursor: pointer;
    border-radius: 4px;
    color: #a1a1aa;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background-color 0.12s, color 0.12s;
  }
  .win-btn:hover {
    background: #1c1c1f;
    color: #f4f4f5;
  }
  .win-btn.close:hover {
    background: #dc2626;
    color: #ffffff;
  }
  .creator-tag {
    font-size: 11.5px;
    font-weight: 400;
    color: #71717a;
    margin-left: 6px;
    vertical-align: middle;
  }
</style>

