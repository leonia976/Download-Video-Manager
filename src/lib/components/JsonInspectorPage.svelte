<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import {
    Play,
    Trash2,
    Copy,
    Check,
    Download,
    Code2,
    Table,
    X,
    ClipboardPaste,
    Film,
    Music
  } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    onDownloadWithFormat
  }: {
    onDownloadWithFormat: (
      url: string,
      formatId: string,
      title?: string,
      thumbnail?: string,
      customLabel?: string
    ) => void;
  } = $props();

  const STORAGE_URL_KEY = 'dvm_inspector_last_url';
  const STORAGE_CODE_KEY = 'dvm_inspector_last_code';
  const SESSION_JSON_KEY = 'dvm_inspector_last_json';

  const initialRaw =
    typeof sessionStorage !== 'undefined' ? sessionStorage.getItem(SESSION_JSON_KEY) || '' : '';

  let url = $state(typeof localStorage !== 'undefined' ? localStorage.getItem(STORAGE_URL_KEY) || '' : '');
  let mode = $state<'single' | 'playlist'>('single');
  let loading = $state(false);
  let errorMsg = $state('');
  let rawJson = $state(initialRaw);
  let parsedData = $state<any>(
    (() => {
      try {
        return initialRaw ? JSON.parse(initialRaw) : null;
      } catch {
        return null;
      }
    })()
  );
  let viewMode = $state<'table' | 'json'>('table');
  let formatCode = $state(typeof localStorage !== 'undefined' ? localStorage.getItem(STORAGE_CODE_KEY) || '' : '');
  let copiedJson = $state(false);

  $effect(() => {
    try {
      localStorage.setItem(STORAGE_URL_KEY, url);
    } catch {}
  });

  $effect(() => {
    try {
      localStorage.setItem(STORAGE_CODE_KEY, formatCode);
    } catch {}
  });

  $effect(() => {
    try {
      if (rawJson) {
        sessionStorage.setItem(SESSION_JSON_KEY, rawJson);
      } else {
        sessionStorage.removeItem(SESSION_JSON_KEY);
      }
    } catch {}
  });

  let selectedIds = $derived(
    formatCode
      .split('+')
      .map((s) => s.trim())
      .filter(Boolean)
  );

  let formatsList = $derived.by(() => {
    if (!parsedData) return [];
    if (Array.isArray(parsedData.formats)) return parsedData.formats;
    if (Array.isArray(parsedData.entries) && parsedData.entries[0]?.formats) {
      return parsedData.entries[0].formats;
    }
    return [];
  });

  let videoFormats = $derived.by(() => {
    return formatsList
      .filter((f: any) => f.vcodec && f.vcodec !== 'none')
      .slice()
      .sort((a: any, b: any) => {
        const hDiff = (Number(b.height) || 0) - (Number(a.height) || 0);
        if (hDiff !== 0) return hDiff;
        const fpsDiff = (Number(b.fps) || 0) - (Number(a.fps) || 0);
        if (fpsDiff !== 0) return fpsDiff;
        return (Number(b.tbr) || 0) - (Number(a.tbr) || 0);
      });
  });

  let audioFormats = $derived.by(() => {
    return formatsList
      .filter((f: any) => (!f.vcodec || f.vcodec === 'none') && f.acodec && f.acodec !== 'none')
      .slice()
      .sort((a: any, b: any) => (Number(b.abr || b.tbr) || 0) - (Number(a.abr || a.tbr) || 0));
  });

  let selectionStatus = $derived.by(() => {
    if (!selectedIds.length || !formatsList.length) return null;
    let hasV = false;
    let hasA = false;

    for (const id of selectedIds) {
      const fmt = formatsList.find((item: any) => String(item.format_id) === id);
      if (!fmt) continue;
      if (fmt.vcodec && fmt.vcodec !== 'none') hasV = true;
      if (fmt.acodec && fmt.acodec !== 'none') hasA = true;
    }

    if (hasV && hasA) return 'complete';
    if (hasV && !hasA) return 'video-only';
    if (!hasV && hasA) return 'audio-only';
    return null;
  });

  const KNOWN_YT_FORMATS: Record<string, string> = {
    '160': '144P AVC1',
    '278': '144P VP9',
    '394': '144P AV1',
    '133': '240P AVC1',
    '242': '240P VP9',
    '395': '240P AV1',
    '134': '360P AVC1',
    '243': '360P VP9',
    '396': '360P AV1',
    '18': '360P MP4',
    '135': '480P AVC1',
    '244': '480P VP9',
    '397': '480P AV1',
    '136': '720P AVC1',
    '298': '720P60 AVC1',
    '247': '720P VP9',
    '302': '720P60 VP9',
    '398': '720P AV1',
    '22': '720P MP4',
    '137': '1080P AVC1',
    '299': '1080P60 AVC1',
    '248': '1080P VP9',
    '303': '1080P60 VP9',
    '399': '1080P AV1',
    '271': '1440P VP9',
    '308': '1440P60 VP9',
    '400': '1440P AV1',
    '313': '2160P VP9',
    '315': '2160P60 VP9',
    '401': '2160P AV1',
    '571': '4320P AV1',
    '139': 'M4A 48k',
    '140': 'M4A 128k',
    '141': 'M4A 256k',
    '249': 'OPUS 50k',
    '250': 'OPUS 70k',
    '251': 'OPUS 160k'
  };

  let selectedFormatLabel = $derived.by(() => {
    if (!selectedIds.length) return formatCode.trim();
    const labels: string[] = [];

    for (const id of selectedIds) {
      const fmt = formatsList.find((item: any) => String(item.format_id) === id);
      if (fmt) {
        const hasV = fmt.vcodec && fmt.vcodec !== 'none';
        const hasA = fmt.acodec && fmt.acodec !== 'none';
        if (hasV) {
          const res = fmt.height ? `${fmt.height}P` : (fmt.resolution || '').toUpperCase();
          const vc = String(fmt.vcodec).split('.')[0].toUpperCase();
          labels.push([res, vc].filter(Boolean).join(' '));
          continue;
        } else if (hasA) {
          const ac = String(fmt.acodec).split('.')[0].toUpperCase();
          const br = fmt.abr || fmt.tbr ? `${Math.round(fmt.abr || fmt.tbr)}k` : '';
          labels.push([ac, br].filter(Boolean).join(' '));
          continue;
        }
      }
      labels.push(KNOWN_YT_FORMATS[id] || id);
    }

    return labels.length > 0 ? labels.join(' + ') : formatCode.trim();
  });




  function formatBytes(bytes?: number | null): string {
    if (!bytes || bytes <= 0) return '-';
    const mb = bytes / (1024 * 1024);
    if (mb >= 1024) return `${(mb / 1024).toFixed(2)} GB`;
    return `${mb.toFixed(2)} MB`;
  }

  function formatVideoCodec(raw?: string): string {
    if (!raw || raw === 'none') return '-';
    const c = raw.toLowerCase();
    if (c.startsWith('av01')) return `AV1 (${raw})`;
    if (c.startsWith('vp9') || c.startsWith('vp09')) return `VP9 (${raw})`;
    if (c.startsWith('avc1')) return `H.264 (${raw})`;
    if (c.startsWith('hev1') || c.startsWith('hvc1')) return `HEVC (${raw})`;
    return raw;
  }

  function formatAudioCodec(raw?: string): string {
    if (!raw || raw === 'none') return '-';
    const c = raw.toLowerCase();
    if (c.startsWith('mp4a')) return `AAC (${raw})`;
    if (c === 'opus') return 'OPUS';
    return raw.toUpperCase();
  }
  function toggleFormatId(fmt: any) {
    const id = String(fmt.format_id);
    const parts = formatCode
      .split('+')
      .map((s) => s.trim())
      .filter(Boolean);

    if (parts.includes(id)) {
      formatCode = parts.filter((p) => p !== id).join('+');
      return;
    }

    const hasVideo = fmt.vcodec && fmt.vcodec !== 'none';
    const hasAudio = fmt.acodec && fmt.acodec !== 'none';

    if (hasVideo && hasAudio) {
      formatCode = id;
      return;
    }

    let videoId = '';
    let audioId = '';

    for (const existingId of parts) {
      const existingFmt = formatsList.find((item: any) => String(item.format_id) === existingId);
      if (!existingFmt) continue;
      const exV = existingFmt.vcodec && existingFmt.vcodec !== 'none';
      const exA = existingFmt.acodec && existingFmt.acodec !== 'none';

      if (exV && !exA) videoId = existingId;
      if (exA && !exV) audioId = existingId;
    }

    if (hasVideo) videoId = id;
    if (hasAudio) audioId = id;

    formatCode = [videoId, audioId].filter(Boolean).join('+');
  }

  async function pasteFromClipboard() {
    try {
      const clip = await invoke<string>('read_clipboard_text');
      if (clip && clip.trim()) {
        url = clip.trim();
        return;
      }
    } catch {}
    try {
      const clipWeb = await navigator.clipboard.readText();
      if (clipWeb && clipWeb.trim()) {
        url = clipWeb.trim();
      }
    } catch {}
  }

  function getBestThumbnail(data: any, rawUrl: string): string {
    if (data?.thumbnail) return data.thumbnail;
    if (Array.isArray(data?.thumbnails) && data.thumbnails.length > 0) {
      const last = data.thumbnails[data.thumbnails.length - 1];
      if (last?.url) return last.url;
    }
    if (Array.isArray(data?.entries) && data.entries.length > 0) {
      const first = data.entries[0];
      if (first?.thumbnail) return first.thumbnail;
      if (Array.isArray(first?.thumbnails) && first.thumbnails.length > 0) {
        return first.thumbnails[first.thumbnails.length - 1]?.url || '';
      }
    }
    // Fallback immediato per YouTube anche se non hai premuto "-j" prima
    const ytMatch = rawUrl.match(
      /(?:youtube\.com\/(?:watch\?v=|shorts\/|embed\/|live\/)|youtu\.be\/)([a-zA-Z0-9_-]{11})/i
    );
    if (ytMatch?.[1]) {
      const host = ['i', 'ytimg', 'com'].join('.');
     return 'https:' + '//' + host + '/vi/' + ytMatch[1] + '/hqdefault.jpg';
    }
    return '';
  }

  async function runInspect() {
    const cleanUrl = url.trim();
    if (!cleanUrl || loading) return;
    loading = true;
    errorMsg = '';
    try {
      const res = await invoke<string>('inspect_raw_json', {
        url: cleanUrl,
        playlist: mode === 'playlist'
      });
      const obj = JSON.parse(res);
      parsedData = obj;
      rawJson = JSON.stringify(obj, null, 2);
    } catch (e: any) {
      errorMsg = String(e);
      parsedData = null;
      rawJson = '';
    } finally {
      loading = false;
    }
  }

  function clearAll() {
    url = '';
    rawJson = '';
    parsedData = null;
    errorMsg = '';
    formatCode = '';
    try {
      sessionStorage.removeItem(SESSION_JSON_KEY);
    } catch {}
  }

  async function copyFullJson() {
    if (!rawJson) return;
    await navigator.clipboard.writeText(rawJson);
    copiedJson = true;
    setTimeout(() => (copiedJson = false), 1500);
  }

  function highlightJson(jsonStr: string): string {
    const esc = jsonStr
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;');
    return esc.replace(
      /("(\\u[a-zA-Z0-9]{4}|\\[^u]|[^\\"])*"(\s*:)?|\b(true|false|null)\b|-?\d+(?:\.\d*)?(?:[eE][+-]?\d+)?)/g,
      (match) => {
        let cls = 'j-num';
        if (/^"/.test(match)) {
          cls = /:$/.test(match) ? 'j-key' : 'j-str';
        } else if (/true|false|null/.test(match)) {
          cls = 'j-bool';
        }
        return `<span class="${cls}">${match}</span>`;
      }
    );
  }
</script>
<div class="inspector-page">
  <div class="insp-card">
    <div class="insp-top-head">
      <div class="insp-lbl">{t('insp.url_label')}</div>
      <div class="insp-controls">
        <select class="insp-select" bind:value={mode}>
          <option value="single">{t('insp.mode_single')}</option>
          <option value="playlist">{t('insp.mode_playlist')}</option>
        </select>
        <button class="insp-btn" onclick={clearAll} title={t('insp.clear_tip')}>
          <Trash2 size={13} />
          <span>{t('insp.clear')}</span>
        </button>
      </div>
    </div>

    <div class="insp-input-row">
      <div class="insp-url-box">
        <input
          class="insp-url-input"
          type="text"
          autocomplete="off"
          spellcheck="false"
          bind:value={url}
          placeholder="https://youtube.com..."
          onkeydown={(e) => e.key === 'Enter' && runInspect()}
        />
        {#if url}
          <button
            type="button"
            class="insp-inner-btn clear"
            onclick={() => (url = '')}
            title={t('search.clear_search')}
          >
            <X size={14} />
          </button>
        {/if}
        <button
          type="button"
          class="insp-inner-btn paste"
          onclick={pasteFromClipboard}
          title={t('search.analyze_btn')}
        >
          <ClipboardPaste size={14} />
        </button>
      </div>

      <button class="insp-btn tall" onclick={runInspect} disabled={loading || !url.trim()}>
        <Play size={14} />
        <span>{loading ? t('insp.running') : mode === 'playlist' ? t('insp.run_J') : t('insp.run_j')}</span>
      </button>
    </div>

    <div class="code-f-bar">
      <span class="code-f-tag">{t('insp.code_label')}</span>
      <input
        class="code-f-input"
        type="text"
        bind:value={formatCode}
        placeholder={t('insp.code_ph')}
      />

      {#if selectionStatus === 'video-only'}
        <span class="code-status-pill warn" title="Video stream only (no audio track selected)">
          {t('card.mode.video_only')}
        </span>
      {:else if selectionStatus === 'audio-only'}
        <span class="code-status-pill info">
          {t('card.mode.audio_only')}
        </span>
      {:else if selectionStatus === 'complete'}
        <span class="code-status-pill ok">
          Video + Audio
        </span>
      {/if}
      {#if formatCode.trim()}
        <button class="insp-btn" onclick={() => (formatCode = '')} title={t('insp.code_clear_tip')}>
          <Trash2 size={13} />
        </button>
      {/if}
      <button
        class="insp-btn"
        disabled={!url.trim() || !formatCode.trim()}
        onclick={() =>
          onDownloadWithFormat(
            url.trim(),
            formatCode.trim(),
            parsedData?.title || parsedData?.entries?.[0]?.title,
            getBestThumbnail(parsedData, url.trim()),
            selectedFormatLabel
          )}
      >
        <Download size={13} />
        <span>{t('insp.dl_with_f')}</span>
      </button>
    </div>
  </div>

  {#if errorMsg}
    <div class="err-banner">{errorMsg}</div>
  {/if}

  {#if parsedData}
    <div class="insp-card flex-fill">
      <div class="insp-top-head">
        <div class="insp-lbl">
          {t('insp.extracted')}
          {#if parsedData.extractor_key}
            <span>({parsedData.extractor_key.toLowerCase()})</span>
          {/if}
        </div>
        <div class="insp-controls">
          {#if viewMode === 'json'}
            <button class="insp-btn" onclick={copyFullJson}>
              {#if copiedJson}
                <Check size={13} />
                <span>{t('insp.copied')}</span>
              {:else}
                <Copy size={13} />
                <span>{t('insp.copy_json')}</span>
              {/if}
            </button>
          {/if}
          <button
            class="insp-btn"
            onclick={() => (viewMode = viewMode === 'table' ? 'json' : 'table')}
          >
            {#if viewMode === 'table'}
              <Code2 size={13} />
              <span>{t('insp.show_json')}</span>
            {:else}
              <Table size={13} />
              <span>{t('insp.show_table')}</span>
            {/if}
          </button>
        </div>
      </div>


      {#if viewMode === 'table'}
        <div class="table-wrap split-tables">
          {#if videoFormats.length > 0}
            <div class="stream-section">
              <div class="stream-section-head">
                <Film size={14} />
                <span>{t('card.tab.video')}</span>
                <span class="stream-badge">{videoFormats.length}</span>
              </div>
              <table class="fmt-table">
                <thead>
                  <tr>
                    <th>{t('insp.col.id')}</th>
                    <th>{t('insp.col.res')}</th>
                    <th>{t('insp.col.fps')}</th>
                    <th>{t('insp.col.ext')}</th>
                    <th>{t('insp.col.vcodec')}</th>
                    <th>{t('insp.col.bitrate')}</th>
                    <th>{t('insp.col.size')}</th>
                    <th>{t('insp.col.note')}</th>
                  </tr>
                </thead>
                <tbody>
                  {#each videoFormats as f (f.format_id)}
                    {@const isActive = selectedIds.includes(String(f.format_id))}
                    {@const isHdr = String(f.dynamic_range || '').toUpperCase().includes('HDR')}
                    {@const hasEmbeddedAudio = f.acodec && f.acodec !== 'none'}
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <tr class:row-selected={isActive} onclick={() => toggleFormatId(f)}>
                      <td>
                        <button type="button" class="id-pill-btn" class:active={isActive}>
                          {f.format_id}
                        </button>
                      </td>
                      <td>
                        <span class="res-strong">{f.height ? `${f.height}p` : f.resolution || '-'}</span>
                        {#if isHdr}<span class="mini-tag hdr">HDR</span>{/if}
                        {#if hasEmbeddedAudio}<span class="mini-tag va">V+A</span>{/if}
                      </td>
                      <td>{f.fps ? `${Math.round(f.fps)}` : '-'}</td>
                      <td><span class="ext-tag">{(f.ext || '-').toUpperCase()}</span></td>
                      <td class="mono-cell">{formatVideoCodec(f.vcodec)}</td>
                      <td>{f.tbr ? `${Math.round(f.tbr)} kbps` : '-'}</td>
                      <td>{formatBytes(f.filesize || f.filesize_approx)}</td>
                      <td class="note-cell">{f.format_note || '-'}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}

          {#if audioFormats.length > 0}
            <div class="stream-section">
              <div class="stream-section-head audio">
                <Music size={14} />
                <span>{t('card.tab.audio')}</span>
                <span class="stream-badge">{audioFormats.length}</span>
              </div>
              <table class="fmt-table">
                <thead>
                  <tr>
                    <th>{t('insp.col.id')}</th>
                    <th>{t('insp.col.bitrate')}</th>
                    <th>{t('insp.col.ext')}</th>
                    <th>{t('insp.col.acodec')}</th>
                    <th>{t('insp.col.size')}</th>
                    <th>{t('insp.col.note')}</th>
                  </tr>
                </thead>
                <tbody>
                  {#each audioFormats as f (f.format_id)}
                    {@const isActive = selectedIds.includes(String(f.format_id))}
                    {@const isDrc = String(f.format_id).toLowerCase().includes('drc') || String(f.format_note || '').toUpperCase().includes('DRC')}
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <tr class:row-selected={isActive} onclick={() => toggleFormatId(f)}>
                      <td>
                        <button type="button" class="id-pill-btn" class:active={isActive}>
                          {f.format_id}
                        </button>
                      </td>
                      <td>
                        <span class="res-strong">{f.abr || f.tbr ? `${Math.round(f.abr || f.tbr)} kbps` : '-'}</span>
                        {#if f.language}<span class="mini-tag lang">{String(f.language).toUpperCase()}</span>{/if}
                        {#if isDrc}<span class="mini-tag drc">DRC</span>{/if}
                      </td>
                      <td><span class="ext-tag">{(f.ext || '-').toUpperCase()}</span></td>
                      <td class="mono-cell">{formatAudioCodec(f.acodec)}</td>
                      <td>{formatBytes(f.filesize || f.filesize_approx)}</td>
                      <td class="note-cell">{f.format_note || '-'}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
        </div>
      {:else}
        <pre class="json-pre">{@html highlightJson(rawJson)}</pre>
      {/if}
    </div>
  {/if}
</div>

<style>
  @import '$lib/styles/JsonInspectorPage.css';

  .table-wrap.split-tables {
    display: flex !important;
    flex-direction: column !important;
    gap: 18px;
    overflow-y: auto !important;
    max-height: 100%;
    padding-right: 4px;
  }

  .stream-section {
    flex-shrink: 0;
    border: 1px solid var(--border-main);
    border-radius: 8px;
    overflow-x: auto;
    background: var(--bg-surface);
  }

  .stream-section-head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    background: rgba(56, 189, 248, 0.08);
    border-bottom: 1px solid var(--border-main);
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--accent, #38bdf8);
  }

  .stream-section-head.audio {
    background: rgba(16, 185, 129, 0.08);
    color: #10b981;
  }

  :global([data-theme='light']) .stream-section-head {
    background: #e0f2fe;
    color: #0369a1;
  }

  :global([data-theme='light']) .stream-section-head.audio {
    background: #d1fae5;
    color: #047857;
  }

  .stream-badge {
    padding: 1px 7px;
    border-radius: 999px;
    font-size: 11px;
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-primary);
  }

  :global([data-theme='light']) .stream-badge {
    background: rgba(0, 0, 0, 0.08);
  }

  .fmt-table tbody tr {
    cursor: pointer;
    transition: background-color 0.12s ease;
  }

  .fmt-table tbody tr.row-selected {
    background: rgba(56, 189, 248, 0.12);
  }

  .res-strong {
    font-weight: 700;
    color: var(--text-primary);
  }

  .ext-tag {
    font-size: 11px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 4px;
    background: var(--bg-input);
    color: var(--text-secondary);
  }

  .mono-cell {
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .note-cell {
    color: var(--text-muted);
    font-size: 12px;
  }

  .mini-tag {
    display: inline-block;
    margin-left: 6px;
    padding: 1px 6px;
    border-radius: 4px;
    font-size: 10px;
    font-weight: 700;
    vertical-align: middle;
    border: 1px solid transparent;
  }

  .mini-tag.hdr {
    background: rgba(245, 158, 11, 0.2);
    color: #fbbf24;
    border-color: rgba(245, 158, 11, 0.35);
  }

  .mini-tag.va {
    background: rgba(16, 185, 129, 0.2);
    color: #34d399;
    border-color: rgba(16, 185, 129, 0.35);
  }

  .mini-tag.lang {
    background: rgba(56, 189, 248, 0.2);
    color: #38bdf8;
    border-color: rgba(56, 189, 248, 0.35);
  }

  .mini-tag.drc {
    background: rgba(168, 85, 247, 0.2);
    color: #c084fc;
    border-color: rgba(168, 85, 247, 0.35);
  }

  :global([data-theme='light']) .mini-tag.hdr {
    background: #fef3c7;
    color: #92400e;
    border-color: #f59e0b;
  }

  :global([data-theme='light']) .mini-tag.va {
    background: #d1fae5;
    color: #065f46;
    border-color: #10b981;
  }

  :global([data-theme='light']) .mini-tag.lang {
    background: #e0f2fe;
    color: #075985;
    border-color: #38bdf8;
  }

  :global([data-theme='light']) .mini-tag.drc {
    background: #f3e8ff;
    color: #6b21a8;
    border-color: #a855f7;
  }
</style>

