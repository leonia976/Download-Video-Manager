<script lang="ts">
  import { untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import {
    Download,
    User,
    Copy,
    PlaySquare,
    Check,
    ExternalLink,
    Play,
    Info,
    Film,
    Music,
    FileAudio,
    Captions,
    SlidersHorizontal
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  export interface VideoFormatOption {
    format_id: string;
    label: string;
    ext: string;
    filesize_mb?: number | null;
    resolution?: string | null;
    fps?: number | null;
    vcodec?: string | null;
    is_hdr?: boolean;
    is_best?: boolean;
    has_audio?: boolean;
  }

  export interface AudioTrackOption {
    format_id: string;
    lang: string;
    lang_label: string;
    abr: number;
    codec: string;
    filesize_mb?: number | null;
  }

  export interface SubtitleOption {
    lang: string;
    name: string;
    ext: string;
    is_auto?: boolean;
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
    audio_tracks?: AudioTrackOption[];
    subtitles?: SubtitleOption[];
  }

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
    onDownload: (item: MediaItem, format: VideoFormatOption, selectedSubs?: string[]) => void;
    onFormatChange?: (id: string, format: VideoFormatOption) => void;
    onPreview?: (videoId: string, title: string, url: string) => void;
  } = $props();

  let showDescription = $state(false);
  let loadedDescription = $state('');
  let isLoadingDesc = $state(false);
  let copied = $state(false);
  let imgFailed = $state(false);

  let showFormatsPanel = $state(false);
  let activeFormatTab = $state<'video' | 'audio' | 'mp3' | 'subtitles'>('video');
  let downloadMode = $state<'muxed' | 'video_only' | 'audio_only' | 'mp3'>('muxed');
  let selectedVideoId = $state('');
  let selectedAudioId = $state('');
  let selectedMp3Id = $state('mp3_320');
  let selectedAudioLang = $state('all');
  let selectedSubs = $state<Record<string, boolean>>({});
  let availableFormats = $state<VideoFormatOption[]>([]);
  let formatsLoaded = false;

  let videoOptions = $derived(availableFormats.filter((f) => !f.format_id.startsWith('mp3_')));
  let mp3Options = $derived(availableFormats.filter((f) => f.format_id.startsWith('mp3_')));
  let audioOptions = $derived(item.audio_tracks ?? []);
  let subtitleOptions = $derived(item.subtitles ?? []);

  let availableAudioLangs = $derived.by(() => {
    const map = new Map<string, string>();
    for (const a of audioOptions) {
      if (!map.has(a.lang)) map.set(a.lang, a.lang_label || a.lang.toUpperCase());
    }
    return Array.from(map.entries()).map(([code, label]) => ({ code, label }));
  });

  let filteredAudioOptions = $derived(
    selectedAudioLang === 'all'
      ? audioOptions
      : audioOptions.filter((a) => a.lang === selectedAudioLang)
  );

  let ytEmbedId = $derived.by(() => {
    const m = item.webpage_url.match(/(?:v=|youtu\.be\/|\/shorts\/)([a-zA-Z0-9_-]{11})/);
    return m ? m[1] : null;
  });

  function applySmartDefaults(vids: VideoFormatOption[], auds: AudioTrackOption[]) {
    const cleanVids = vids.filter((f) => !f.format_id.startsWith('mp3_'));
    const best1080Mp4 =
      cleanVids.find(
        (f) => f.resolution === '1080P' && (f.ext.toLowerCase() === 'mp4' || f.vcodec === 'H.264')
      ) ??
      cleanVids.find((f) => f.resolution === '1080P') ??
      cleanVids[0];
    if (best1080Mp4) selectedVideoId = best1080Mp4.format_id;

    const m4aTracks = auds
      .filter((a) => a.codec.toLowerCase() === 'm4a')
      .sort((a, b) => b.abr - a.abr);
    const bestAudio = m4aTracks[0] ?? [...auds].sort((a, b) => b.abr - a.abr)[0];
    if (bestAudio) selectedAudioId = bestAudio.format_id;
  }

  function loadDetailedFormats() {
    if (formatsLoaded || !item?.webpage_url) return;
    formatsLoaded = true;
    invoke<VideoFormatOption[]>('fetch_video_formats', { url: item.webpage_url })
      .then((detailed) => {
        if (detailed && detailed.length > 0) {
          availableFormats = detailed;
          if (!selectedVideoId) applySmartDefaults(detailed, audioOptions);
        }
      })
      .catch(() => {
        formatsLoaded = false;
      });
  }

  let lastItemId = '';
  $effect(() => {
    const currentId = item?.id ?? '';
    if (currentId !== lastItemId) {
      lastItemId = currentId;
      untrack(() => {
        formatsLoaded = false;
        showDescription = false;
        loadedDescription = '';
        imgFailed = false;
        selectedSubs = {};
        selectedAudioLang = 'all';
        downloadMode = 'muxed';
        selectedMp3Id = 'mp3_320';
        availableFormats = item?.formats ?? [];
        applySmartDefaults(availableFormats, item.audio_tracks ?? []);
        showFormatsPanel = false;
      });
    }
  });
  let currentFormat = $derived.by((): VideoFormatOption => {
    const vid = videoOptions.find((f) => f.format_id === selectedVideoId) ?? videoOptions[0];
    const aud = audioOptions.find((a) => a.format_id === selectedAudioId);

    if (downloadMode === 'mp3') {
      return mp3Options.find((m) => m.format_id === selectedMp3Id) ?? mp3Options[0];
    }
    if (downloadMode === 'audio_only' && aud) {
      return {
        format_id: aud.format_id,
        label: `${t('card.mode.audio_only')} • ${aud.abr}kbps (${aud.codec.toUpperCase()})`,
        ext: aud.codec,
        filesize_mb: aud.filesize_mb
      };
    }
    if (downloadMode === 'video_only' && vid) {
      return {
        ...vid,
        label: `${vid.resolution ?? vid.label} ${vid.vcodec ?? ''} • ${t('card.mode.video_only')}`.trim()
      };
    }
    if (vid) {
      if (vid.has_audio) return vid;
      const combinedId = aud ? `${vid.format_id}+${aud.format_id}` : `${vid.format_id}+bestaudio`;
      const audTag = aud ? ` + ${aud.codec.toUpperCase()} ${aud.abr}k` : ` + ${t('card.tab.audio')}`;
      const totalMb =
        vid.filesize_mb && aud?.filesize_mb
          ? Math.round((vid.filesize_mb + aud.filesize_mb) * 10) / 10
          : vid.filesize_mb;
      return {
        ...vid,
        format_id: combinedId,
        label: `${vid.resolution ?? ''} ${vid.vcodec ?? ''}${audTag}`.trim(),
        filesize_mb: totalMb
      };
    }
    return availableFormats[0];
  });

  $effect(() => {
    if (currentFormat && onFormatChange) onFormatChange(item.id, currentFormat);
  });

  function formatSize(mb?: number | null): string | null {
    if (!mb || mb <= 0) return null;
    return mb >= 1024 ? `${(mb / 1024).toFixed(2)} GB` : `${mb} MB`;
  }

  async function copyUrl() {
    if (!item?.webpage_url) return;
    await navigator.clipboard.writeText(item.webpage_url);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  async function toggleDescription() {
    showDescription = !showDescription;
    if (showDescription && !item.description && !loadedDescription && !isLoadingDesc) {
      isLoadingDesc = true;
      try {
        loadedDescription = await invoke<string>('fetch_video_description', { url: item.webpage_url });
      } catch {
        loadedDescription = 'Unable to load description.';
      } finally {
        isLoadingDesc = false;
      }
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="media-card" class:selected onmouseenter={loadDetailedFormats}>
  <div class="card-main-row">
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
      {#if item.thumbnail && !imgFailed}
        <img
          src={item.thumbnail}
          alt={item.title}
          loading="lazy"
          referrerpolicy="no-referrer"
          onerror={() => (imgFailed = true)}
        />
      {:else}
        <div class="thumb-placeholder">
          <PlaySquare size={24} color="#94a3b8" />
          <span>NO PREVIEW</span>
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
        <span class="uploader"><User size={12} /><span>{item.uploader}</span></span>
        <span class="source-pill">{item.extractor}</span>
        {#if playlistIndex}<span class="pl-badge">Playlist #{playlistIndex}</span>{/if}
      </div>

      <div class="actions-row">
        <button
          type="button"
          class="fmt-toggle-btn"
          class:active={showFormatsPanel}
          onclick={() => {
            loadDetailedFormats();
            showFormatsPanel = !showFormatsPanel;
          }}
        >
          <SlidersHorizontal size={13} />
          <span>{currentFormat?.label ?? 'Formats'}</span>
        </button>

        <button type="button" class="ext-btn" class:active-info={showDescription} onclick={toggleDescription} title={t('card.desc_tip')}>
          <Info size={14} />
        </button>
        <button type="button" class="ext-btn" onclick={copyUrl} title={t('hist.copy_link')}>
          {#if copied}<Check size={14} color="#10b981" />{:else}<Copy size={14} />{/if}
        </button>
        <button type="button" class="ext-btn" onclick={() => item?.webpage_url && openUrl(item.webpage_url)} title={t('pl.open_browser')}>
          <ExternalLink size={14} />
        </button>


        <button
          type="button"
          class="dl-btn"
          onclick={() => onDownload(item, currentFormat, Object.keys(selectedSubs).filter((k) => selectedSubs[k]))}
        >
          <Download size={14} />
          <span>{t('card.download')}</span>
        </button>
      </div>

      {#if showDescription}
        <div class="desc-box">{isLoadingDesc ? 'Loading description...' : item.description || loadedDescription}</div>
      {/if}
    </div>
  </div>
  {#if showFormatsPanel}
    <div class="formats-drawer">
      <div class="drawer-tabs">
        <button
          type="button"
          class="d-tab"
          class:active={activeFormatTab === 'video'}
          onclick={() => {
            activeFormatTab = 'video';
            if (downloadMode === 'audio_only' || downloadMode === 'mp3') downloadMode = 'muxed';
          }}
        >
          <Film size={14} />
          <span>{t('card.tab.video')}</span>
          <span class="tab-count">{videoOptions.length}</span>
        </button>

        <button
          type="button"
          class="d-tab"
          class:active={activeFormatTab === 'audio'}
          onclick={() => (activeFormatTab = 'audio')}
        >
          <Music size={14} />
          <span>{t('card.tab.audio')}</span>
          <span class="tab-count">{audioOptions.length}</span>
        </button>

        <button
          type="button"
          class="d-tab"
          class:active={activeFormatTab === 'mp3'}
          onclick={() => {
            activeFormatTab = 'mp3';
            downloadMode = 'mp3';
          }}
        >
          <FileAudio size={14} />
          <span>{t('card.tab.mp3')}</span>
          <span class="tab-count">{mp3Options.length}</span>
        </button>

        <button
          type="button"
          class="d-tab"
          class:active={activeFormatTab === 'subtitles'}
          onclick={() => (activeFormatTab = 'subtitles')}
        >
          <Captions size={14} />
          <span>{t('card.tab.subtitles')}</span>
          <span class="tab-count">{subtitleOptions.length}</span>
        </button>
      </div>

      {#if activeFormatTab === 'video'}
        <div class="lang-strip">
          <span class="lang-lbl">MODE</span>
          <button
            type="button"
            class="lang-pill"
            class:active={downloadMode === 'muxed'}
            onclick={() => (downloadMode = 'muxed')}
          >
            {t('card.mode.muxed')}
          </button>
          <button
            type="button"
            class="lang-pill"
            class:active={downloadMode === 'video_only'}
            onclick={() => (downloadMode = 'video_only')}
          >
            {t('card.mode.video_only')}
          </button>
        </div>
        <div class="fmt-grid grid-4">
          {#each videoOptions as fmt (fmt.format_id)}
            <label class="fmt-tile" class:checked={selectedVideoId === fmt.format_id}>
              <div class="tile-top">
                <div class="tile-left">
                  <input
                    type="radio"
                    name={`vid-${item.id}`}
                    value={fmt.format_id}
                    bind:group={selectedVideoId}
                    onchange={() => {
                      if (downloadMode !== 'video_only') downloadMode = 'muxed';
                    }}
                  />
                  <span class="res-txt">{fmt.resolution ?? fmt.label}</span>
                </div>
                <div class="tile-badges">
                  {#if fmt.is_hdr}<span class="b-hdr">HDR</span>{/if}
                  {#if fmt.is_best}<span class="b-best">Best</span>{/if}
                  {#if fmt.vcodec}<span class="b-codec">{fmt.vcodec}</span>{/if}
                </div>
              </div>
              <div class="tile-bot">
                <span class="size-txt">{formatSize(fmt.filesize_mb) ?? fmt.ext.toUpperCase()}</span>
                <div class="mini-pills">
                  <span class="fps-pill">{fmt.has_audio ? 'V+A' : t('card.mode.video_only')}</span>
                  {#if fmt.fps}<span class="fps-pill">{fmt.fps} fps</span>{/if}
                </div>
              </div>
            </label>
          {/each}
        </div>
      {:else if activeFormatTab === 'audio'}
        <div class="lang-strip">
          <span class="lang-lbl">MODE</span>
          <button
            type="button"
            class="lang-pill"
            class:active={downloadMode !== 'audio_only'}
            onclick={() => (downloadMode = 'muxed')}
          >
            {t('card.mode.merge_video')}
          </button>
          <button
            type="button"
            class="lang-pill"
            class:active={downloadMode === 'audio_only'}
            onclick={() => (downloadMode = 'audio_only')}
          >
            {t('card.mode.audio_only')}
          </button>

          {#if availableAudioLangs.length > 0}
            <span class="lang-lbl" style="margin-left: 8px;">AUDIO TRACK</span>
            <button
              type="button"
              class="lang-pill"
              class:active={selectedAudioLang === 'all'}
              onclick={() => (selectedAudioLang = 'all')}
            >
              ALL
            </button>
            {#each availableAudioLangs as l (l.code)}
              <button
                type="button"
                class="lang-pill"
                class:active={selectedAudioLang === l.code}
                onclick={() => (selectedAudioLang = l.code)}
              >
                {l.label}
              </button>
            {/each}
          {/if}
        </div>

        <div class="fmt-grid grid-3">
          {#each filteredAudioOptions as aud (aud.format_id)}
            <label class="fmt-tile" class:checked={selectedAudioId === aud.format_id}>
              <div class="tile-top">
                <div class="tile-left">
                  <input
                    type="radio"
                    name={`aud-${item.id}`}
                    value={aud.format_id}
                    bind:group={selectedAudioId}
                  />
                  <span class="res-txt">{aud.abr}kbps</span>
                </div>
              </div>
              <div class="tile-bot">
                <span class="size-txt">{formatSize(aud.filesize_mb) ?? aud.lang_label}</span>
                <div class="mini-pills">
                  <span class="fps-pill">{aud.abr} kbps</span>
                  <span class="fps-pill">{aud.codec}</span>
                </div>
              </div>
            </label>
          {/each}
        </div>
      {:else if activeFormatTab === 'mp3'}
        <div class="fmt-grid grid-4">
          {#each mp3Options as mp3 (mp3.format_id)}
            <label class="fmt-tile" class:checked={selectedMp3Id === mp3.format_id}>
              <div class="tile-top">
                <div class="tile-left">
                  <input
                    type="radio"
                    name={`mp3-${item.id}`}
                    value={mp3.format_id}
                    bind:group={selectedMp3Id}
                    onchange={() => (downloadMode = 'mp3')}
                  />
                  <span class="res-txt">{mp3.resolution}</span>
                </div>
                {#if mp3.is_best}<span class="b-best">Best</span>{/if}
              </div>
              <div class="tile-bot">
                <span class="size-txt">MP3 Audio</span>
                <span class="fps-pill">FFmpeg</span>
              </div>
            </label>
          {/each}
        </div>
      {:else}
        <div class="fmt-grid grid-3">
          {#each subtitleOptions as sub (sub.lang)}
            <label class="fmt-tile sub-tile" class:checked={!!selectedSubs[sub.lang]}>
              <div class="tile-left">
                <input type="checkbox" bind:checked={selectedSubs[sub.lang]} />
                <span class="res-txt">{sub.name}</span>
              </div>
              <div class="mini-pills">
                {#if sub.is_auto}<span class="b-auto">Auto</span>{/if}
                <span class="fps-pill">{sub.ext}</span>
              </div>
            </label>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
<style>
  .media-card {
    display: flex;
    flex-direction: column;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 8px;
    padding: 10px 12px;
    color: #f4f4f5;
    transition: border-color 0.15s, background-color 0.15s, box-shadow 0.15s;
  }
  .media-card:hover { border-color: #3f3f46; }
  .media-card.selected {
    border-color: rgba(56, 189, 248, 0.55);
    background: #171a1f;
  }

  .card-main-row { display: flex; align-items: center; gap: 12px; }
  .select-chk { position: relative; display: flex; align-items: center; cursor: pointer; }
  .select-chk input { position: absolute; opacity: 0; width: 0; height: 0; }
  .select-chk .box {
    width: 16px; height: 16px; border: 1.5px solid #3f3f46; border-radius: 4px;
    display: flex; align-items: center; justify-content: center; color: transparent; background: #1c1c1f;
    transition: all 0.12s;
  }
  .select-chk input:checked + .box { background: #0284c7; border-color: #38bdf8; color: #ffffff; }

  .thumb-wrap {
    position: relative; width: 136px; height: 78px; border-radius: 6px;
    overflow: hidden; background: #1c1c1f; flex-shrink: 0;
  }
  .thumb-wrap.can-play { cursor: pointer; }
  .thumb-wrap img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .thumb-placeholder {
    width: 100%; height: 100%; display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 4px; background: linear-gradient(135deg, #18181b 0%, #222226 100%);
    color: #71717a; font-size: 9.5px; font-weight: 700; letter-spacing: 0.04em;
  }
  .play-overlay {
    position: absolute; inset: 0; background: rgba(0, 0, 0, 0.45);
    display: flex; align-items: center; justify-content: center; opacity: 0; transition: opacity 0.15s;
  }
  .thumb-wrap:hover .play-overlay { opacity: 1; }
  .duration-badge {
    position: absolute; bottom: 4px; right: 4px; background: rgba(0, 0, 0, 0.82);
    color: #f4f4f5; font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px;
  }

  .info-col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; }
  .title { font-size: 13px; font-weight: 600; color: #f4f4f5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .meta-row { display: flex; align-items: center; gap: 8px; font-size: 11.5px; color: #a1a1aa; }
  .uploader { display: inline-flex; align-items: center; gap: 4px; max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .source-pill { background: #222226; border: 1px solid #2e2e33; color: #a1a1aa; padding: 1px 6px; border-radius: 4px; font-size: 10.5px; font-weight: 500; }
  .pl-badge { background: rgba(56, 189, 248, 0.14); border: 1px solid rgba(56, 189, 248, 0.25); color: #38bdf8; padding: 1px 6px; border-radius: 4px; font-size: 10.5px; font-weight: 600; }

  .actions-row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .fmt-toggle-btn {
    height: 28px; padding: 0 10px; border: 1px solid #27272a; border-radius: 5px;
    background: #1c1c1f; color: #d4d4d8; font-size: 11.5px; font-weight: 500;
    display: inline-flex; align-items: center; gap: 6px; cursor: pointer; transition: all 0.12s;
  }
  .fmt-toggle-btn:hover, .fmt-toggle-btn.active {
    border-color: rgba(56, 189, 248, 0.45);
    color: #38bdf8;
    background: rgba(56, 189, 248, 0.12);
  }
  .ext-btn {
    width: 28px; height: 28px; border: 1px solid #27272a; border-radius: 5px;
    background: #1c1c1f; color: #a1a1aa; display: inline-flex; align-items: center; justify-content: center; cursor: pointer; transition: all 0.12s;
  }
  .ext-btn:hover, .ext-btn.active-info {
    border-color: rgba(56, 189, 248, 0.45);
    color: #38bdf8;
    background: rgba(56, 189, 248, 0.12);
  }
  .dl-btn {
    height: 28px; padding: 0 12px; border: none; border-radius: 5px;
    background: #0284c7; color: #ffffff; font-size: 12px; font-weight: 500;
    display: inline-flex; align-items: center; gap: 5px; cursor: pointer; margin-left: auto; transition: background 0.12s;
  }
  .dl-btn:hover { background: #0369a1; }
  .desc-box {
    margin-top: 4px; padding: 8px 10px; background: #1c1c1f; border: 1px solid #27272a;
    border-radius: 6px; font-size: 11.5px; color: #a1a1aa; white-space: pre-wrap; max-height: 110px; overflow-y: auto;
    color-scheme: dark;
  }

  /* Pannello a 4 schede (Video, Audio, MP3, Subtitles) */
  .formats-drawer { margin-top: 10px; padding-top: 10px; border-top: 1px solid #27272a; display: flex; flex-direction: column; gap: 10px; }
  .drawer-tabs { display: flex; align-items: center; gap: 18px; border-bottom: 1px solid #27272a; padding-bottom: 6px; }
  .d-tab {
    background: none; border: none; border-bottom: 2px solid transparent; padding: 4px 2px 6px;
    display: inline-flex; align-items: center; gap: 6px; font-size: 12.5px; font-weight: 500;
    color: #a1a1aa; cursor: pointer; margin-bottom: -7px; transition: color 0.12s;
  }
  .d-tab:hover { color: #e4e4e7; }
  .d-tab.active { color: #f4f4f5; font-weight: 600; border-bottom-color: #fbbf24; }
  .tab-count {
    font-size: 10.5px; font-weight: 700; padding: 1px 6px; border-radius: 4px;
    background: #222226; color: #a1a1aa;
  }
  .d-tab.active .tab-count { background: rgba(251, 191, 36, 0.15); color: #fbbf24; }

  .lang-strip { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .lang-lbl { font-size: 10.5px; font-weight: 700; color: #71717a; letter-spacing: 0.04em; margin-right: 4px; }
  .lang-pill {
    padding: 3px 9px; border-radius: 99px; border: 1px solid #27272a; background: #1c1c1f;
    font-size: 11px; font-weight: 500; color: #a1a1aa; cursor: pointer; transition: all 0.12s;
  }
  .lang-pill:hover { border-color: #3f3f46; color: #f4f4f5; }
  .lang-pill.active {
    background: rgba(251, 191, 36, 0.14);
    border-color: rgba(251, 191, 36, 0.45);
    color: #fbbf24;
    font-weight: 600;
  }

  .fmt-grid { display: grid; gap: 8px; }
  .grid-4 { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .grid-3 { grid-template-columns: repeat(3, minmax(0, 1fr)); }

  .fmt-tile {
    display: flex; flex-direction: column; justify-content: space-between; gap: 8px;
    padding: 9px 11px; border: 1.5px solid #27272a; border-radius: 8px; background: #1c1c1f; cursor: pointer;
    transition: border-color 0.12s, background-color 0.12s;
  }
  .fmt-tile:hover { border-color: #3f3f46; background: #202024; }
  .fmt-tile.checked {
    border-color: #f59e0b;
    background: rgba(245, 158, 11, 0.1);
  }
  .fmt-tile input { accent-color: #f59e0b; cursor: pointer; color-scheme: dark; }
  .sub-tile { flex-direction: row; align-items: center; }

  .tile-top, .tile-bot { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .tile-left, .tile-badges, .mini-pills { display: inline-flex; align-items: center; gap: 5px; min-width: 0; }
  .res-txt { font-size: 12.5px; font-weight: 700; color: #f4f4f5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .size-txt { font-size: 11px; color: #a1a1aa; }

  .b-hdr { background: #27272a; border: 1px solid #3f3f46; color: #f4f4f5; font-size: 9.5px; font-weight: 800; padding: 1px 5px; border-radius: 4px; }
  .b-best { background: rgba(251, 191, 36, 0.15); color: #fbbf24; font-size: 10px; font-weight: 700; padding: 1px 6px; border-radius: 4px; }
  .b-codec { font-size: 11px; font-weight: 700; color: #e4e4e7; }
  .fps-pill { background: #27272a; color: #a1a1aa; font-size: 10px; font-weight: 500; padding: 1px 6px; border-radius: 4px; }
  .b-auto {
    background: rgba(56, 189, 248, 0.15);
    color: #38bdf8;
    font-size: 9.5px;
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 4px;
  }
</style>

