<script lang="ts">
import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import {
    FileText,
    ClipboardPaste,
    ChevronUp,
    ChevronDown,
    Info,
    Search,
    X
  } from '@lucide/svelte';

  export interface CookieSet {
    id: string;
    name: string;
    sourceLabel: string;
    content: string;
    enabled: boolean;
    updatedAt: string;
  }

  let {
    cookiesSource = $bindable('none'),
    cookiesFile = $bindable('')
  }: {
    cookiesSource: string;
    cookiesFile: string;
  } = $props();

  const SETS_KEY = 'dvm_cookie_sets_v1';
  const DISABLED_DOMAINS_KEY = 'dvm_cookie_disabled_domains_v1';

  let subTab = $state<'sets' | 'sites'>('sets');
  let addPanelOpen = $state(true);
  let domainSearch = $state('');

  let cookieSets = $state<CookieSet[]>(loadInitialSets());
  let disabledDomains = $state<Record<string, boolean>>(loadDisabledDomains());

  let editingSetId = $state<string | null>(null);
  let editorText = $state('');

  function loadInitialSets(): CookieSet[] {
    try {
      const raw = localStorage.getItem(SETS_KEY);
      if (raw) return JSON.parse(raw);
    } catch {}
    return [];
  }

  function loadDisabledDomains(): Record<string, boolean> {
    try {
      const raw = localStorage.getItem(DISABLED_DOMAINS_KEY);
      if (raw) return JSON.parse(raw);
    } catch {}
    return {};
  }

  function parseNetscapeLines(text: string) {
    const valid: {
      raw: string;
      domain: string;
      cleanDomain: string;
      expires: number;
    }[] = [];

    for (const line of text.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed) continue;
      if (trimmed.startsWith('#') && !trimmed.startsWith('#HttpOnly_')) continue;

      const isHttpOnly = trimmed.startsWith('#HttpOnly_');
      const normalized = isHttpOnly ? trimmed.slice('#HttpOnly_'.length) : trimmed;

      // Supporta sia tabulazioni (\t) sia spazi multipli, ricostruendo sempre 7 campi separati da \t per yt-dlp
      const parts = normalized.includes('\t')
        ? normalized.split('\t')
        : normalized.split(/\s+/);

      if (parts.length >= 7) {
        const domain = parts[0].trim();
        const cleanDomain = domain.replace(/^\.+/, '').toLowerCase();
        const expires = parseInt(parts[4], 10) || 0;
        const tabLine = `${isHttpOnly ? '#HttpOnly_' : ''}${parts.slice(0, 7).join('\t')}`;
        valid.push({ raw: tabLine, domain, cleanDomain, expires });
      }
    }
    return valid;
  }

  onMount(() => {
    syncToDiskAndSettings();
  });


  let editingSet = $derived(cookieSets.find((s) => s.id === editingSetId) || null);
  let editorCookieCount = $derived(parseNetscapeLines(editorText).length);

  let siteRows = $derived.by(() => {
    const map = new Map<
      string,
      { domain: string; origin: string; count: number; maxExpiry: number }
    >();

    for (const s of cookieSets) {
      if (!s.enabled) continue;
      for (const item of parseNetscapeLines(s.content)) {
        if (!item.cleanDomain) continue;
        const prev = map.get(item.cleanDomain);
        if (prev) {
          prev.count += 1;
          if (item.expires > prev.maxExpiry) prev.maxExpiry = item.expires;
        } else {
          map.set(item.cleanDomain, {
            domain: item.cleanDomain,
            origin: s.name,
            count: 1,
            maxExpiry: item.expires
          });
        }
      }
    }

    const q = domainSearch.trim().toLowerCase();
    return Array.from(map.values()).filter((r) => !q || r.domain.includes(q));
  });

  function formatExpiry(ts: number): string {
    if (!ts || ts <= 0) return 'Sessione';
    const d = new Date(ts * 1000);
    if (isNaN(d.getTime())) return '-';
    return d.toISOString().slice(0, 10);
  }

  function nowTime(): string {
    return new Date().toLocaleTimeString('it-IT', { hour: '2-digit', minute: '2-digit' });
  }

  async function syncToDiskAndSettings() {
    try {
      localStorage.setItem(SETS_KEY, JSON.stringify(cookieSets));
      localStorage.setItem(DISABLED_DOMAINS_KEY, JSON.stringify(disabledDomains));
    } catch {}

    const activeLines: string[] = ['# Netscape HTTP Cookie File'];
    for (const s of cookieSets) {
      if (!s.enabled) continue;
      for (const item of parseNetscapeLines(s.content)) {
        if (!disabledDomains[item.cleanDomain]) {
          activeLines.push(item.raw);
        }
      }
    }

    if (activeLines.length > 1) {
      try {
        const baseDir = await invoke<string>('get_default_download_dir');
        const sep = baseDir.includes('\\') ? '\\' : '/';
        const targetPath = `${baseDir}${sep}dvm_active_cookies.txt`;
        await invoke('save_text_file', {
          destPath: targetPath,
          content: activeLines.join('\n') + '\n'
        });
        cookiesSource = 'file';
        cookiesFile = targetPath;

        const savedRaw = localStorage.getItem('dvm_settings');
        if (savedRaw) {
          const parsed = JSON.parse(savedRaw);
          parsed.cookies_source = 'file';
          parsed.cookies_file = targetPath;
          localStorage.setItem('dvm_settings', JSON.stringify(parsed));
          window.dispatchEvent(new Event('dvm-settings-updated'));
        }
      } catch (e) {
        console.error('Failed to sync active cookies:', e);
      }
    } else if (cookiesSource === 'file') {
      cookiesSource = 'none';
      cookiesFile = '';
    }
  }


  async function importCookieFile() {
    try {
      const selected = await openDialog({
        multiple: false,
        filters: [{ name: 'Netscape Cookies', extensions: ['txt'] }],
        title: 'Importa file cookies.txt'
      });
      if (typeof selected === 'string' && selected) {
        const content = await invoke<string>('read_text_file', { sourcePath: selected });
        const fileName = selected.split(/[/\\]/).pop() || 'cookies.txt';
        const newSet: CookieSet = {
          id: crypto.randomUUID(),
          name: fileName,
          sourceLabel: 'File',
          content,
          enabled: true,
          updatedAt: nowTime()
        };
        cookieSets = [newSet, ...cookieSets];
        await syncToDiskAndSettings();
      }
    } catch (e) {
      alert('Errore lettura file: ' + String(e));
    }
  }

  async function pasteFromClipboard() {
    let text = '';
    try {
      text = await invoke<string>('read_clipboard_text');
    } catch {}
    if (!text) {
      try {
        text = await navigator.clipboard.readText();
      } catch {}
    }

    const parsed = parseNetscapeLines(text || '');
    const firstDomain = parsed[0]?.cleanDomain || 'pasted';
    const newSet: CookieSet = {
      id: crypto.randomUUID(),
      name: `${firstDomain}_cookies.txt`,
      sourceLabel: 'Appunti',
      content: text || '',
      enabled: true,
      updatedAt: nowTime()
    };
    cookieSets = [newSet, ...cookieSets];
    editingSetId = newSet.id;
    editorText = newSet.content;
    await syncToDiskAndSettings();
  }

  function selectBrowser(browser: string) {
    if (cookiesSource === browser) {
      cookiesSource = 'none';
    } else {
      cookiesSource = browser;
    }
  }

  function startEdit(setItem: CookieSet) {
    editingSetId = setItem.id;
    editorText = setItem.content;
  }

  async function saveEdit() {
    if (!editingSetId) return;
    cookieSets = cookieSets.map((s) =>
      s.id === editingSetId ? { ...s, content: editorText, updatedAt: nowTime() } : s
    );
    editingSetId = null;
    await syncToDiskAndSettings();
  }

  function restoreEdit() {
    if (!editingSet) return;
    editorText = editingSet.content;
  }

  async function removeSet(id: string) {
    cookieSets = cookieSets.filter((s) => s.id !== id);
    if (editingSetId === id) editingSetId = null;
    await syncToDiskAndSettings();
  }

  async function moveSet(index: number, delta: number) {
    const target = index + delta;
    if (target < 0 || target >= cookieSets.length) return;
    const copy = [...cookieSets];
    const [moved] = copy.splice(index, 1);
    copy.splice(target, 0, moved);
    cookieSets = copy;
    await syncToDiskAndSettings();
  }

  async function toggleSetEnabled(id: string) {
    cookieSets = cookieSets.map((s) => (s.id === id ? { ...s, enabled: !s.enabled } : s));
    await syncToDiskAndSettings();
  }

  async function toggleDomainEnabled(domain: string) {
    disabledDomains = {
      ...disabledDomains,
      [domain]: !disabledDomains[domain]
    };
    await syncToDiskAndSettings();
  }
</script>
<div class="cookies-wrap">
  <div class="cookies-subtabs">
    <button
      type="button"
      class="c-subtab"
      class:active={subTab === 'sets'}
      onclick={() => {
        subTab = 'sets';
        editingSetId = null;
      }}
    >
      Set ({cookieSets.length})
    </button>
    <button
      type="button"
      class="c-subtab"
      class:active={subTab === 'sites'}
      onclick={() => {
        subTab = 'sites';
        editingSetId = null;
      }}
    >
      Siti ({siteRows.length})
    </button>
  </div>

  {#if editingSet}
    <div class="c-editor-head">Modifica {editingSet.name}</div>
    <div class="c-editor-box">
      <div class="c-editor-hint">
        Netscape cookies.txt: sette campi per riga, separati da tabulazioni.
      </div>
      <textarea class="c-textarea" bind:value={editorText} spellcheck="false"></textarea>
      <div class="c-editor-foot">
        <span class="c-count">{editorCookieCount} cookie.</span>
        <div class="c-btn-row">
          <button type="button" class="c-btn" onclick={() => (editingSetId = null)}>
            Chiudi
          </button>
          <button type="button" class="c-btn" onclick={restoreEdit}>
            Ripristina
          </button>
          <button type="button" class="c-btn active-browser" onclick={saveEdit}>
            Salva
          </button>
        </div>
      </div>
    </div>
  {:else if subTab === 'sets'}
    <div class="c-box">
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="c-box-head" onclick={() => (addPanelOpen = !addPanelOpen)}>
        <div>
          <div class="c-box-title">Aggiungi o leggi cookie</div>
          <div class="c-box-sub">
            Importa file cookies.txt, incollalo oppure copia i cookie di un browser. Ognuno diventa un set.
          </div>
        </div>
        {#if addPanelOpen}
          <ChevronUp size={16} />
        {:else}
          <ChevronDown size={16} />
        {/if}
      </div>

      {#if addPanelOpen}
        <div>
          <div class="c-group-lbl">Da un file o dagli appunti</div>
          <div class="c-btn-row">
            <button type="button" class="c-btn" onclick={importCookieFile}>
              <FileText size={14} />
              <span>Importa file</span>
            </button>
            <button type="button" class="c-btn" onclick={pasteFromClipboard}>
              <ClipboardPaste size={14} />
              <span>Incolla dagli appunti</span>
            </button>
          </div>
        </div>

        <div>
          <div class="c-group-lbl">Leggi da un browser</div>
          <div class="c-box-sub" style="margin-bottom: 6px;">
            Usa direttamente i cookie del browser selezionato per yt-dlp.
          </div>
          <div class="c-btn-row">
            {#each [
              { id: 'firefox', label: 'Firefox' },
              { id: 'chrome', label: 'Chrome' },
              { id: 'edge', label: 'Edge' },
              { id: 'brave', label: 'Brave' }
            ] as b (b.id)}
              <button
                type="button"
                class="c-btn"
                class:active-browser={cookiesSource === b.id}
                onclick={() => selectBrowser(b.id)}
              >
                {b.label}
              </button>
            {/each}
          </div>
        </div>

        <div class="c-info-callout">
          <Info size={16} style="flex-shrink: 0; margin-top: 2px;" />
          <div>
            <strong>Leggi da un browser</strong>
            Chrome/Edge/Brave possono bloccare la lettura diretta dei cookie su Windows mentre sono aperti: in quel caso usa Firefox oppure esporta un file cookies.txt e importalo qui sopra.
          </div>
        </div>
      {/if}
    </div>

    {#if cookieSets.length > 0}
      <div class="c-section-lbl">Set</div>
      <div class="c-set-list">
        {#each cookieSets as item, idx (item.id)}
          {@const domCount = new Set(parseNetscapeLines(item.content).map((x) => x.cleanDomain)).size}
          <div class="c-set-card">
            <div>
              <div class="c-set-name">{item.name}</div>
              <div class="c-set-meta">
                {item.sourceLabel}, {domCount} domini, {item.updatedAt}
              </div>
            </div>

            <div class="c-set-actions">
              <button
                type="button"
                class="c-icon-btn"
                disabled={idx === 0}
                onclick={() => moveSet(idx, -1)}
                title="Sposta su"
              >
                <ChevronUp size={15} />
              </button>
              <button
                type="button"
                class="c-icon-btn"
                disabled={idx === cookieSets.length - 1}
                onclick={() => moveSet(idx, 1)}
                title="Sposta giù"
              >
                <ChevronDown size={15} />
              </button>
              <button type="button" class="c-btn" onclick={() => startEdit(item)}>
                Modifica
              </button>
              <button type="button" class="c-danger-btn" onclick={() => removeSet(item.id)}>
                Rimuovi
              </button>
              <input
                type="checkbox"
                class="toggle"
                checked={item.enabled}
                onchange={() => toggleSetEnabled(item.id)}
              />
            </div>
          </div>
        {/each}
      </div>
    {/if}
  {:else}
    <div class="c-search-bar">
      <Search size={14} />
      <input type="text" bind:value={domainSearch} placeholder="Cerca domini" />
      {#if domainSearch}
        <button type="button" class="c-icon-btn" onclick={() => (domainSearch = '')}>
          <X size={13} />
        </button>
      {/if}
    </div>

    {#if siteRows.length === 0}
      <div class="c-info-callout">
        Nessun dominio attivo. Importa un file cookies.txt nella scheda Set.
      </div>
    {:else}
      <table class="c-table">
        <thead>
          <tr>
            <th>Sito</th>
            <th>Origine</th>
            <th>Cookie</th>
            <th>Scadenza</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each siteRows as row (row.domain)}
            <tr>
              <td>{row.domain}</td>
              <td class="muted">{row.origin}</td>
              <td>{row.count}</td>
              <td class="muted">{formatExpiry(row.maxExpiry)}</td>
              <td style="text-align: right;">
                <input
                  type="checkbox"
                  class="toggle"
                  checked={!disabledDomains[row.domain]}
                  onchange={() => toggleDomainEnabled(row.domain)}
                />
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/if}
</div>

<style>
  @import '$lib/styles/CookiesManager.css';
</style>
