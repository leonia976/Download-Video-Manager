<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import {
    Download, User, PlaySquare, Check,
    ChevronDown, ExternalLink, Play, Info, Languages
  } from '@lucide/svelte';

  export interface VideoFormatOption {
    format_id: string;
    label: string;
    ext: string;
    filesize_mb?: number | null;
  }

  export interface MediaItem {
    id: string;
    title: string;
    uploader: string;
    duration_str: string;
    thumbnail: string;
    webpage_url: string;
    extractor: string;
    description?: string | null;
    formats: VideoFormatOption[];
  }

  let showDescription = $state(false);
  let loadedDescription = $state('');
  let isLoadingDesc = $state(false);
  let translatedDescription = $state('');
  let showTranslated = $state(false);
  let isTranslating = $state(false);

  let {
    item,
    selected = $bindable(),
    selectedFormat = $bindable(),
    playlistIndex,
    onDownload,
    onFormatChange,
    onPreview
  }: {
    item: MediaItem;
    selected?: boolean;
    selectedFormat?: VideoFormatOption;
    playlistIndex?: number;
    onDownload: (item: MediaItem, format: VideoFormatOption) => void;
    onFormatChange?: (id: string, format: VideoFormatOption) => void;
    onPreview?: (videoId: string, title: string, url: string) => void;
  } = $props();

  let availableFormats = $state<VideoFormatOption[]>([]);
  let selectedFormatId = $state('');
  let formatsLoaded = false;

  function getYoutubeEmbedId(url: string): string | null {
    const m = url.match(/(?:v=|youtu\.be\/|\/shorts\/)([a-zA-Z0-9_-]{11})/);
    return m ? m[1] : null;
  }

  let ytEmbedId = $derived(getYoutubeEmbedId(item.webpage_url));

  function pickPreferredFormat(formats: VideoFormatOption[]): string {
    if (!formats || formats.length === 0) return 'bestvideo+bestaudio/best';
    try {
      const raw = localStorage.getItem('dvm_settings');
      if (raw) {
        const s = JSON.parse(raw);
        if (!s.video && s.audio) {
          const audioFmt = formats.find((f) => f.format_id.includes('bestaudio'));
          if (audioFmt) return audioFmt.format_id;
        }
        const pref: string = s.preferred_resolution ?? '';
        const resMatch = pref.match(/\d+p/);
        if (resMatch) {
          const targetRes = resMatch[0];
          const found = formats.find((f) => f.label.includes(targetRes));
          if (found) return found.format_id;
        }
      }
    } catch {}
    return formats[0].format_id;
  }

  function loadDetailedFormats() {
    if (formatsLoaded || !item?.webpage_url) return;
    formatsLoaded = true;

    invoke<VideoFormatOption[]>('fetch_video_formats', { url: item.webpage_url })
      .then((detailed) => {
        if (detailed && detailed.length > 0) {
          availableFormats = detailed;
          selectedFormatId = pickPreferredFormat(detailed);
        }
      })
      .catch(() => {
        formatsLoaded = false;
      });
  }

  $effect(() => {
    formatsLoaded = false;
    showDescription = false;
    loadedDescription = '';
    translatedDescription = '';
    showTranslated = false;
    availableFormats = item?.formats ?? [];
    selectedFormatId = pickPreferredFormat(availableFormats);

    const onSettingsChanged = () => {
      selectedFormatId = pickPreferredFormat(availableFormats);
    };
    window.addEventListener('dvm-settings-updated', onSettingsChanged);
    return () => window.removeEventListener('dvm-settings-updated', onSettingsChanged);
  });

  let currentFormat = $derived(
    availableFormats.find((f) => f.format_id === selectedFormatId) ?? availableFormats[0]
  );

  $effect(() => {
    if (currentFormat && onFormatChange) {
      onFormatChange(item.id, currentFormat);
    }
  });

  async function toggleDescription() {
    showDescription = !showDescription;
    if (showDescription && !item.description && !loadedDescription && !isLoadingDesc) {
      isLoadingDesc = true;
      try {
        loadedDescription = await invoke<string>('fetch_video_description', {
          url: item.webpage_url
        });
      } catch {
        loadedDescription = 'Unable to load description.';
      } finally {
        isLoadingDesc = false;
      }
    }
  }

  async function translateDescription() {
    if (showTranslated) {
      showTranslated = false;
      return;
    }
    if (translatedDescription) {
      showTranslated = true;
      return;
    }
    const sourceText = (item.description || loadedDescription).trim();
    if (!sourceText || isTranslating) return;

    isTranslating = true;
    try {
      const url = `https://googleapis.com{encodeURIComponent(sourceText)}`;
      const res = await fetch(url);
      const data = await res.json();
      if (Array.isArray(data?.[0])) {
        translatedDescription = data[0].map((chunk: any) => chunk[0] ?? '').join('');
        showTranslated = true;
      }
    } catch {
      translatedDescription = 'Errore durante la traduzione.';
      showTranslated = true;
    } finally {
      isTranslating = false;
    }
  }

  async function openInBrowser() {
    if (item?.webpage_url) {
      await openUrl(item.webpage_url);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="media-card" class:selected onmouseenter={loadDetailedFormats}>
  <label class="select-chk" title="Select item">
    <input type="checkbox" bind:checked={selected} />
    <span class="box"><Check size={11} strokeWidth={3} /></span>
  </label>

  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="thumb-wrap"
    class:can-play={!!ytEmbedId}
    onclick={() => {
      if (ytEmbedId && onPreview) onPreview(ytEmbedId, item.title, item.webpage_url);
    }}
    title={item.description || loadedDescription || (ytEmbedId ? 'Click for video preview' : item.title)}
  >
    {#if item.thumbnail}
      <img src={item.thumbnail} alt={item.title} loading="lazy" referrerpolicy="no-referrer" />
    {:else}
      <div class="thumb-placeholder">
        <PlaySquare size={24} color="#94a3b8" />
      </div>
    {/if}
    {#if ytEmbedId}
      <div class="play-overlay">
        <Play size={18} fill="#ffffff" color="#ffffff" />
      </div>
    {/if}
    <span class="duration-badge">{item.duration_str}</span>
  </div>

  <div class="info-col">
    <div class="title" title={item.title}>{item.title}</div>

    <div class="meta-row">
      <span class="uploader">
        <User size={12} />
        <span>{item.uploader}</span>
      </span>
      <span class="source-pill">{item.extractor}</span>
      {#if playlistIndex}
        <span class="pl-badge">Playlist #{playlistIndex}</span>
      {/if}
    </div>

    <div class="actions-row">
      <div class="combo-wrap">
        <select
          class="format-select"
          bind:value={selectedFormatId}
          onfocus={loadDetailedFormats}
        >
          {#each availableFormats as fmt}
            <option value={fmt.format_id}>
              {fmt.label}{fmt.filesize_mb
                ? fmt.filesize_mb >= 1024
                  ? ` (~${(fmt.filesize_mb / 1024).toFixed(2)} GB)`
                  : ` (~${fmt.filesize_mb} MB)`
                : ''}
            </option>
          {/each}
        </select>
        <ChevronDown size={13} class="combo-arrow" />
      </div>

      <button
        type="button"
        class="ext-btn"
        class:active-info={showDescription}
        onclick={toggleDescription}
        title="Show / hide description"
      >
        <Info size={14} />
      </button>

      <button class="ext-btn" onclick={openInBrowser} title="Open in browser">
        <ExternalLink size={14} />
      </button>

      <button class="dl-btn" onclick={() => onDownload(item, currentFormat)}>
        <Download size={14} />
        <span>Download</span>
      </button>
    </div>

    {#if showDescription}
      <div class="desc-box">
        {#if isLoadingDesc}
          Loading description...
        {:else}
          <div class="desc-toolbar">
            <button
              type="button"
              class="translate-btn"
              onclick={translateDescription}
              disabled={isTranslating}
            >
              <Languages size={12} />
              <span>
                {#if isTranslating}
                  Traduzione in corso...
                {:else if showTranslated}
                  Mostra originale
                {:else}
                  Traduci in Italiano
                {/if}
              </span>
            </button>
          </div>
          <div class="desc-text">
            {showTranslated ? translatedDescription : (item.description || loadedDescription)}
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>



<style>
  .media-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: #ffffff;
    border: 1px solid #e5e7eb;
    border-radius: 8px;
    overflow: hidden;
    flex-shrink: 0;
    transition: border-color 0.15s, background 0.15s;
  }
  .media-card:hover {
    border-color: #cbd5e1;
    background: #fafafa;
  }
  .media-card.selected {
    border-color: var(--primary-blue);
    background: #f0f9ff;
  }

  .select-chk {
    cursor: pointer;
    display: flex;
    align-items: center;
    flex-shrink: 0;
  }
  .select-chk input {
    display: none;
  }
  .select-chk .box {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    border: 1px solid #cbd5e1;
    background: #ffffff;
    display: flex;
    align-items: center;
    justify-content: center;
    color: transparent;
    transition: all 0.12s;
  }
  .select-chk input:checked + .box {
    background: var(--primary-blue);
    border-color: var(--primary-blue);
    color: #ffffff;
  }

  .thumb-wrap {
    position: relative;
    width: 136px;
    height: 76px;
    border-radius: 6px;
    overflow: hidden;
    background: #f1f5f9;
    flex-shrink: 0;
  }
  .thumb-wrap.can-play {
    cursor: pointer;
  }
  .thumb-wrap img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .thumb-placeholder {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .play-overlay {
    position: absolute;
    inset: 0;
    background: rgba(0, 0, 0, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 0.15s ease;
  }
  .thumb-wrap.can-play:hover .play-overlay {
    opacity: 1;
  }
  .duration-badge {
    position: absolute;
    right: 5px;
    bottom: 5px;
    background: rgba(0, 0, 0, 0.75);
    color: #ffffff;
    font-size: 10.5px;
    font-weight: 500;
    padding: 1px 5px;
    border-radius: 3px;
  }

  .info-col {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .title {
    font-size: 13.5px;
    font-weight: 600;
    color: #18191c;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .meta-row {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: #6b7280;
    white-space: nowrap;
    overflow: hidden;
  }
  .uploader {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .source-pill {
    background: #f3f4f6;
    color: #4b5563;
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 4px;
    flex-shrink: 0;
  }

  .actions-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 2px;
    min-width: 0;
  }
  .combo-wrap {
    position: relative;
    flex: 1;
    max-width: 280px;
    min-width: 0;
    display: flex;
    align-items: center;
  }
  .format-select {
    appearance: none;
    width: 100%;
    height: 28px;
    border: 1px solid #dcdfe6;
    border-radius: 4px;
    padding: 0 26px 0 9px;
    font-size: 12px;
    color: #374151;
    background: #ffffff;
    outline: none;
    cursor: pointer;
    transition: border-color 0.15s;
  }
  .format-select:hover {
    border-color: #c0c4cc;
  }
  .format-select:focus {
    border-color: var(--primary-blue);
  }
  .combo-wrap :global(.combo-arrow) {
    position: absolute;
    right: 8px;
    pointer-events: none;
    color: #9ca3af;
  }

  .ext-btn {
    width: 28px;
    height: 28px;
    border: 1px solid #dcdfe6;
    border-radius: 4px;
    background: #ffffff;
    color: #4b5563;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.15s;
  }
  .ext-btn:hover {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
    background: #f0f9ff;
  }

  .dl-btn {
    flex-shrink: 0;
    height: 28px;
    padding: 0 12px;
    border: none;
    border-radius: 4px;
    background: var(--primary-blue);
    color: #ffffff;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    transition: background 0.15s;
  }
  .dl-btn:hover {
    background: #009cd6;
  }
  .pl-badge {
  display: inline-flex;
  align-items: center;
  padding: 1px 6px;
  border-radius: 4px;
  background: #e0f5fe;
  color: var(--primary-blue);
  font-size: 10.5px;
  font-weight: 600;
  flex-shrink: 0;
}
  .ext-btn.active-info {
    border-color: var(--primary-blue);
    color: var(--primary-blue);
    background: #e0f5fe;
  }
  .desc-box {
    margin-top: 6px;
    padding: 8px 10px;
    background: #f8fafc;
    border: 1px solid #e2e8f0;
    border-radius: 6px;
    font-size: 12px;
    line-height: 1.45;
    color: #334155;
    max-height: 110px;
    overflow-y: auto;
    white-space: pre-wrap;
    user-select: text;
    -webkit-user-select: text;
  }
</style>
