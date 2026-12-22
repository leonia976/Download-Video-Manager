<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Play, Trash2, Copy, Check, Download, Code2, Table, X, ClipboardPaste } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  let {
    onDownloadWithFormat
  }: {
    onDownloadWithFormat: (url: string, formatId: string, title?: string, thumbnail?: string) => void;
  } = $props();

  const STORAGE_URL_KEY = 'dvm_inspector_last_url';
  const STORAGE_CODE_KEY = 'dvm_inspector_last_code';

  let url = $state(typeof localStorage !== 'undefined' ? localStorage.getItem(STORAGE_URL_KEY) || '' : '');
  let mode = $state<'single' | 'playlist'>('single');
  let loading = $state(false);
  let errorMsg = $state('');
  let rawJson = $state('');
  let parsedData = $state<any>(null);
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

  function formatBytes(bytes?: number | null): string {
    if (!bytes || bytes <= 0) return '-';
    const mb = bytes / (1024 * 1024);
    if (mb >= 1024) return `${(mb / 1024).toFixed(2)} GB`;
    return `${mb.toFixed(2)} MB`;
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
            title="Cancella URL"
          >
            <X size={14} />
          </button>
        {/if}
        <button
          type="button"
          class="insp-inner-btn paste"
          onclick={pasteFromClipboard}
          title="Incolla dagli appunti"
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
        <span class="code-status-pill warn" title="Nessuna traccia audio selezionata: il video sarà muto">
          Solo Video (Muto)
        </span>
      {:else if selectionStatus === 'audio-only'}
        <span class="code-status-pill info">
          Solo Audio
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
            parsedData?.title,
            parsedData?.thumbnail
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
        <div class="table-wrap">
          <table class="fmt-table">
            <thead>
              <tr>
                <th>{t('insp.col.id')}</th>
                <th>{t('insp.col.ext')}</th>
                <th>{t('insp.col.res')}</th>
                <th>{t('insp.col.fps')}</th>
                <th>{t('insp.col.vcodec')}</th>
                <th>{t('insp.col.acodec')}</th>
                <th>{t('insp.col.bitrate')}</th>
                <th>{t('insp.col.size')}</th>
                <th>{t('insp.col.note')}</th>
              </tr>
            </thead>
            <tbody>
              {#each formatsList as f (f.format_id)}
                <tr>
                  <td>
                    <button
                      class="id-pill-btn"
                      class:active={selectedIds.includes(String(f.format_id))}
                      onclick={() => toggleFormatId(f)}
                    >
                      {f.format_id}
                    </button>
                  </td>
                  <td>{f.ext || '-'}</td>
                  <td>{f.resolution || (f.vcodec === 'none' ? 'audio only' : '-')}</td>
                  <td>{f.fps ?? '-'}</td>
                  <td>{f.vcodec || 'none'}</td>
                  <td>{f.acodec || 'none'}</td>
                  <td>{f.tbr ? `${Math.round(f.tbr)}k` : '-'}</td>
                  <td>{formatBytes(f.filesize || f.filesize_approx)}</td>
                  <td>{f.format_note || '-'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else}
        <pre class="json-pre">{@html highlightJson(rawJson)}</pre>
      {/if}
    </div>
  {/if}
</div>

<style>
  @import '$lib/styles/JsonInspectorPage.css';
</style>
