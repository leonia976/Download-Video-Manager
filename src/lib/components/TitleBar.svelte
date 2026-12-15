<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Tv, User, Star, Minus, Square, X, Clapperboard } from '@lucide/svelte';
  import { getVersion } from '@tauri-apps/api/app';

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
      .catch(() => (appVersion = '1.0.0'));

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
    <div class="logo-box">
      <Clapperboard size={16} color="#074d8b" />
    </div>
    <span class="app-title" data-tauri-drag-region>
      Download Video Manager
      {#if appVersion}
        <span class="version-badge" data-tauri-drag-region>v{appVersion}</span>
      {/if}
      {#if creatorName}
        <span class="creator-tag" data-tauri-drag-region>• by {creatorName}</span>
      {/if}
    </span>
  </div>




  <div class="right">

    <button class="win-btn" onclick={() => appWindow.minimize()} title="Minimizza">
      <Minus size={15} />
    </button>
    <button class="win-btn" onclick={() => appWindow.toggleMaximize()} title="Ingrandisci">
      <Square size={13} />
    </button>
    <button class="win-btn close" onclick={() => appWindow.close()} title="Chiudi">
      <X size={16} />
    </button>
  </div>
</header>

<style>
  .version-badge {
    font-size: 11px;
    font-weight: 500;
    color: #6b7280;
    background: #e5e7eb;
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
background: #f2f2f2;
border-bottom: 1px solid #d7d7d7;
	
  }
  .left, .right { display: flex; align-items: center; gap: 10px; }
  .logo-box {
    width: 24px; height: 24px; background: #e0f5fe;
    border-radius: 6px; display: flex; align-items: center; justify-content: center;
  }
  .app-title { font-size: 14px; font-weight: 500; }
  /*
  .user-btn {
    display: flex; align-items: center; gap: 6px;
    background: none; border: none; color: var(--text-muted);
    font-size: 13px; cursor: pointer; padding: 4px 8px; border-radius: 4px;
  }
 
  .user-btn:hover { background: #f3f4f6; }
  .avatar {
    width: 22px; height: 22px; border-radius: 50%;
    background: #e5e7eb; display: flex; align-items: center; justify-content: center;
  }
    */
  .win-btn {
    background: none; border: none; width: 30px; height: 30px;
    cursor: pointer; border-radius: 4px; color: #4b5563;
    display: flex; align-items: center; justify-content: center;
  }
  .win-btn:hover { background: #f3f4f6; }
  .win-btn.close:hover { background: #ef4444; color: white; }
   .creator-tag {
    font-size: 11.5px;
    font-weight: 400;
    color: #6b7280;
    margin-left: 6px;
    vertical-align: middle;
  }
</style>
