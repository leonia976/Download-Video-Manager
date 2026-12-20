<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Minus, Square, X, Eye, Sun, Moon } from '@lucide/svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { t } from '$lib/i18n.svelte';

  const appWindow = getCurrentWindow();
  let appVersion = $state('');
  let creatorName = $state('AL');
  let currentTheme = $state<'dark' | 'light'>('dark');

  function applyTheme(next: 'dark' | 'light') {
    currentTheme = next;
    document.documentElement.setAttribute('data-theme', next);
    try {
      localStorage.setItem('dvm_theme', next);
    } catch {}
    appWindow.setTheme(next).catch(() => {});
  }

  function toggleTheme() {
    applyTheme(currentTheme === 'dark' ? 'light' : 'dark');
  }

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
    try {
      const savedTheme = localStorage.getItem('dvm_theme');
      if (savedTheme === 'light' || savedTheme === 'dark') {
        applyTheme(savedTheme);
      } else {
        applyTheme('dark');
      }
    } catch {}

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
    <button
      type="button"
      class="win-btn theme-btn"
      onclick={toggleTheme}
      title={currentTheme === 'dark' ? t('theme.to_light') : t('theme.to_dark')}
    >
      {#if currentTheme === 'dark'}
        <Sun size={15} />
      {:else}
        <Moon size={15} />
      {/if}
    </button>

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
  @import '$lib/styles/TitleBar.css';
</style>
