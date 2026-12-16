<script lang="ts">
  import { onMount } from 'svelte';
  import { X, Wrench } from '@lucide/svelte';
   import { invoke } from '@tauri-apps/api/core';
  let isClosing = $state(false);
  let originStyle = $state('0px 100%');
  let creatorName = $state('AL');
  let compatibleVideo = $state(false);
  
  let isPortable = $state(false);
let confirmingClean = $state(false);

// Dentro onMount:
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
  // Audio & Video (solo essenziali attivi)
  let downloadVideo = $state(true);
  let downloadAudio = $state(true);
  let preferredResolution = $state('1080p Full HD');
  let container = $state('mp4');
  let audioLang = $state('it_en');
  let ffmpegMerge = $state(true);
  let embedChapters = $state(false);
  let sponsorBlock = $state(false);
  // speedLimit
  let maxConcurrent = $state(3);
  let speedLimit = $state('0');
  // Sottotitoli (tutti deselezionati)
  let embedSubs = $state(false);
  let autoSubs = $state(false);
  let subLangs = $state<string[]>(['it', 'en']);

  const availableSubLangs = [
    { code: 'it', label: 'Italian' },
    { code: 'en', label: 'English' },
    { code: 'es', label: 'Spanish' },
    { code: 'fr', label: 'French' },
    { code: 'de', label: 'German' },
    { code: 'pt', label: 'Portuguese' },
    { code: 'ru', label: 'Russian' },
    { code: 'ja', label: 'Japanese' },
    { code: 'zh-Hans', label: 'Chinese' },
    { code: 'all', label: 'All languages' }
  ];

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

  // Metadati (tutti deselezionati)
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
		if (typeof s.compatible_video === 'boolean') compatibleVideo = s.compatible_video;
      }
    } catch {}
  });

  function saveAndClose() {
    const payload = {
	  creator_name: creatorName.trim() || 'AL',
      file_conflict: fileConflict,
      output_template: outputTemplate,
      video: downloadVideo,
      audio: downloadAudio,
      preferred_resolution: preferredResolution,
      container,
      audio_lang: audioLang,
      ffmpeg_merge: ffmpegMerge,
      embed_chapters: embedChapters,
      sponsor_block: sponsorBlock,
      embed_subs: embedSubs,
      auto_subs: autoSubs,
      sub_langs: subLangs, // <-- Aggiunta questa riga
      embed_thumbnail: embedThumbnail,
      embed_metadata: embedMetadata,
	  max_concurrent: maxConcurrent,
      speed_limit: speedLimit,
	  compatible_video: compatibleVideo,
      write_info_json: writeInfoJson
    };
    localStorage.setItem('dvm_settings', JSON.stringify(payload));
    window.dispatchEvent(new Event('dvm-settings-updated'));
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
        <span class="modal-title">Settings</span>
        <button class="close-btn" onclick={closeModal} title="Chiudi">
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
            General
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'av'}
            onclick={() => (activeTab = 'av')}
          >
            Audio & Video
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'subtitles'}
            onclick={() => (activeTab = 'subtitles')}
          >
            Subtitles
          </button>
          <button
            class="tab-btn"
            class:active={activeTab === 'metadata'}
            onclick={() => (activeTab = 'metadata')}
          >
            Metadata
          </button>
        </div>

        <div class="content-col">
          {#if activeTab === 'general'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">If the file already exists</span>
                <span class="setting-desc">What to do if a duplicate file exists in the folder</span>
              </div>
              <select class="setting-select" bind:value={fileConflict}>
                <option value="skip">Skip download</option>
                <option value="overwrite">Overwrite file</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Creator / Author name</span>
                <span class="setting-desc">Displayed in the About section</span>
              </div>
              <input
                type="text"
                class="setting-input"
                bind:value={creatorName}
                placeholder="Your name..."
              />
            </div>


            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">File name format</span>
                <span class="setting-desc">YT-DLP save template</span>
              </div>
              <input
                type="text"
                class="setting-input"
                bind:value={outputTemplate}
                placeholder="%(title)s.%(ext)s"
              />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Max simultaneous downloads</span>
                <span class="setting-desc">Extra items will wait automatically in queue</span>
              </div>
              <select class="setting-select" bind:value={maxConcurrent}>
                <option value={1}>1 (Sequential)</option>
                <option value={2}>2 downloads</option>
                <option value={3}>3 downloads (Default)</option>
                <option value={5}>5 downloads</option>
                <option value={10}>10 downloads</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Download speed limit</span>
                <span class="setting-desc">Maximum bandwidth per single download</span>
              </div>
              <select class="setting-select" bind:value={speedLimit}>
                <option value="0">Unlimited</option>
                <option value="1M">1 MB/s</option>
                <option value="2.5M">2.5 MB/s</option>
                <option value="5M">5 MB/s</option>
                <option value="10M">10 MB/s</option>
                <option value="20M">20 MB/s</option>
              </select>
            </div>

            {#if onOpenTools}
              <div class="setting-row">
                <div class="setting-info">
                  <span class="setting-label">Download and conversion engines</span>
                  <span class="setting-desc">Check the status of or update yt-dlp, FFmpeg, and aria2c</span>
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
                  <span>Manage tracks</span>
                </button>
              </div>
            {/if}

{#if isPortable}
  <div class="setting-row">
    <div class="setting-info">
      <span class="setting-label">Clean AppData & Tools (Portable Reset)</span>
      <span class="setting-desc">Removes yt-dlp, FFmpeg, cache, history, and logs from this PC</span>
    </div>
    {#if !confirmingClean}
      <button type="button" class="danger-btn" onclick={() => (confirmingClean = true)}>
        Clean Data
      </button>
    {:else}
      <div style="display: flex; gap: 6px; flex-shrink: 0;">
        <button
          type="button"
          class="cancel-btn"
          style="height: 30px; padding: 0 10px;"
          onclick={() => (confirmingClean = false)}
        >
          Cancel
        </button>
        <button type="button" class="danger-btn solid" onclick={cleanPortableData}>
          Confirm Clean
        </button>
      </div>
    {/if}
  </div>
{/if}


          {:else if activeTab === 'av'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Download streams</span>
                <span class="setting-desc">Select whether to include video, audio, or both</span>
              </div>
              <div class="chk-group">
                <label class="chk-label">
                  <input type="checkbox" bind:checked={downloadVideo} />
                  <span>Video</span>
                </label>
                <label class="chk-label">
                  <input type="checkbox" bind:checked={downloadAudio} />
                  <span>Audio</span>
                </label>
              </div>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Compatible video mode (H.264 / AAC)</span>
                <span class="setting-desc">Prefer widely supported codecs instead of AV1/VP9</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={compatibleVideo} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Preferred resolution</span>
                <span class="setting-desc">Quality automatically selected on cards</span>
              </div>
              <select class="setting-select" bind:value={preferredResolution}>
                <option value="Best Quality">Best Quality (Video-Audio)</option>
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
                <span class="setting-label">Preferred audio language</span>
                <span class="setting-desc">Search query for multi-language videos on YouTube</span>
              </div>
              <select class="setting-select" bind:value={audioLang}>
                <option value="it_en">Italian → English → Original (Default)</option>
                <option value="original">Original language only</option>
                <option value="en">English → Original</option>
                <option value="es">Spanish → Original</option>
                <option value="fr">French → Original</option>
                <option value="de">German → Original</option>
                <option value="all">All audio tracks (Multi-track)</option>
              </select>
            </div>


            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Container format</span>
                <span class="setting-desc">Final extension of the saved file</span>
              </div>
              <select class="setting-select" bind:value={container}>
                <option value="mp4">MP4 (Universal)</option>
                <option value="mkv">MKV (Multi-track)</option>
                <option value="mp3">MP3 (Only Audio)</option>
                <option value="m4a">M4A (Audio AAC)</option>
              </select>
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Merge tracks with FFmpeg</span>
                <span class="setting-desc">Combines high-definition video and audio streams</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={ffmpegMerge} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Embed chapters</span>
                <span class="setting-desc">Add chapter bookmarks to the video file</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedChapters} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Remove SponsorBlock segments</span>
                <span class="setting-desc">Automatically cut intros and sponsors on YouTube</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={sponsorBlock} />
            </div>

          {:else if activeTab === 'subtitles'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Include subtitles</span>
                <span class="setting-desc">Insert the selected subtitles into the container</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedSubs} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Include automatically generated subtitles</span>
                <span class="setting-desc">Also download the automatic transcripts from YouTube</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={autoSubs} />
            </div>

            <div class="setting-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
              <div class="setting-info">
                <span class="setting-label">Subtitle languages</span>
                <span class="setting-desc">Select one or more languages to include</span>
              </div>
              <div style="display: flex; flex-wrap: wrap; gap: 6px;">
                {#each availableSubLangs as lang (lang.code)}
                  {@const active = subLangs.includes(lang.code)}
                  <button
                    type="button"
                    onclick={() => toggleSubLang(lang.code)}
                    style="
                      padding: 4px 10px;
                      font-size: 12px;
                      border-radius: 6px;
                      cursor: pointer;
                      border: 1px solid {active ? '#00aeec' : '#d1d5db'};
                      background: {active ? '#e0f5fe' : '#ffffff'};
                      color: {active ? '#0284c7' : '#374151'};
                      font-weight: {active ? '600' : '400'};
                    "
                  >
                    {lang.label}
                  </button>
                {/each}
              </div>
            </div>

          {:else if activeTab === 'metadata'}
            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Embed thumbnail</span>
                <span class="setting-desc">Set the video cover in the file preview</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedThumbnail} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Embed metadata</span>
                <span class="setting-desc">Save title, author, date, and description in the tags</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={embedMetadata} />
            </div>

            <div class="setting-row">
              <div class="setting-info">
                <span class="setting-label">Save file .info.json</span>
                <span class="setting-desc">Export all raw metadata alongside the video</span>
              </div>
              <input type="checkbox" class="toggle" bind:checked={writeInfoJson} />
            </div>
          {/if}
        </div>
      </div>


      <div class="modal-footer">
        <button class="cancel-btn" onclick={() => (open = false)}>Cancel</button>
        <button class="save-btn" onclick={saveAndClose}>Save Settings</button>
      </div>
    </div>
  </div>
{/if}
<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.04);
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
    width: 630px;
    max-width: 94vw;
    height: 550px;
    max-height: 88vh;
    background: #ffffff;
    border: 1px solid #eef0f4;
    border-radius: 8px;
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.1);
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
    border-bottom: 1px solid #f0f0f0;
  }
  .modal-title {
    font-size: 14px;
    font-weight: 600;
    color: #18191c;
  }
  .close-btn {
    background: none;
    border: none;
    color: #6b7280;
    cursor: pointer;
    display: flex;
    padding: 4px;
    border-radius: 4px;
  }
  .close-btn:hover {
    background: #f3f4f6;
    color: #18191c;
  }

  .modal-body {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .tabs-col {
    width: 145px;
    background: #f9fafb;
    border-right: 1px solid #f0f0f0;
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
    color: #4b5563;
    cursor: pointer;
    transition: all 0.12s;
  }
  .tab-btn:hover {
    background: #f3f4f6;
  }
  .tab-btn.active {
    background: #e0f5fe;
    color: var(--primary-blue);
    font-weight: 600;
  }

  .content-col {
    flex: 1;
    padding: 12px 18px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .setting-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 14px;
    padding-bottom: 10px;
    border-bottom: 1px solid #f5f5f5;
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
    color: #18191c;
  }
  .setting-desc {
    font-size: 11.5px;
    color: #6b7280;
  }
  .setting-select,
  .setting-input {
    height: 30px;
    border: 1px solid #dcdfe6;
    border-radius: 5px;
    padding: 0 10px;
    font-size: 12px;
    color: #374151;
    background: #ffffff;
    outline: none;
    flex-shrink: 0;
  }
  .setting-select {
    max-width: 225px;
    cursor: pointer;
  }
  .setting-input {
    width: 190px;
  }
  .setting-select:focus,
  .setting-input:focus {
    border-color: var(--primary-blue);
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
    color: #374151;
    cursor: pointer;
  }

  .tools-link-btn {
    height: 30px;
    padding: 0 12px;
    border: 1px solid #bae6fd;
    background: #f0f9ff;
    color: var(--primary-blue);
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
    background: #e0f5fe;
  }

  .toggle {
    width: 16px;
    height: 16px;
    accent-color: var(--primary-blue);
    cursor: pointer;
    flex-shrink: 0;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 16px;
    border-top: 1px solid #f0f0f0;
    background: #fafafa;
  }
  .cancel-btn {
    height: 32px;
    padding: 0 14px;
    border: 1px solid #dcdfe6;
    background: #ffffff;
    color: #4b5563;
    border-radius: 5px;
    font-size: 12.5px;
    cursor: pointer;
  }
  .cancel-btn:hover {
    background: #f3f4f6;
  }
  .save-btn {
    height: 32px;
    padding: 0 16px;
    border: none;
    background: var(--primary-blue);
    color: #ffffff;
    border-radius: 5px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
  }
  .save-btn:hover {
    background: #009cd6;
  }
    .danger-btn {
    height: 30px;
    padding: 0 12px;
    border: 1px solid #fecaca;
    background: #fef2f2;
    color: #dc2626;
    border-radius: 5px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .danger-btn:hover {
    background: #fee2e2;
    border-color: #f87171;
  }
  .danger-btn.solid {
    background: #dc2626;
    border-color: #dc2626;
    color: #ffffff;
  }
  .danger-btn.solid:hover {
    background: #b91c1c;
  }
  :global(:root[data-theme='dark']) .danger-btn:not(.solid) {
    background: rgba(220, 38, 38, 0.14);
    border-color: rgba(248, 113, 113, 0.35);
    color: #f87171;
  }
  :global(:root[data-theme='dark']) .chk-label {
    color: var(--text-main);
  }

</style>
