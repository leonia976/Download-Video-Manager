<script lang="ts">
  import { Search, Copy, Check, FileCode2, ChevronUp, ChevronDown, X } from '@lucide/svelte';
  import { t } from '$lib/i18n.svelte';

  const rawModules = import.meta.glob(
    [
      '/src/**/*.{svelte,ts,css,html}',
      '/src-tauri/src/**/*.rs',
      '/src-tauri/Cargo.toml',
      '/src-tauri/tauri.conf.json',
      '../../../README_it.md',
      '../../../README_en.md'
    ],
    { query: '?raw', import: 'default', eager: true }
  ) as Record<string, string>;

  interface SourceFileEntry {
    path: string;
    label: string;
    content: string;
  }

  function getCategoryTag(path: string): string {
    if (path.endsWith('.rs')) return t('src.cat.rust');
    if (path.endsWith('.svelte')) return t('src.cat.svelte');
    if (path.endsWith('.ts')) return t('src.cat.ts');
    if (path.endsWith('Cargo.toml')) return t('src.cat.cargo');
    if (path.endsWith('tauri.conf.json')) return t('src.cat.tauri');
    if (path.endsWith('.md')) return t('src.cat.md');
    return 'File';
  }



  let files = $derived.by(() => {
    const map = new Map<string, SourceFileEntry>();
    for (const [rawPath, content] of Object.entries(rawModules)) {
      const cleanPath = rawPath.replace(/^(\.\.\/)+/, '').replace(/^\//, '');
      if (!map.has(cleanPath)) {
        map.set(cleanPath, {
          path: cleanPath,
          label: `${cleanPath} (${getCategoryTag(cleanPath)})`,
          content: String(content ?? '')
        });
      }
    }
    return Array.from(map.values()).sort((a, b) => a.path.localeCompare(b.path));
  });






  let selectedPath = $state('src-tauri/src/lib.rs');
  let searchTerm = $state('');
  let searchAllFiles = $state(false);
  let activeMatchIdx = $state(0);
  let copied = $state(false);
  let codeBoxEl: HTMLDivElement | undefined;

  let currentFile = $derived(files.find((f) => f.path === selectedPath) ?? files[0]);
  let lines = $derived((currentFile?.content ?? '').split(/\r?\n/));
  function escapeHtml(str: string): string {
    return str
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;');
  }

  function highlightLine(rawLine: string, filePath: string): string {
    if (!rawLine) return ' ';
    const esc = escapeHtml(rawLine);

    if (filePath.endsWith('.md')) {
      if (/^#{1,6}\s/.test(rawLine)) {
        return `<span class="tok-md-h">${esc}</span>`;
      }
      if (/^\s*```/.test(rawLine)) {
        return `<span class="tok-com">${esc}</span>`;
      }
      return esc
        .replace(/(`[^`]+`)/g, '<span class="tok-str">$1</span>')
        .replace(/(\*\*[^*]+\*\*)/g, '<span class="tok-md-b">$1</span>')
        .replace(/^(\s*[\*\-]\s)/, '<span class="tok-kw">$1</span>');
    }

    if (filePath.endsWith('.json')) {
      return esc
        .replace(/(&quot;[^&]*?&quot;)(\s*:)/g, '<span class="tok-key">$1</span>$2')
        .replace(/:\s*(&quot;[^&]*?&quot;)/g, ': <span class="tok-str">$1</span>');
    }

    if (/^\s*\/\//.test(rawLine)) {
      return `<span class="tok-com">${esc}</span>`;
    }

    return esc
      .replace(/(&quot;[^&]*?&quot;|'[^']*?'|`[^`]*?`)/g, '<span class="tok-str">$1</span>')
      .replace(
        /\b(use|pub|fn|let|mut|const|async|await|return|if|else|match|for|while|loop|struct|enum|impl|mod|crate|self|super|import|export|from|function|type|interface|default|true|false|null|None|Some|Ok|Err)\b/g,
        '<span class="tok-kw">$1</span>'
      )
      .replace(
        /\b(String|str|bool|u8|u16|u32|u64|usize|i32|i64|f64|Vec|Option|Result|Path|PathBuf|AppHandle|Command|Value|number|boolean|void|any|Record)\b/g,
        '<span class="tok-type">$1</span>'
      )
      .replace(/\b([a-zA-Z_][a-zA-Z0-9_]*)(?=\s*\()/g, '<span class="tok-fn">$1</span>');
  }


  let matchingLines = $derived.by(() => {
    const q = searchTerm.trim().toLowerCase();
    if (!q) return [];
    const indices: number[] = [];
    lines.forEach((line, idx) => {
      if (line.toLowerCase().includes(q)) indices.push(idx);
    });
    return indices;
  });

  let globalFileMatches = $derived.by(() => {
    const q = searchTerm.trim().toLowerCase();
    if (!q || !searchAllFiles) return [];
    return files
      .map((f) => {
        const count = f.content
          .split(/\r?\n/)
          .filter((l) => l.toLowerCase().includes(q)).length;
        return { path: f.path, label: f.label, count };
      })
      .filter((r) => r.count > 0);
  });

  function jumpToMatch(direction: 1 | -1) {
    if (matchingLines.length === 0) return;
    activeMatchIdx = (activeMatchIdx + direction + matchingLines.length) % matchingLines.length;
    const lineNo = matchingLines[activeMatchIdx];
    const rowEl = codeBoxEl?.querySelector(`[data-line="${lineNo}"]`) as HTMLElement | null;
    rowEl?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }

  async function copyAllCode() {
    if (!currentFile) return;
    await navigator.clipboard.writeText(currentFile.content);
    copied = true;
    setTimeout(() => (copied = false), 1600);
  }
</script>

<div class="source-page">
  <div class="toolbar">
    <div class="file-picker">
      <span class="lbl">File:</span>
      <select
        bind:value={selectedPath}
        onchange={() => {
          activeMatchIdx = 0;
        }}
      >
        {#each files as f (f.path)}
          <option value={f.path}>{f.label}</option>
        {/each}
      </select>
    </div>

    <div class="search-wrap">
      <Search size={14} color="#71717a" />
      <input
        type="text"
        bind:value={searchTerm}
        oninput={() => (activeMatchIdx = 0)}
        onkeydown={(e) => e.key === 'Enter' && jumpToMatch(e.shiftKey ? -1 : 1)}
        placeholder={t('src.search_ph')}
      />
      {#if searchTerm}
        <span class="match-count">
          {matchingLines.length > 0 ? `${activeMatchIdx + 1}/${matchingLines.length}` : '0'}
        </span>
        <button type="button" class="nav-btn" onclick={() => jumpToMatch(-1)} title={t('src.prev_match')}>
          <ChevronUp size={13} />
        </button>
        <button type="button" class="nav-btn" onclick={() => jumpToMatch(1)} title={t('src.next_match')}>
          <ChevronDown size={13} />
        </button>
        <button
          type="button"
          class="nav-btn clear-btn"
          onclick={() => {
            searchTerm = '';
            activeMatchIdx = 0;
          }}
          title={t('search.clear_search')}
        >
          <X size={13} />
        </button>
      {/if}

      <label class="scope-chk" title={t('src.all_files_tip')}>
        <input type="checkbox" bind:checked={searchAllFiles} />
        <span>{t('src.all_files')}</span>
      </label>
    </div>

    <button type="button" class="copy-all-btn" onclick={copyAllCode}>
      {#if copied}
        <Check size={14} />
        <span>{t('src.copied')}</span>
      {:else}
        <Copy size={14} />
        <span>{t('src.copy_all')}</span>
      {/if}
    </button>
  </div>

  {#if searchAllFiles && searchTerm.trim() && globalFileMatches.length > 0}
    <div class="global-hits">
      {#each globalFileMatches as hit (hit.path)}
        <button
          type="button"
          class="hit-pill"
          class:active={hit.path === selectedPath}
          onclick={() => {
            selectedPath = hit.path;
            activeMatchIdx = 0;
            setTimeout(() => jumpToMatch(1), 50);
          }}
        >
          <FileCode2 size={12} />
          <span>{hit.path}</span>
          <strong>({hit.count})</strong>
        </button>
      {/each}
    </div>
  {/if}

  <div class="code-container" bind:this={codeBoxEl}>
    {#each lines as line, idx (idx)}
      {@const isMatch =
        searchTerm.trim() !== '' && line.toLowerCase().includes(searchTerm.trim().toLowerCase())}
      {@const isActiveMatch = isMatch && matchingLines[activeMatchIdx] === idx}
      <div
        class="code-row"
        class:match={isMatch}
        class:active-match={isActiveMatch}
        data-line={idx}
      >
        <span class="line-no">{idx + 1}</span>
        <span class="line-txt">{@html highlightLine(line, currentFile?.path ?? '')}</span>
      </div>

    {/each}
  </div>
</div>

<style>
  @import '$lib/styles/SourceViewerPage.css';
</style>

