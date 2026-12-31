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
    SlidersHorizontal,
    Scissors,
    X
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
    webpage_url_domain?: string;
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
    onPreview,
    onRemove
  }: {
    item: MediaItem;
    selected?: boolean;
    selectedFormat?: VideoFormatOption;
    playlistIndex?: number;
    onDownload: (
      item: MediaItem,
      format: VideoFormatOption,
      selectedSubs?: string[],
      trim?: { clipStart: string; clipEnd: string }
    ) => void;
    onFormatChange?: (id: string, format: VideoFormatOption) => void;
    onPreview?: (videoId: string, title: string, url: string) => void;
    onRemove?: (id: string) => void;
  } = $props();

  let domainName = $derived.by(() => {
    if (item.webpage_url_domain) return item.webpage_url_domain;
    try {
      return new URL(item.webpage_url).hostname.replace(/^www\./, '');
    } catch {
      return item.extractor;
    }
  });

  let showDomainPill = $derived.by(() => {
    if (!domainName) return false;
    const ext = (item.extractor ?? '').toLowerCase();
    const dom = domainName.toLowerCase();
    return ext !== dom && !dom.startsWith(ext + '.');
  });

  let isDirectFile = $derived.by(() => {
    const ext = (item.extractor ?? '').toLowerCase();
    const url = (item.webpage_url ?? '').toLowerCase();
    const firstFmt = item.formats?.[0]?.format_id?.toLowerCase() ?? '';
    return (
      ext.startsWith('github') ||
      ext.startsWith('torrent') ||
      ext === 'internet archive' ||
      ext === 'podcast mp3' ||
      url.startsWith('magnet:?') ||
      firstFmt.startsWith('magnet:?') ||
      /\.(exe|msi|zip|7z|rar|tar\.gz|tar\.xz|appimage|dmg|pkg|deb|rpm|iso|torrent|mp3|bin)(\?.*)?$/i.test(firstFmt)
    );
  });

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
  let showTrim = $state(false);
  let itemClipStart = $state('');
  let itemClipEnd = $state('');
  let hasActiveTrim = $derived(itemClipStart.trim() !== '' || itemClipEnd.trim() !== '');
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
    if (isDirectFile) return null;
    const m = item.webpage_url.match(/(?:v=|youtu\.be\/|\/shorts\/)([a-zA-Z0-9_-]{11})/);
    return m ? m[1] : null;
  });

  function applySmartDefaults(vids: VideoFormatOption[], auds: AudioTrackOption[]) {
    const cleanVids = vids.filter((f) => !f.format_id.startsWith('mp3_'));
    if (isDirectFile) {
      const bestDirect = cleanVids.find((f) => f.is_best) ?? cleanVids[0];
      if (bestDirect) selectedVideoId = bestDirect.format_id;
      return;
    }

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
    if (isDirectFile || formatsLoaded || !item?.webpage_url) return;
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
        showTrim = false;
        itemClipStart = '';
        itemClipEnd = '';
      });
    }
  });

  let currentFormat = $derived.by((): VideoFormatOption => {
    const vid = videoOptions.find((f) => f.format_id === selectedVideoId) ?? videoOptions[0];
    if (isDirectFile) {
      return vid ?? availableFormats[0];
    }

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
    const target = isDirectFile ? (currentFormat?.format_id || item?.webpage_url) : item?.webpage_url;
    if (!target) return;
    await navigator.clipboard.writeText(target);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
  async function toggleDescription() {
    showDescription = !showDescription;
    if (showDescription && !item.description && !loadedDescription && !isLoadingDesc) {
      if (isDirectFile) {
        loadedDescription = 'No description available.';
        return;
      }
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
        {#if showDomainPill}
          <span class="source-pill">{domainName}</span>
        {/if}
        {#if playlistIndex}<span class="pl-badge">Playlist #{playlistIndex}</span>{/if}
      </div>

      <div class="actions-row">
        {#if !isDirectFile || videoOptions.length > 1}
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
        {:else if currentFormat}
          <span class="source-pill">{currentFormat.label}</span>
        {/if}

        <button type="button" class="ext-btn" class:active-info={showDescription} onclick={toggleDescription} title={t('card.desc_tip')}>
          <Info size={14} />
        </button>
        <button type="button" class="ext-btn" onclick={copyUrl} title={t('hist.copy_link')}>
          {#if copied}<Check size={14} color="#10b981" />{:else}<Copy size={14} />{/if}
        </button>
        <button type="button" class="ext-btn" onclick={() => item?.webpage_url && openUrl(item.webpage_url)} title={t('pl.open_browser')}>
          <ExternalLink size={14} />
        </button>

        {#if !isDirectFile}
          <button
            type="button"
            class="ext-btn"
            class:active-info={showTrim || hasActiveTrim}
            onclick={() => (showTrim = !showTrim)}
            title={t('search.trim_tip')}
          >
            <Scissors size={14} />
          </button>
        {/if}

        <button
          type="button"
          class="dl-btn"
          onclick={() =>
            onDownload(
              item,
              currentFormat,
              isDirectFile ? [] : Object.keys(selectedSubs).filter((k) => selectedSubs[k]),
              isDirectFile ? { clipStart: '', clipEnd: '' } : { clipStart: itemClipStart.trim(), clipEnd: itemClipEnd.trim() }
            )}
        >
          <Download size={14} />
          <span>{t('card.download')}</span>
        </button>

        {#if onRemove}
          <button
            type="button"
            class="ext-btn remove-card-btn"
            onclick={() => onRemove(item.id)}
            title={t('titlebar.close')}
          >
            <X size={14} />
          </button>
        {/if}
      </div>

      {#if showTrim && !isDirectFile}
        <div class="card-trim-box">
          <input
            type="text"
            bind:value={itemClipStart}
            placeholder={t('search.trim_start')}
          />
          <span class="trim-sep">-</span>
          <input
            type="text"
            bind:value={itemClipEnd}
            placeholder={t('search.trim_end')}
          />
          {#if hasActiveTrim}
            <button
              type="button"
              class="trim-clear-btn"
              onclick={() => {
                itemClipStart = '';
                itemClipEnd = '';
              }}
              title={t('search.clear_trim')}
            >
              <X size={12} />
            </button>
          {/if}
        </div>
      {/if}

      {#if showDescription}
        <div class="desc-box">{isLoadingDesc ? 'Loading description...' : item.description || loadedDescription}</div>
      {/if}
    </div>
  </div>
  {#if showFormatsPanel}
    <div class="formats-drawer">
      {#if isDirectFile}
        <div class="fmt-grid grid-3">
          {#each videoOptions as fmt (fmt.format_id)}
            <label class="fmt-tile" class:checked={selectedVideoId === fmt.format_id}>
              <div class="tile-top">
                <div class="tile-left">
                  <input
                    type="radio"
                    name={`vid-${item.id}`}
                    value={fmt.format_id}
                    bind:group={selectedVideoId}
                  />
                  <span class="res-txt">{fmt.label}</span>
                </div>
                <div class="tile-badges">
                  {#if fmt.is_best}<span class="b-best">Best</span>{/if}
                  {#if fmt.vcodec}<span class="b-codec">{fmt.vcodec}</span>{/if}
                </div>
              </div>
              <div class="tile-bot">
                <span class="size-txt">{formatSize(fmt.filesize_mb) ?? fmt.ext.toUpperCase()}</span>
                <div class="mini-pills">
                  <span class="fps-pill">{fmt.ext.toUpperCase()}</span>
                </div>
              </div>
            </label>
          {/each}
        </div>
      {:else}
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
              class:active={downloadMode === 'audio_only'}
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
      {/if}
    </div>
  {/if}
</div>

<style>
  @import '$lib/styles/MediaCard.css';
</style>
