<script lang="ts">
  import { onMount } from 'svelte';
  import { X, Wrench, Upload, FileDown, Trash2 } from '@lucide/svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
  import { i18n, t, type LanguagePack } from '$lib/i18n.svelte';

  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let creatorName = $state('AL');
  let compatibleVideo = $state(false);
  let isPortable = $state(false);
  let confirmingClean = $state(false);
  let extraArgs = $state('');
  let cookiesSource = $state('none');
  let cookiesFile = $state('');
  invoke<boolean>('is_portable_mode')
    .then((res) => (isPortable = res))
    .catch(() => (isPortable = false));

  async function cleanPortableData() {
    try {
      localStorage.clear();
      await invoke('cleanup_portable_data');
    } catch (e) {
      alert('Error: ' + String(e));
    }
  }
async function pickCookiesFile() {
  try {
    const file = await openDialog({
      multiple: false,
      filters: [{ name: 'Cookies Text File', extensions: ['txt'] }],
      title: t('settings.cookies.pick_title')
    });
    if (typeof file === 'string' && file) {
      cookiesFile = file;
    }
  } catch {}
}
  $effect(() => {
    if (open) {
      isClosing = false;
      const btn = document.getElementById('nav-btn-settings');
      if (btn) {
        const r = btn.getBoundingClientRect();
        const modalW = Math.min(620, window.innerWidth * 0.94);
        const modalH = Math.min(440, window.innerHeight * 0.88);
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

  let {
    open = $bindable(false),
    onOpenTools
  }: {
    open: boolean;
    onOpenTools?: () => void;
  } = $props();

  let activeTab = $state<'general' | 'av' | 'subtitles' | 'metadata'>('general');

  // Generale
  let fileConflict = $state('skip');
  let outputTemplate = $state('%(title)s.%(ext)s');

  // Audio & Video
  let downloadVideo = $state(true);
  let downloadAudio = $state(true);
  let preferredResolution = $state('1080p Full HD');
  let container = $state('mp4');
  let videoCodec = $state('auto');
  let audioCodec = $state('auto');
  let audioLang = $state('it_en');
  let ffmpegMerge = $state(true);
  let embedChapters = $state(false);
  let sponsorBlock = $state(false);

  let maxConcurrent = $state(3);
  let speedLimit = $state('0');

  let concurrentSteps = $derived([
    { value: 1, short: '1', label: t('settings.conc.1_lbl'), desc: t('settings.conc.1_desc') },
    { value: 2, short: '2', label: t('settings.conc.2_lbl'), desc: t('settings.conc.2_desc') },
    { value: 3, short: '3', label: t('settings.conc.3_lbl'), desc: t('settings.conc.3_desc') },
    { value: 5, short: '5', label: t('settings.conc.5_lbl'), desc: t('settings.conc.5_desc') },
    { value: 10, short: '10', label: t('settings.conc.10_lbl'), desc: t('settings.conc.10_desc') }
  ]);

  let speedSteps = $derived([
    { value: '1M', short: '1M', label: '1 MB/s', desc: t('settings.spd.1_desc') },
    { value: '2.5M', short: '2.5M', label: '2.5 MB/s', desc: t('settings.spd.2_desc') },
    { value: '5M', short: '5M', label: '5 MB/s', desc: t('settings.spd.5_desc') },
    { value: '10M', short: '10M', label: '10 MB/s', desc: t('settings.spd.10_desc') },
    { value: '20M', short: '20M', label: '20 MB/s', desc: t('settings.spd.20_desc') },
    { value: '0', short: 'Max', label: t('settings.spd.0_lbl'), desc: t('settings.spd.0_desc') }
  ]);

  let concurrentIdx = $derived(
    Math.max(0, concurrentSteps.findIndex((s) => s.value === maxConcurrent))
  );
  let speedIdx = $derived(
    Math.max(0, speedSteps.findIndex((s) => s.value === speedLimit))
  );

  // Sottotitoli
  let embedSubs = $state(false);
  let autoSubs = $state(false);
  let subLangs = $state<string[]>(['it', 'en']);

  let availableSubLangs = $derived([
    { code: 'it', label: t('lang.it') },
    { code: 'en', label: t('lang.en') },
    { code: 'es', label: t('lang.es') },
    { code: 'fr', label: t('lang.fr') },
    { code: 'de', label: t('lang.de') },
    { code: 'pt', label: t('lang.pt') },
    { code: 'ru', label: t('lang.ru') },
    { code: 'ja', label: t('lang.ja') },
    { code: 'zh-Hans', label: t('lang.zh') },
    { code: 'all', label: t('lang.all') }
  ]);
  function toggleSubLang(code: string) {
    if (code === 'all') {
      subLangs = ['all'];
      return;
    }
    const withoutAll = subLangs.filter((c) => c !== 'all');
    if (withoutAll.includes(code)) {
      if (withoutAll.length > 1) {
        subLangs = withoutAll.filter((c) => c !== code);
      }
    } else {
      subLangs = [...withoutAll, code];
    }
  }

  // Metadati
  let embedThumbnail = $state(false);
  let embedMetadata = $state(false);
  let writeInfoJson = $state(false);

  onMount(() => {
    try {
      const raw = localStorage.getItem('dvm_settings');
      if (raw) {
        const s = JSON.parse(raw);
        if (typeof s.file_conflict === 'string') fileConflict = s.file_conflict;
        if (typeof s.output_template === 'string') outputTemplate = s.output_template;
        if (typeof s.video === 'boolean') downloadVideo = s.video;
        if (typeof s.audio === 'boolean') downloadAudio = s.audio;
        if (typeof s.preferred_resolution === 'string') preferredResolution = s.preferred_resolution;
        if (typeof s.container === 'string') container = s.container;
        if (typeof s.video_codec === 'string') videoCodec = s.video_codec;
        if (typeof s.audio_codec === 'string') audioCodec = s.audio_codec;
        if (typeof s.audio_lang === 'string') audioLang = s.audio_lang;
        if (typeof s.ffmpeg_merge === 'boolean') ffmpegMerge = s.ffmpeg_merge;
        if (typeof s.embed_chapters === 'boolean') embedChapters = s.embed_chapters;
        if (typeof s.sponsor_block === 'boolean') sponsorBlock = s.sponsor_block;
        if (typeof s.embed_subs === 'boolean') embedSubs = s.embed_subs;
        if (typeof s.auto_subs === 'boolean') autoSubs = s.auto_subs;
        if (typeof s.embed_thumbnail === 'boolean') embedThumbnail = s.embed_thumbnail;
        if (typeof s.embed_metadata === 'boolean') embedMetadata = s.embed_metadata;
        if (typeof s.write_info_json === 'boolean') writeInfoJson = s.write_info_json;
        if (Array.isArray(s.sub_langs) && s.sub_langs.length > 0) subLangs = s.sub_langs;
        if (typeof s.max_concurrent === 'number') maxConcurrent = s.max_concurrent;
        if (typeof s.speed_limit === 'string') speedLimit = s.speed_limit;
        if (typeof s.creator_name === 'string') creatorName = s.creator_name;
		if (typeof s.extra_args === 'string') extraArgs = s.extra_args;
		if (typeof s.cookies_source === 'string') cookiesSource = s.cookies_source;
        if (typeof s.cookies_file === 'string') cookiesFile = s.cookies_file;
        if (typeof s.compatible_video === 'boolean') compatibleVideo = s.compatible_video;
      }
    } catch {}
  });

  let selectedUiLang = $state(i18n.code);

  $effect(() => {
    if (open) {
      selectedUiLang = i18n.code;
    }
  });

  async function handleImportLanguage() {
    try {
      const file = await openDialog({
        multiple: false,
        filters: [{ name: 'Language JSON', extensions: ['json'] }],
        title: 'Select language .json file'
      });
      if (typeof file === 'string' && file) {
        const imported = await invoke<LanguagePack>('import_language_file', { sourcePath: file });
        await i18n.refreshPacks();
        selectedUiLang = imported.code;
        i18n.setLanguage(imported.code);
      }
    } catch (e) {
      alert('Language import error: ' + String(e));
    }
  }

  async function handleExportTemplate() {
    try {
      const dest = await saveDialog({
        defaultPath: 'language-template.json',
        filters: [{ name: 'JSON File', extensions: ['json'] }],
        title: 'Export language template'
      });
      if (dest) {
        await invoke('export_language_template', {
          destPath: dest,
          jsonContent: i18n.getTemplateJson()
        });
      }
    } catch (e) {
      alert('Export error: ' + String(e));
    }
  }

  async function handleDeleteLanguage() {
    if (selectedUiLang === 'en') return;
    await invoke('delete_custom_language', { code: selectedUiLang });
    await i18n.refreshPacks();
    selectedUiLang = 'en';
    i18n.setLanguage('en');
  }
  async function handleExportBackup() {
    try {
      saveAndClose();
      const backupPayload = {
        app: 'DownloadVideoManager',
        version: 1,
        settings: JSON.parse(localStorage.getItem('dvm_settings') || '{}'),
        download_dir: localStorage.getItem('dvm_download_dir') || '',
        ui_lang: localStorage.getItem('dvm_ui_lang') || 'en',
        saved_playlists: JSON.parse(localStorage.getItem('dvm_saved_playlists') || '[]')
      };
      const dest = await saveDialog({
        defaultPath: 'dvm-config-backup.json',
        filters: [{ name: 'DVM Config JSON', extensions: ['json'] }],
        title: t('settings.backup.export_title')
      });
      if (dest) {
        await invoke('save_text_file', {
          destPath: dest,
          content: JSON.stringify(backupPayload, null, 2)
        });
      }
    } catch (e) {
      alert('Backup export error: ' + String(e));
    }
  }

  async function handleImportBackup() {
    try {
      const file = await openDialog({
        multiple: false,
        filters: [{ name: 'DVM Config JSON', extensions: ['json'] }],
        title: t('settings.backup.import_title')
      });
      if (typeof file === 'string' && file) {
        const raw = await invoke<string>('read_text_file', { sourcePath: file });
        const data = JSON.parse(raw);
        if (!data || data.app !== 'DownloadVideoManager' || !data.settings) {
          alert(t('settings.backup.invalid'));
          return;
        }
        localStorage.setItem('dvm_settings', JSON.stringify(data.settings));
        if (typeof data.download_dir === 'string' && data.download_dir) {
          localStorage.setItem('dvm_download_dir', data.download_dir);
        }
        if (typeof data.ui_lang === 'string' && data.ui_lang) {
          i18n.setLanguage(data.ui_lang);
        }
        if (Array.isArray(data.saved_playlists)) {
          localStorage.setItem('dvm_saved_playlists', JSON.stringify(data.saved_playlists));
        }
        window.location.reload();
      }
    } catch (e) {
      alert('Backup import error: ' + String(e));
    }
  }

  function saveAndClose() {
    const payload = {
      creator_name: creatorName.trim() || 'AL',
      file_conflict: fileConflict,
      output_template: outputTemplate,
      video: downloadVideo,
      audio: downloadAudio,
      preferred_resolution: preferredResolution,
      container,
      video_codec: videoCodec,
      audio_codec: audioCodec,
      audio_lang: audioLang,
      ffmpeg_merge: ffmpegMerge,
      embed_chapters: embedChapters,
      sponsor_block: sponsorBlock,
      embed_subs: embedSubs,
      auto_subs: autoSubs,
      sub_langs: subLangs,
      embed_thumbnail: embedThumbnail,
      embed_metadata: embedMetadata,
      max_concurrent: maxConcurrent,
      speed_limit: speedLimit,
      compatible_video: compatibleVideo,
	  extra_args: extraArgs.trim(),
	  cookies_source: cookiesSource,
      cookies_file: cookiesFile.trim(),
      write_info_json: writeInfoJson
    };
    localStorage.setItem('dvm_settings', JSON.stringify(payload));
    window.dispatchEvent(new Event('dvm-settings-updated'));
    i18n.setLanguage(selectedUiLang);
    closeModal();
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
        <span class="modal-title">{t('settings.title')}</span>
        <button class="close-btn" onclick={closeModal} title={t('titlebar.close')}>
          <X size={16} />
        </button>
      </div>

      <div class="modal-body">
        <div class="tabs-col">
          <button
            class="tab-btn"
            class:active={activeTab === 'general'}
            onclick={() => (activeTab = 'general')}
          >
            {t('settings.tab.general')}
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'av'}
            onclick={() => (activeTab = 'av')}
          >
            {t('settings.tab.av')}
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'subtitles'}
            onclick={() => (activeTab = 'subtitles')}
          >
            {t('settings.tab.subtitles')}
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'metadata'}
            onclick={() => (activeTab = 'metadata')}
          >
            {t('settings.tab.metadata')}
          </button>
        </div>

        <div class="content-col">
          {#if activeTab === 'general'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.lang.title')}</span>
                <span class="setting-desc">{t('settings.lang.desc')}</span>
              </div>
              <div style="display: flex; align-items: center; gap: 6px; flex-wrap: wrap; justify-content: flex-end;">
                <select
                  class="setting-select"
                  bind:value={selectedUiLang}
                  onchange={() => i18n.setLanguage(selectedUiLang)}
                >
                  <option value="en">English (Default)</option>
                  {#each i18n.packs as pack (pack.code)}
                    <option value={pack.code}>{pack.name} ({pack.code.toUpperCase()})</option>
                  {/each}
                </select>

                <button
                  type="button"
                  class="tools-link-btn"
                  onclick={handleImportLanguage}
                  title={t('settings.lang.import_tip')}
                >
                  <Upload size={13} />
                  <span>{t('settings.lang.import')}</span>
                </button>

                <button
                  type="button"
                  class="tools-link-btn"
                  onclick={handleExportTemplate}
                  title={t('settings.lang.export_tip')}
                >
                  <FileDown size={13} />
                  <span>{t('settings.lang.export')}</span>
                </button>

                {#if selectedUiLang !== 'en'}
                  <button
                    type="button"
                    class="danger-btn"
                    style="padding: 5px 8px;"
                    onclick={handleDeleteLanguage}
                    title={t('settings.lang.delete_tip')}
                  >
                    <Trash2 size={13} />
                  </button>
                {/if}
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.backup.title')}</span>
                <span class="setting-desc">{t('settings.backup.desc')}</span>
              </div>
              <div style="display: flex; align-items: center; gap: 6px;">
                <button
                  type="button"
                  class="tools-link-btn"
                  onclick={handleImportBackup}
                >
                  <Upload size={13} />
                  <span>{t('settings.backup.import')}</span>
                </button>
                <button
                  type="button"
                  class="tools-link-btn"
                  onclick={handleExportBackup}
                >
                  <FileDown size={13} />
                  <span>{t('settings.backup.export')}</span>
                </button>
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.conflict')}</span>
                <span class="setting-desc">{t('settings.gen.conflict_desc')}</span>
              </div>
              <select class="setting-select" bind:value={fileConflict}>
                <option value="skip">{t('settings.gen.skip')}</option>
                <option value="overwrite">{t('settings.gen.overwrite')}</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.creator')}</span>
                <span class="setting-desc">{t('settings.gen.creator_desc')}</span>
              </div>
              <input
                type="text"
                class="setting-input"
                bind:value={creatorName}
                placeholder={t('settings.gen.creator_ph')}
              />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.extra_args')}</span>
                <span class="setting-desc">{t('settings.gen.extra_args_desc')}</span>
              </div>
              <div style="position: relative; display: flex; align-items: center;">
                <input
                  type="text"
                  class="setting-input"
                  style="padding-right: 28px;"
                  bind:value={extraArgs}
                  placeholder={t('settings.gen.extra_args_ph')}
                />
                {#if extraArgs}
                  <button
                    type="button"
                    onclick={() => (extraArgs = '')}
                    title={t('search.clear_search')}
                    style="
                      position: absolute;
                      right: 6px;
                      background: none;
                      border: none;
                      cursor: pointer;
                      color: #9ca3af;
                      display: flex;
                      align-items: center;
                      padding: 2px;
                    "
                  >
                    <X size={13} />
                  </button>
                {/if}
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.cookies.title')}</span>
                <span class="setting-desc">{t('settings.cookies.desc')}</span>
              </div>
              <select class="setting-select" bind:value={cookiesSource}>
                <option value="none">{t('settings.cookies.none')}</option>
                <option value="chrome">Google Chrome</option>
                <option value="edge">Microsoft Edge</option>
                <option value="firefox">Mozilla Firefox</option>
                <option value="brave">Brave</option>
                <option value="opera">Opera</option>
                <option value="file">{t('settings.cookies.file')}</option>
              </select>
            </div>

            {#if cookiesSource === 'file'}
              <div class="setting-row">
                <div class="setting-info">
                  <span class="setting-label">{t('settings.cookies.file_label')}</span>
                  <span class="setting-desc">{t('settings.cookies.file_desc')}</span>
                </div>
                <div style="display: flex; align-items: center; gap: 6px;">
                  <input
                    type="text"
                    class="setting-input"
                    readonly
                    value={cookiesFile}
                    placeholder="cookies.txt"
                    onclick={pickCookiesFile}
                    style="cursor: pointer;"
                  />
                  <button
                    type="button"
                    class="tools-link-btn"
                    onclick={pickCookiesFile}
                  >
                    <Upload size={13} />
                    <span>{t('settings.cookies.browse')}</span>
                  </button>
                </div>
              </div>
            {/if}

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.template')}</span>
                <span class="setting-desc">{t('settings.gen.template_desc')}</span>
              </div>
              <input
                type="text"
                class="setting-input"
                bind:value={outputTemplate}
                placeholder="%(title)s.%(ext)s"
              />
            </div>

            <div class="setting-row slider-setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.concurrent')}</span>
                <span class="setting-desc">{t('settings.gen.concurrent_desc')}</span>
              </div>

              <div class="range-card">
                <div class="range-top">
                  <span>{t('settings.gen.queue_lbl')}</span>
                  <strong>{concurrentSteps[concurrentIdx].label}</strong>
                </div>

                <div class="range-labels">
                  {#each concurrentSteps as step, i (step.value)}
                    <button
                      type="button"
                      class="tick-lbl"
                      class:active={concurrentIdx === i}
                      onclick={() => (maxConcurrent = step.value)}
                    >
                      {step.short}
                    </button>
                  {/each}
                </div>

                <div class="animated-track-wrap" class:maxed={concurrentIdx === concurrentSteps.length - 1}>
                  <div class="track-bg">
                    <div
                      class="track-fill"
                      style="width: {(concurrentIdx / (concurrentSteps.length - 1)) * 100}%"
                    >
                      {#if concurrentIdx > 0}
                        <div class="matrix-grid" style="--speed: {2.2 - concurrentIdx * 0.35}s;">
                          {#each Array(concurrentIdx * 36) as _, idx (idx)}
                            {@const col = Math.floor(idx / 4)}
                            {@const totalCols = Math.ceil((concurrentIdx * 36) / 4)}
                            {@const fade = Math.min(1, (col + 1) / Math.max(1, totalCols))}
                            <span
                              class="m-cell"
                              style="
                                --base-op: {(0.15 + fade * 0.85).toFixed(2)};
                                animation-delay: -{((idx * 0.19) % 2).toFixed(2)}s;
                              "
                            ></span>
                          {/each}
                        </div>
                      {/if}
                    </div>
                  </div>
                  <div class="track-dots">
                    {#each concurrentSteps as step, i (step.value)}
                      <span class:passed={i <= concurrentIdx}></span>
                    {/each}
                  </div>
                  <div
                    class="visual-thumb"
                    style="left: calc({(concurrentIdx / (concurrentSteps.length - 1)) * 100}% - {(concurrentIdx / (concurrentSteps.length - 1)) * 20}px)"
                  >
                    <i></i>
                  </div>
                  <input
                    type="range"
                    min="0"
                    max={concurrentSteps.length - 1}
                    step="1"
                    value={concurrentIdx}
                    oninput={(e) => {
                      const idx = Number((e.currentTarget as HTMLInputElement).value);
                      maxConcurrent = concurrentSteps[idx].value;
                    }}
                    class="native-range-overlay"
                  />
                </div>

                <p class="range-hint">{concurrentSteps[concurrentIdx].desc}</p>
              </div>
            </div>


            <div class="setting-row slider-setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.gen.speed')}</span>
                <span class="setting-desc">{t('settings.gen.speed_desc')}</span>
              </div>

              <div class="range-card">
                <div class="range-top">
                  <span>{t('settings.gen.throttle_lbl')}</span>
                  <strong>{speedSteps[speedIdx].label}</strong>
                </div>

                <div class="range-labels">
                  {#each speedSteps as step, i (step.value)}
                    <button
                      type="button"
                      class="tick-lbl"
                      class:active={speedIdx === i}
                      onclick={() => (speedLimit = step.value)}
                    >
                      {step.short}
                    </button>
                  {/each}
                </div>

                <div class="animated-track-wrap" class:maxed={speedIdx === speedSteps.length - 1}>
                  <div class="track-bg">
                    <div
                      class="track-fill"
                      style="width: {(speedIdx / (speedSteps.length - 1)) * 100}%"
                    >
                      {#if speedIdx > 0}
                        <div class="matrix-grid" style="--speed: {2.2 - speedIdx * 0.3}s;">
                          {#each Array(speedIdx * 32) as _, idx (idx)}
                            {@const col = Math.floor(idx / 4)}
                            {@const totalCols = Math.ceil((speedIdx * 32) / 4)}
                            {@const fade = Math.min(1, (col + 1) / Math.max(1, totalCols))}
                            <span
                              class="m-cell"
                              style="
                                --base-op: {(0.15 + fade * 0.85).toFixed(2)};
                                animation-delay: -{((idx * 0.19) % 2).toFixed(2)}s;
                              "
                            ></span>
                          {/each}
                        </div>
                      {/if}
                    </div>
                  </div>
                  <div class="track-dots">
                    {#each speedSteps as step, i (step.value)}
                      <span class:passed={i <= speedIdx}></span>
                    {/each}
                  </div>
                  <div
                    class="visual-thumb"
                    style="left: calc({(speedIdx / (speedSteps.length - 1)) * 100}% - {(speedIdx / (speedSteps.length - 1)) * 20}px)"
                  >
                    <i></i>
                  </div>
                  <input
                    type="range"
                    min="0"
                    max={speedSteps.length - 1}
                    step="1"
                    value={speedIdx}
                    oninput={(e) => {
                      const idx = Number((e.currentTarget as HTMLInputElement).value);
                      speedLimit = speedSteps[idx].value;
                    }}
                    class="native-range-overlay"
                  />
                </div>

                <p class="range-hint">{speedSteps[speedIdx].desc}</p>
              </div>
            </div>

            {#if onOpenTools}
              <div class="setting-row">
                <div class="setting-info">
                  <span class="setting-label">{t('settings.gen.tools')}</span>
                  <span class="setting-desc">{t('settings.gen.tools_desc')}</span>
                </div>
                <button
                  type="button"
                  class="tools-link-btn"
                  onclick={() => {
                    open = false;
                    onOpenTools();
                  }}
                >
                  <Wrench size={14} />
                  <span>{t('settings.gen.manage_tracks')}</span>
                </button>
              </div>
            {/if}

            {#if isPortable}
              <div class="setting-row">
                <div class="setting-info">
                  <span class="setting-label">{t('settings.gen.clean_portable')}</span>
                  <span class="setting-desc">{t('settings.gen.clean_portable_desc')}</span>
                </div>
                {#if !confirmingClean}
                  <button type="button" class="danger-btn" onclick={() => (confirmingClean = true)}>
                    {t('settings.gen.clean_btn')}
                  </button>
                {:else}
                  <div style="display: flex; gap: 6px; flex-shrink: 0;">
                    <button
                      type="button"
                      class="cancel-btn"
                      style="height: 30px; padding: 0 10px;"
                      onclick={() => (confirmingClean = false)}
                    >
                      {t('settings.cancel')}
                    </button>
                    <button type="button" class="danger-btn solid" onclick={cleanPortableData}>
                      {t('settings.gen.confirm_clean')}
                    </button>
                  </div>
                {/if}
              </div>
            {/if}

          {:else if activeTab === 'av'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.streams')}</span>
                <span class="setting-desc">{t('settings.av.streams_desc')}</span>
              </div>
              <div class="chk-group">
                <label class="chk-label">
                  <input type="checkbox" bind:checked={downloadVideo} />
                  <span>{t('card.tab.video')}</span>
                </label>
                <label class="chk-label">
                  <input type="checkbox" bind:checked={downloadAudio} />
                  <span>{t('card.tab.audio')}</span>
                </label>
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.compat')}</span>
                <span class="setting-desc">{t('settings.av.compat_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={compatibleVideo} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.res')}</span>
                <span class="setting-desc">{t('settings.av.res_desc')}</span>
              </div>
              <select class="setting-select" bind:value={preferredResolution}>
                <option value="Best Quality">{t('settings.av.best_q')}</option>
                <option value="2160p 4K">2160p (4K)</option>
                <option value="1440p 2K">1440p (2K)</option>
                <option value="1080p Full HD">1080p Full HD</option>
                <option value="720p HD">720p HD</option>
                <option value="480p SD">480p SD</option>
                <option value="360p">360p</option>
                <option value="240p">240p</option>
                <option value="144p">144p</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.audio_lang')}</span>
                <span class="setting-desc">{t('settings.av.audio_lang_desc')}</span>
              </div>
              <select class="setting-select" bind:value={audioLang}>
                <option value="it_en">{t('settings.av.lang_it_en')}</option>
                <option value="original">{t('settings.av.lang_orig')}</option>
                <option value="en">{t('settings.av.lang_en')}</option>
                <option value="es">{t('settings.av.lang_es')}</option>
                <option value="fr">{t('settings.av.lang_fr')}</option>
                <option value="de">{t('settings.av.lang_de')}</option>
                <option value="all">{t('settings.av.lang_all')}</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.vcodec')}</span>
                <span class="setting-desc">{t('settings.av.vcodec_desc')}</span>
              </div>
              <select class="setting-select" bind:value={videoCodec}>
                <option value="auto">{t('settings.av.auto_def')}</option>
                <option value="av01">AV1 (av01)</option>
                <option value="vp9.2">VP9.2 (HDR)</option>
                <option value="vp9">VP9</option>
                <option value="h265">H.265 / HEVC (h265)</option>
                <option value="h264">H.264 / AVC (h264)</option>
                <option value="vp8">VP8</option>
                <option value="h263">H.263</option>
                <option value="theora">Theora</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.acodec')}</span>
                <span class="setting-desc">{t('settings.av.acodec_desc')}</span>
              </div>
              <select class="setting-select" bind:value={audioCodec}>
                <option value="auto">{t('settings.av.auto_def')}</option>
                <option value="flac">FLAC (Lossless)</option>
                <option value="alac">ALAC (Apple Lossless)</option>
                <option value="wav">WAV (Uncompressed)</option>
                <option value="aiff">AIFF</option>
                <option value="opus">Opus</option>
                <option value="vorbis">Vorbis (OGG)</option>
                <option value="aac">AAC</option>
                <option value="mp4a">MP4A</option>
                <option value="mp3">MP3</option>
                <option value="ac4">AC-4</option>
                <option value="eac3">E-AC-3 (Dolby Digital Plus)</option>
                <option value="ac3">AC-3 (Dolby Digital)</option>
                <option value="dts">DTS</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.container')}</span>
                <span class="setting-desc">{t('settings.av.container_desc')}</span>
              </div>
              <select class="setting-select" bind:value={container}>
                <optgroup label={t('settings.av.vid_containers')}>
                  <option value="mp4">MP4</option>
                  <option value="webm">WebM</option>
                  <option value="mkv">MKV</option>
                </optgroup>
                <optgroup label={t('settings.av.aud_containers')}>
                  <option value="m4a">M4A</option>
                  <option value="mp3">MP3</option>
                  <option value="ogg">OGG</option>
                  <option value="webm_audio">WebM (Audio)</option>
                  <option value="flac">FLAC</option>
                  <option value="opus">OPUS</option>
                </optgroup>
              </select>
            </div>
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.ffmpeg_merge')}</span>
                <span class="setting-desc">{t('settings.av.ffmpeg_merge_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={ffmpegMerge} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.chapters')}</span>
                <span class="setting-desc">{t('settings.av.chapters_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedChapters} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.av.sponsorblock')}</span>
                <span class="setting-desc">{t('settings.av.sponsorblock_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={sponsorBlock} />
            </div>

          {:else if activeTab === 'subtitles'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.sub.embed')}</span>
                <span class="setting-desc">{t('settings.sub.embed_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedSubs} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.sub.auto')}</span>
                <span class="setting-desc">{t('settings.sub.auto_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={autoSubs} />
            </div>

            <div class="setting-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
              <div class="setting-info">
                <span class="setting-label">{t('settings.sub.langs')}</span>
                <span class="setting-desc">{t('settings.sub.langs_desc')}</span>
              </div>
              <div style="display: flex; flex-wrap: wrap; gap: 6px;">
                {#each availableSubLangs as lang (lang.code)}
                  <button
                    type="button"
                    class="sub-lang-btn"
                    class:active={subLangs.includes(lang.code)}
                    onclick={() => toggleSubLang(lang.code)}
                  >
                    {lang.label}
                  </button>
                {/each}

              </div>
            </div>

          {:else if activeTab === 'metadata'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.meta.thumb')}</span>
                <span class="setting-desc">{t('settings.meta.thumb_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedThumbnail} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.meta.embed')}</span>
                <span class="setting-desc">{t('settings.meta.embed_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedMetadata} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">{t('settings.meta.infojson')}</span>
                <span class="setting-desc">{t('settings.meta.infojson_desc')}</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={writeInfoJson} />
            </div>
          {/if}
        </div>
      </div>

      <div class="modal-footer">
        <button class="cancel-btn" onclick={() => (open = false)}>{t('settings.cancel')}</button>
        <button class="save-btn" onclick={saveAndClose}>{t('settings.save')}</button>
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
    z-index: 200;
    animation: gifFadeIn 0.45s ease forwards;
  }
  .backdrop.closing {
    animation: gifFadeOut 0.45s ease forwards;
  }

  .modal {
    width: 800px;
    max-width: 94vw;
    height: 7000px;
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

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: #18181b;
    border-bottom: 1px solid #27272a;
  }
  .modal-title {
    font-size: 14px;
    font-weight: 600;
    color: #f4f4f5;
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

  .modal-body {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .tabs-col {
    width: 145px;
    background: #111113;
    border-right: 1px solid #27272a;
    padding: 10px 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex-shrink: 0;
  }
  .tab-btn {
    text-align: left;
    background: none;
    border: none;
    padding: 8px 12px;
    border-radius: 6px;
    font-size: 12.5px;
    color: #a1a1aa;
    cursor: pointer;
    transition: all 0.12s;
  }
  .tab-btn:hover {
    background: #1c1c1f;
    color: #f4f4f5;
  }
  .tab-btn.active {
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    font-weight: 600;
  }

  .content-col {
    flex: 1;
    padding: 12px 18px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    color-scheme: dark;
  }
  .setting-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 14px;
    padding-bottom: 10px;
    border-bottom: 1px solid #222226;
  }
  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .setting-label {
    font-size: 13px;
    font-weight: 500;
    color: #f4f4f5;
  }
  .setting-desc {
    font-size: 11.5px;
    color: #a1a1aa;
  }
  .setting-select,
  .setting-input {
    height: 30px;
    border: 1px solid #27272a;
    border-radius: 5px;
    padding: 0 10px;
    font-size: 12px;
    color: #f4f4f5;
    background: #1c1c1f;
    color-scheme: dark;
    outline: none;
    flex-shrink: 0;
    transition: border-color 0.15s;
  }
  .setting-select {
    max-width: 225px;
    cursor: pointer;
  }
  .setting-input {
    width: 190px;
  }
  .setting-input::placeholder {
    color: #71717a;
  }
  .setting-select:focus,
  .setting-input:focus {
    border-color: var(--primary-blue, #38bdf8);
  }

  .chk-group {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-shrink: 0;
  }
  .chk-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12.5px;
    color: #e4e4e7;
    cursor: pointer;
  }
  .chk-label input {
    accent-color: var(--primary-blue, #38bdf8);
    color-scheme: dark;
  }

  .tools-link-btn {
    height: 30px;
    padding: 0 12px;
    border: 1px solid rgba(56, 189, 248, 0.28);
    background: rgba(56, 189, 248, 0.14);
    color: var(--primary-blue, #38bdf8);
    border-radius: 5px;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .tools-link-btn:hover {
    background: rgba(56, 189, 248, 0.24);
  }

  .toggle {
    width: 16px;
    height: 16px;
    accent-color: var(--primary-blue, #38bdf8);
    color-scheme: dark;
    cursor: pointer;
    flex-shrink: 0;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 16px;
    border-top: 1px solid #27272a;
    background: #18181b;
  }
  .cancel-btn {
    height: 32px;
    padding: 0 14px;
    border: 1px solid #2e2e33;
    background: #1c1c1f;
    color: #d4d4d8;
    border-radius: 5px;
    font-size: 12.5px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .cancel-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }
  .save-btn {
    height: 32px;
    padding: 0 16px;
    border: none;
    background: #0284c7;
    color: #ffffff;
    border-radius: 5px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s;
  }
  .save-btn:hover {
    background: #0369a1;
  }
  .danger-btn {
    height: 30px;
    padding: 0 12px;
    border: 1px solid rgba(248, 113, 113, 0.3);
    background: rgba(239, 68, 68, 0.12);
    color: #f87171;
    border-radius: 5px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .danger-btn:hover {
    background: rgba(239, 68, 68, 0.2);
    border-color: rgba(248, 113, 113, 0.5);
  }
  .danger-btn.solid {
    background: #dc2626;
    border-color: #dc2626;
    color: #ffffff;
  }
  .danger-btn.solid:hover {
    background: #b91c1c;
  }

  /* Card dello slider Matrix */
  .slider-setting-row {
    align-items: flex-start;
    gap: 14px;
  }
  .range-card {
    flex: 1;
    max-width: 340px;
    border: 1px solid #27272a;
    border-radius: 10px;
    padding: 10px 14px;
    background: #1c1c1f;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .range-top {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: #a1a1aa;
  }
  .range-top strong {
    color: #f4f4f5;
    font-weight: 700;
  }
  .range-labels {
    display: flex;
    justify-content: space-between;
  }
  .tick-lbl {
    background: none;
    border: none;
    padding: 0;
    font-size: 10.5px;
    color: #71717a;
    cursor: pointer;
    transition: color 0.15s;
  }
  .tick-lbl:hover {
    color: #d4d4d8;
  }
  .tick-lbl.active {
    color: #34d399;
    font-weight: 700;
  }
  .animated-track-wrap {
    position: relative;
    height: 26px;
    display: flex;
    align-items: center;
  }
  .track-bg {
    width: 100%;
    height: 18px;
    background: #07130b;
    border: 1px solid #064e3b;
    border-radius: 99px;
    overflow: hidden;
    position: relative;
  }
  .track-fill {
    height: 100%;
    background: linear-gradient(90deg, #052e16 0%, #065f46 100%);
    border-radius: 99px;
    position: relative;
    overflow: hidden;
    transition: width 0.25s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .matrix-grid {
    position: absolute;
    inset: 2px 6px 2px 4px;
    display: grid;
    grid-auto-flow: column;
    grid-template-rows: repeat(4, 2.5px);
    gap: 1.5px;
    align-content: center;
    justify-content: end;
    pointer-events: none;
  }
  .m-cell {
    width: 2.5px;
    height: 2.5px;
    border-radius: 0.5px;
    background: #00ff41;
    box-shadow: 0 0 3px rgba(0, 255, 65, 0.7);
    opacity: var(--base-op, 0.6);
    animation: matrixPulse var(--speed, 1.3s) ease-in-out infinite alternate;
  }
  .m-cell:nth-child(3n) {
    background: #10b981;
  }
  .m-cell:nth-child(5n) {
    background: #a7f3d0;
  }
  @keyframes matrixPulse {
    0% {
      opacity: calc(var(--base-op, 0.6) * 0.25);
      transform: scale(0.85);
    }
    100% {
      opacity: var(--base-op, 1);
      transform: scale(1.1);
    }
  }
  .track-dots {
    position: absolute;
    left: 8px;
    right: 8px;
    display: flex;
    justify-content: space-between;
    pointer-events: none;
    z-index: 2;
  }
  .track-dots span {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: #1f3a2c;
    transition: background-color 0.2s, transform 0.2s, box-shadow 0.2s;
  }
  .track-dots span.passed {
    background: #00ff41;
    box-shadow: 0 0 5px #00ff41;
    transform: scale(1.15);
  }
  .visual-thumb {
    position: absolute;
    top: 1px;
    z-index: 4;
    width: 20px;
    height: 24px;
    border-radius: 6px;
    background: #0a1910;
    border: 1.5px solid #00ff41;
    box-shadow: 0 0 10px rgba(0, 255, 65, 0.55), 0 2px 4px rgba(0, 0, 0, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    transition: left 0.25s cubic-bezier(0.22, 1, 0.36, 1), transform 0.15s;
  }
  .visual-thumb i {
    width: 2.5px;
    height: 10px;
    border-radius: 2px;
    background: #00ff41;
    box-shadow: 0 0 4px #00ff41;
  }
  .animated-track-wrap:hover .visual-thumb {
    transform: scale(1.07);
  }
  .native-range-overlay {
    position: absolute;
    inset: 0;
    z-index: 5;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
    margin: 0;
  }
  .range-hint {
    margin: 0;
    font-size: 11px;
    color: #71717a;
  }
  /* Effetto Overdrive Matrix al valore massimo */
  .animated-track-wrap.maxed .track-bg {
    border-color: #00ff41;
    box-shadow: 0 0 12px rgba(0, 255, 65, 0.45);
  }
  .animated-track-wrap.maxed .track-fill {
    background: linear-gradient(90deg, #064e3b 0%, #10b981 60%, #00ff41 100%);
  }
  .animated-track-wrap.maxed .track-fill::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.65), transparent);
    animation: hackerScan 0.85s linear infinite;
  }
  .animated-track-wrap.maxed .m-cell {
    background: #ffffff;
    box-shadow: 0 0 6px #00ff41, 0 0 10px #00ff41;
    animation-duration: 0.45s !important;
  }
  .animated-track-wrap.maxed .visual-thumb {
    background: #00ff41;
    border-color: #ffffff;
    box-shadow: 0 0 16px #00ff41, 0 0 26px rgba(0, 255, 65, 0.85);
    transform: scale(1.1);
  }
  .animated-track-wrap.maxed .visual-thumb i {
    background: #052e16;
    box-shadow: none;
  }
  @keyframes hackerScan {
    0% {
      transform: translateX(-100%);
    }
    100% {
      transform: translateX(100%);
    }
  }
  .sub-lang-btn {
    padding: 4px 10px;
    font-size: 12px;
    border-radius: 6px;
    cursor: pointer;
    border: 1px solid #27272a;
    background: #1c1c1f;
    color: #d4d4d8;
    font-weight: 400;
    transition: all 0.12s;
  }
  .sub-lang-btn:hover {
    background: #27272a;
    border-color: #3f3f46;
    color: #f4f4f5;
  }
  .sub-lang-btn.active {
    border-color: #38bdf8;
    background: rgba(56, 189, 248, 0.15);
    color: #38bdf8;
    font-weight: 600;
  }

</style>
