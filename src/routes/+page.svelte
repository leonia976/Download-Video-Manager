<script lang="ts">
  import '$lib/styles/theme.css';
  import { i18n, t } from '$lib/i18n.svelte';
  import '../app.css';
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { open } from '@tauri-apps/plugin-dialog';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import ErrorToast from '$lib/components/ErrorToast.svelte';
  import SettingsModal from '$lib/components/SettingsModal.svelte';
  import ToolsSetupModal, { type BinaryTool } from '$lib/components/ToolsSetupModal.svelte';
  import ToolsPage from '$lib/components/ToolsPage.svelte';
  import MediaCard, { type MediaItem, type VideoFormatOption } from '$lib/components/MediaCard.svelte';
  import DownloadCard, { type DownloadTask } from '$lib/components/DownloadCard.svelte';
  import HistoryPage, { type HistoryEntry } from '$lib/components/HistoryPage.svelte';
  import PlaylistsPage from '$lib/components/PlaylistsPage.svelte';
  import YoutubePreviewModal from '$lib/components/YoutubePreviewModal.svelte';
  import AboutModal from '$lib/components/AboutModal.svelte';
  import SnifferModal, { type SniffedStream } from '$lib/components/SnifferModal.svelte';
  import YtdlpHelpModal from '$lib/components/YtdlpHelpModal.svelte';
  import LogsModal, { type LogEntry } from '$lib/components/LogsModal.svelte';
  import { untrack } from 'svelte';
  import SourceViewerPage from '$lib/components/SourceViewerPage.svelte';
  import JsonInspectorPage from '$lib/components/JsonInspectorPage.svelte';

  import {
    FolderOpen,
    FolderSearch,
    ArrowDownCircle,
    CheckCircle2,
    Search,
    ChevronDown,
    ChevronsUpDown,
    Loader2,
    Pause,
    Play,
    XCircle,
    X,
    ClipboardPaste,
    RotateCcw,
    ListVideo,
    Link,
    FileText,
    Clock
  } from '@lucide/svelte';

  let clipboardUrl = $state('');
  let lastSeenClipboard = '';
  let showHelp = $state(false);
  let showSniffer = $state(false);
  let showLogs = $state(false);
  let appLogs = $state<LogEntry[]>([]);
  let writeFileLog = $state(true);
  let showResetConfirm = $state(false);
  let activeSidebar = $state('search');
  let lastView = $state('search');
  let showSettings = $state(false);
  let showToolsSetup = $state(false);
  let showTools = $state(false);
  let previewVideoId = $state<string | null>(null);
  let previewTitle = $state('');
  let previewUrl = $state('');
  let showAbout = $state(false);
  let downloadSubTab = $state<'downloading' | 'completed'>('downloading');
  let showError = $state(false);
  let downloadPath = $state('');
  let searchQuery = $state('');
  let isMultilineInput = $state(false);
  let searchType = $state('auto');
  let searchEngine = $state('ytsearch12');
  let isExtracting = $state(false);
  let detectedPlaylistType = $derived.by(() => {
    const q = searchQuery.trim();
    if (!q.startsWith('http')) return '';

    const isRadio = /[?&]list=RD/i.test(q) || q.includes('start_radio=1');
    if (isRadio) return 'Radio / Mix';

    if (q.includes('/playlist') || q.includes('/sets/') || q.includes('/album/')) {
      return 'Playlist';
    }

    if (/[?&]list=/i.test(q)) {
      return 'Video in Playlist';
    }

    return '';
  });

  let globalTip = $state<{ text: string; x: number; y: number; alignRight: boolean } | null>(null);

  $effect(() => {
    function handleOver(e: MouseEvent) {
      const target = e.target as HTMLElement | null;
      const el = target?.closest('[title], [data-tip]') as HTMLElement | null;
      if (!el) {
        globalTip = null;
        return;
      }
      const rawTitle = el.getAttribute('title');
      if (rawTitle) {
        el.setAttribute('data-tip', rawTitle);
        el.removeAttribute('title');
      }
      const text = el.getAttribute('data-tip');
      if (!text) return;

      const rect = el.getBoundingClientRect();
      const showAbove = rect.bottom + 36 > window.innerHeight;
      const alignRight = rect.right > window.innerWidth - 180;
      globalTip = {
        text,
        x: alignRight
          ? Math.min(rect.right, window.innerWidth - 10)
          : Math.max(rect.left + rect.width / 2, 65),
        y: showAbove ? rect.top - 8 : rect.bottom + 8,
        alignRight
      };
    }

    function handleOut(e: MouseEvent) {
      const target = e.target as HTMLElement | null;
      if (target?.closest('[data-tip]')) {
        globalTip = null;
      }
    }

    document.addEventListener('mouseover', handleOver, true);
    document.addEventListener('mouseout', handleOut, true);
    document.addEventListener('mousedown', () => (globalTip = null), true);
    return () => {
      document.removeEventListener('mouseover', handleOver, true);
      document.removeEventListener('mouseout', handleOut, true);
    };
  });
  const DIRECT_FILE_EXT_RE =
    /\.(exe|msi|zip|7z|rar|tar\.gz|tar\.xz|tgz|iso|img|torrent|mp3|flac|wav|ogg|m4a|aac|pdf|epub|apk|dmg|pkg|deb|rpm|appimage|bin)(\?.*)?$/i;

  function isDirectOrMagnetUrl(raw: string): boolean {
    const clean = raw.trim();
    if (/^magnet:\?xt=urn:/i.test(clean)) return true;
    if (/^https?:\/\/\S+/i.test(clean) && DIRECT_FILE_EXT_RE.test(clean)) return true;
    return false;
  }



  
  function buildDirectMediaItem(raw: string): MediaItem {
    const clean = raw.trim();
    const isMagnet = /^magnet:\?/i.test(clean);

    let title = clean;
    let ext = 'bin';
    let extractor = 'Direct File';

    if (isMagnet) {
      extractor = 'Torrent (P2P)';
      ext = 'torrent';
      const dnMatch = clean.match(/[?&]dn=([^&]+)/i);
      if (dnMatch && dnMatch[1]) {
        try {
          title = decodeURIComponent(dnMatch[1].replace(/\+/g, ' '));
        } catch {
          title = dnMatch[1];
        }
      } else {
        const btihMatch = clean.match(/urn:btih:([a-zA-Z0-9]+)/i);
        title = btihMatch ? `Magnet Torrent (${btihMatch[1].slice(0, 12)}...)` : 'Magnet Torrent';
      }
    } else {
      try {
        const u = new URL(clean);
        const lastSeg = decodeURIComponent(u.pathname.split('/').filter(Boolean).pop() || '');
        if (lastSeg) {
          title = lastSeg;
          const dotIdx = lastSeg.lastIndexOf('.');
          if (dotIdx > 0) ext = lastSeg.slice(dotIdx + 1).toLowerCase();
        }
        extractor = ext === 'torrent' ? 'Torrent (P2P)' : `Direct ${ext.toUpperCase()}`;
      } catch {}
    }

    return {
      id: crypto.randomUUID(),
      title,
      uploader: isMagnet ? 'BitTorrent / aria2c' : 'Direct HTTP/HTTPS',
      duration_str: isMagnet ? 'P2P' : ext.toUpperCase(),
      thumbnail: '',
      webpage_url: clean,
      extractor,
      formats: [
        {
          format_id: clean,
          label: isMagnet ? 'Magnet P2P (aria2c)' : `${title} (${ext.toUpperCase()})`,
          ext,
          is_best: true,
          has_audio: true
        }
      ]
    };
  }

  async function checkClipboardForUrl() {
    try {
      const text = (await invoke<string>('read_clipboard_text')).trim();
      if (
        text &&
        text !== lastSeenClipboard &&
        text !== searchQuery.trim() &&
        (text.startsWith('http://') || text.startsWith('https://') || text.startsWith('magnet:?'))
      ) {
        lastSeenClipboard = text;
        clipboardUrl = text;
      }
    } catch {}
  }

  let successToast = $state('');
  let toastTimer: ReturnType<typeof setTimeout> | undefined;

  function triggerSuccessToast(msg: string) {
    successToast = msg;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      successToast = '';
    }, 3000);
  }

  $effect(() => {
    window.addEventListener('focus', checkClipboardForUrl);
    return () => window.removeEventListener('focus', checkClipboardForUrl);
  });

  let activeDownloadsCount = $derived(
    downloads.filter((d) => ['downloading', 'merging', 'queued'].includes(d.status)).length
  );

  let extractError = $state('');
  $effect(() => {
    if (!extractError) return;
    const timer = setTimeout(() => {
      extractError = '';
    }, 5000);
    return () => clearTimeout(timer);
  });

  
  let searchResults = $state<MediaItem[]>([]);
  let selectedIds = $state<Record<string, boolean>>({});
  let chosenFormats = $state<Record<string, VideoFormatOption>>({});
  let selectedItems = $derived(searchResults.filter((item) => selectedIds[item.id]));
  let allSelected = $derived(
    searchResults.length > 0 && selectedItems.length === searchResults.length
  );
  let taskLogs = $state<Record<string, string[]>>({});
  let downloads = $state<DownloadTask[]>([]);
  let historyEntries = $state<HistoryEntry[]>([]);
  let activeDownloads = $derived(downloads.filter((d) => d.status !== 'completed'));
  let completedDownloads = $derived(downloads.filter((d) => d.status === 'completed'));
  let totalSpeed = $derived(
    activeDownloads.find((d) => d.status === 'downloading')?.speed ?? '0.00 MB/s'
  );


  function openYoutubePreview(id: string, title: string, url: string) {
    previewVideoId = id;
    previewTitle = title;
    previewUrl = url;
  }
  async function confirmResetForm() {
    showResetConfirm = false;
    try {
      await invoke('pause_or_cancel_download', { taskId: 'all', action: 'cancel' });
    } catch {}
    window.location.reload();
  }

  let binaryTools = $state<BinaryTool[]>([
    {
      id: 'yt-dlp',
      name: 'yt-dlp',
      role: 'Main extraction and download engine',
      badge: 'REQUIRED',
      version: '...',
      size: '16 MB',
      status: 'checking',
      progress: 0,
      path: ''
    },
    {
      id: 'ffmpeg',
      name: 'FFmpeg',
      role: 'Audio/video muxing and conversione',
      badge: 'ESSENTIAL',
      version: '...',
      size: '115 MB',
      status: 'checking',
      progress: 0,
      path: ''
    },
    {
      id: 'ffprobe',
      name: 'FFprobe',
      role: 'Analysis of multimedia streams and metadata',
      badge: 'ESSENTIAL',
      version: '...',
      size: '28 MB',
      status: 'checking',
      progress: 0,
      path: ''
    },
    {
      id: 'aria2c',
      name: 'aria2c',
      role: 'Multi-connection accelerated download',
      version: '...',
      size: '5 MB',
      status: 'checking',
      progress: 0,
      enabled: false,
      path: ''
    },
    {
      id: 'deno',
      name: 'Deno',
      role: 'JavaScript runtime for extracting web challenges',
      version: '...',
      size: '31 MB',
      status: 'checking',
      progress: 0,
      path: ''
    },
    {
      id: 'atomicparsley',
      name: 'AtomicParsley',
      role: 'Writing tags and covers on MP4/M4A',
      version: '...',
      size: '3 MB',
      status: 'checking',
      progress: 0,
      path: ''
    }
  ]);

  function handleDownloadSniffedStream(stream: SniffedStream) {
    const taskId = `sniff-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;

    downloads = [
      {
        taskId,
        title: stream.title || 'Stream Web',
        url: stream.url,
        thumbnail: stream.thumbnail || '',
        formatId: 'best',
        formatLabel: stream.streamType,
        status: 'paused',
        progress: 0,
        speed: t('dl.in_queue'),
        eta: '--:--',
        sizeStr: '',
        clipStart: '',
        clipEnd: ''
      } as QueuedDownloadTask,
      ...downloads
    ];
  }




  async function syncHistory(updated: HistoryEntry[]) {
    historyEntries = updated;
    await invoke('save_download_history', { entries: updated });
  }

  onMount(() => {
    let unlistenDownload: (() => void) | undefined;
    let unlistenTaskLog: (() => void) | undefined;

    (async () => {
      try {
        await i18n.init();
        downloadPath = await invoke<string>('get_default_download_dir');
        const savedDir = localStorage.getItem('dvm_download_dir');
        if (savedDir) downloadPath = savedDir;

        historyEntries = await invoke<HistoryEntry[]>('load_download_history');
loadSearchHistory();
        const statuses = await invoke<
          { id: string; installed: boolean; path: string; version: string }[]
        >('check_all_tools');

        binaryTools = binaryTools.map((tool) => {
          const found = statuses.find((s) => s.id === tool.id);
          if (!found) return tool;
          return {
            ...tool,
            path: found.path,
            version: found.version,
            status: found.installed ? 'ready' : 'missing',
            progress: found.installed ? 100 : 0
          };
        });

        showToolsSetup = binaryTools.some((t) => t.status !== 'ready');

        unlistenTaskLog = await listen<{ task_id: string; line: string }>(
          'download-log',
          (event) => {
            const { task_id, line } = event.payload;
            const prev = taskLogs[task_id] ?? [];
            taskLogs[task_id] = prev.length >= 200 ? [...prev.slice(-199), line] : [...prev, line];

            const lower = line.toLowerCase();
            if (
              lower.includes('error') ||
              lower.includes('warning:') ||
              lower.includes('postprocessing:') ||
              lower.includes('unable to')
            ) {
              const isErr =
                lower.includes('error') ||
                lower.includes('postprocessing:') ||
                lower.includes('unable to');
              const now = new Date().toLocaleTimeString('it-IT', { hour12: false });
              appLogs = [
                ...appLogs,
                {
                  ts: now,
                  level: isErr ? 'ERROR' : 'WARN',
                  source: 'yt-dlp',
                  message: line
                }
              ];
            }
          }
        );
        unlistenDownload = await listen<{
          task_id: string;
          status: 'downloading' | 'paused' | 'merging' | 'completed' | 'error';
          progress: number;
          speed: string;
          eta: string;
          size_str: string;
          file_path?: string;
          error?: string;
        }>('download-progress', (event) => {
          const p = event.payload;
          const target = downloads.find((d) => d.taskId === p.task_id);
          if (!target) return;

          target.status = p.status;
          if (p.progress >= 0) target.progress = p.progress;
          target.speed = p.speed;
          target.eta = p.eta;
          if (p.size_str) target.sizeStr = p.size_str;
          if (p.file_path !== undefined) target.filePath = p.file_path;
          if (p.error !== undefined) target.error = p.error;

          if (p.status === 'completed') {
            triggerSuccessToast(t('dl.toast_completed'));
            if (!historyEntries.some((h) => h.id === target.taskId)) {
              const newEntry: HistoryEntry = {
                id: target.taskId,
                title: target.title,
                url: target.url,
                thumbnail: target.thumbnail,
                format_id: target.formatId,
                format_label: target.formatLabel,
                size_str: target.sizeStr,
                file_path: p.file_path ?? '',
                downloaded_at: new Date().toLocaleString('it-IT', {
                  day: '2-digit',
                  month: '2-digit',
                  year: 'numeric',
                  hour: '2-digit',
                  minute: '2-digit'
                })
              };
              const filtered = historyEntries.filter(
                (h) => h.url.trim() !== target.url.trim()
              );
              syncHistory([newEntry, ...filtered]);
            }
          } else if (p.status === 'error') {
            const now = new Date().toLocaleTimeString('it-IT', { hour12: false });
            appLogs = [
              ...appLogs,
              {
                ts: now,
                level: 'ERROR',
                source: 'downloader',
                message: `${target.title} -> ${p.error || 'Download failed'}`
              }
            ];
          }
        });
      } catch (e) {
        console.error('Initialization error:', e);
      }
    })();

    return () => {
      if (unlistenDownload) unlistenDownload();
      if (unlistenTaskLog) unlistenTaskLog();
    };
  });
  function extractUrlsFromText(raw: string): string[] {
    const matches =
      raw.match(
        /(?:https?(?::\/\/|\.)[^\s"'<>()[\]{}|\\^`]+|magnet:\?xt=urn:[a-zA-Z0-9:]+[^\s"'<>]*)/gi
      ) || [];

    const validUrls: string[] = [];

    for (const rawMatch of matches) {
      let clean = rawMatch.replace(/[.,;:!?)]+$/, '');
      clean = clean.replace(/^https?\.(?!\/\/)/i, 'https://');

      if (clean.startsWith('magnet:?')) {
        validUrls.push(clean);
        continue;
      }

      const ytMatch = clean.match(
        /^https?:\/\/(?:www\.|m\.)?(?:youtube\.com\/(?:watch\?v=|shorts\/|embed\/|live\/)|youtu\.be\/)([a-zA-Z0-9_-]{11})/i
      );

      if (ytMatch && !/[?&]list=/i.test(clean)) {
        const cleanYtUrl = new URL('https://youtube.com');
        cleanYtUrl.searchParams.set('v', ytMatch[1]);
        validUrls.push(cleanYtUrl.href);
        continue;
      }

      try {
        const parsed = new URL(clean);
        if ((parsed.protocol === 'http:' || parsed.protocol === 'https:') && parsed.hostname.includes('.')) {
          validUrls.push(parsed.href);
        }
      } catch {
        // Scarta automaticamente URL non validi o malformati
      }
    }

    return Array.from(new Set(validUrls));
  }



  async function processExtractedUrls(urls: string[]) {
    if (urls.length === 0) return;

    const ariaLinks = urls.filter((u) => isDirectOrMagnetUrl(u));
    const mediaLinks = urls.filter((u) => !isDirectOrMagnetUrl(u));


    for (const rawUrl of ariaLinks) {
      const fileName = rawUrl.startsWith('magnet:?')
        ? 'Magnet Torrent Download'
        : decodeURIComponent(rawUrl.split('?')[0].split('/').pop() || 'Direct File');

      const task: DownloadTask = {
        taskId: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
        title: fileName,
        url: rawUrl,
        thumbnail: 'aria2c-file',
        formatId: 'aria2c',
        formatLabel: 'ARIA2C (16x)',
        status: 'downloading',
        progress: 0,
        speed: t('dl.starting'),
        eta: '--:--',
        sizeStr: ''
      };

      downloads = [task, ...downloads];
      activeSidebar = 'downloads';
      downloadSubTab = 'downloading';

      invoke('start_aria2_download', {
        taskId: task.taskId,
        url: task.url,
        outputDir: downloadPath
      }).catch((err) => {
        downloads = downloads.map((d) =>
          d.taskId === task.taskId ? { ...d, status: 'error', error: String(err) } : d
        );
      });
    }

    if (mediaLinks.length > 0) {
      isExtracting = true;
      extractError = '';
      try {
        for (const link of mediaLinks) {
const items = await invoke<MediaItem[]>('extract_media_info', {
  query: link,
  engine: searchEngine
});
          const newItems = items.filter(
            (newIt) => !searchResults.some((existing) => existing.id === newIt.id)
          );
          const updatedSelection = { ...selectedIds };
          for (const it of newItems) {
            updatedSelection[it.id] = false;
          }
          selectedIds = updatedSelection;
          searchResults = [...newItems, ...searchResults];
        }
      } catch (err) {
        extractError = String(err);
      } finally {
        isExtracting = false;
      }
    }
  }

  async function handleImportBatchFile() {
    try {
      const file = await open({
        multiple: false,
        filters: [{ name: 'Text / Links', extensions: ['txt', 'csv', 'log', 'md', 'html', 'json'] }],
        title: t('search.batch_title')
      });
      if (typeof file === 'string' && file) {
        const content = await invoke<string>('read_text_file', { sourcePath: file });
        const foundUrls = extractUrlsFromText(content);
        if (foundUrls.length === 0) {
          extractError = t('search.batch_empty');
          return;
        }
        await processExtractedUrls(foundUrls);
      }
    } catch (e) {
      extractError = String(e);
    }
  }
  async function handleSearch() {
    rememberSearch(searchQuery);
    if (!searchQuery.trim() || isExtracting) return;

    const trimmedQuery = searchQuery.trim();
    if (isDirectOrMagnetUrl(trimmedQuery)) {
      const directItem = buildDirectMediaItem(trimmedQuery);
      selectedIds = { ...selectedIds, [directItem.id]: false };
      searchResults = [directItem, ...searchResults];
      searchQuery = '';
      return;
    }

    const detectedUrls = extractUrlsFromText(searchQuery);
    if (detectedUrls.length > 1 || (detectedUrls.length === 1 && detectedUrls[0] !== searchQuery.trim())) {
      searchQuery = '';
      await processExtractedUrls(detectedUrls);
      return;
    }

    isExtracting = true;
    extractError = '';

    try {
      const items = await invoke<MediaItem[]>('extract_media_info', {
        query: searchQuery,
        engine: searchEngine
      });
      const uniqueItems = items.filter(
        (it, idx, arr) => arr.findIndex((x) => x.id === it.id) === idx
      );

      const isDirectUrl =
        searchQuery.trim().startsWith('http://') || searchQuery.trim().startsWith('https://');

      if (isDirectUrl) {
        const newItems = uniqueItems.filter(
          (newIt) => !searchResults.some((existing) => existing.id === newIt.id)
        );
        const updatedSelection = { ...selectedIds };
        for (const it of newItems) {
          updatedSelection[it.id] = false;
        }
        selectedIds = updatedSelection;
        searchResults = [...newItems, ...searchResults];
      } else {
        const freshSelection: Record<string, boolean> = {};
        for (const it of uniqueItems) {
          freshSelection[it.id] = false;
        }
        selectedIds = freshSelection;
        chosenFormats = {};
        searchResults = uniqueItems;
      }

      searchQuery = '';
    } catch (err) {
      extractError = String(err);
      const now = new Date().toLocaleTimeString('it-IT', { hour12: false });
      appLogs = [
        ...appLogs,
        {
          ts: now,
          level: 'ERROR',
          source: 'extractor',
          message: String(err)
        }
      ];
    } finally {
      isExtracting = false;
    }
  }

  function exploreSavedUrl(url: string) {
    searchQuery = url;
    searchType = 'playlist';
    activeSidebar = 'search';
    handleSearch();
  }

  function toggleSelectAll() {
    const nextState = !allSelected;
    const updated: Record<string, boolean> = {};
    for (const item of searchResults) {
      updated[item.id] = nextState;
    }
    selectedIds = updated;
  }

  async function queueSelectedDownloads() {
    if (selectedItems.length === 0) return;
    const itemsToQueue = [...selectedItems];
    selectedIds = {};
    for (const item of itemsToQueue) {
      const fmt = chosenFormats[item.id] ?? item.formats[0];
      if (fmt) {
        await queueDownload(item, fmt);
      }
    }
  }

  function getSavedSettings() {
    try {
      const raw = localStorage.getItem('dvm_settings');
      if (raw) {
        return {
          audio_lang: 'it_en',
          max_concurrent: 3,
          speed_limit: '0',
          cookies_source: 'none',
          cookies_file: '',
          ...JSON.parse(raw)
        };
      }
    } catch {}
    return {
      video: true,
      audio: true,
      ffmpeg_merge: true,
      embed_chapters: false,
      sponsor_block: false,
      embed_subs: false,
      auto_subs: false,
      embed_thumbnail: false,
      embed_metadata: false,
      write_info_json: false,
      file_conflict: 'skip',
      output_template: '%(title)s.%(ext)s',
      container: 'mp4',
      audio_lang: 'it_en',
      sub_langs: ['it', 'en'],
      max_concurrent: 3,
      speed_limit: '0',
      cookies_source: 'none',
      cookies_file: ''
    };
  }


  type QueuedDownloadTask = DownloadTask & {
    customSubs?: string[];
    clipStart?: string;
    clipEnd?: string;
  };

  function triggerBackendDownload(task: QueuedDownloadTask) {
    const isDirectBinary = (u: string) =>
      /\.(mp3|mpeg|mpg|m4a|flac|wav|ogg|opus|exe|msi|zip|7z|rar|tar\.gz|tar\.xz|appimage|dmg|pkg|deb|rpm|iso|torrent)(\?.*)?$/i.test(u) ||
      u.includes('/releases/download/');

    const isTorrentOrDirect =
      task.formatId.startsWith('magnet:?') ||
      task.url.startsWith('magnet:?') ||
      isDirectBinary(task.formatId) ||
      isDirectBinary(task.url);

    if (isTorrentOrDirect) {
      const targetDirectUrl =
        task.formatId.startsWith('magnet:?') || isDirectBinary(task.formatId)
          ? task.formatId
          : task.url;

      downloads = downloads.map((d) =>
        d.taskId === task.taskId
          ? { ...d, status: 'downloading', speed: t('dl.starting'), error: undefined }
          : d
      );

      invoke('start_aria2_download', {
        taskId: task.taskId,
        url: targetDirectUrl,
        outputDir: downloadPath
      }).catch((err) => {
        downloads = downloads.map((d) =>
          d.taskId === task.taskId ? { ...d, status: 'error', error: String(err) } : d
        );
      });
      return;
    }


    const ariaEnabled = binaryTools.find((t) => t.id === 'aria2c')?.enabled ?? false;
    downloads = downloads.map((d) =>
      d.taskId === task.taskId
        ? { ...d, status: 'downloading', speed: t('dl.starting'), error: undefined }
        : d
    );

    const baseSettings = getSavedSettings();
    const hasCustomSubs = task.customSubs && task.customSubs.length > 0;
    const safeTitle =
      task.title && task.title.trim() !== '' && task.title.trim() !== task.url
        ? task.title.trim()
        : '';

    invoke('start_media_download', {
      taskId: task.taskId,
      url: task.url,
      formatId: task.formatId,
      outputDir: downloadPath,
      useAria2c: ariaEnabled,
      customTitle: safeTitle,
      settings: {
        ...baseSettings,
        embed_subs: hasCustomSubs ? true : baseSettings.embed_subs,
        sub_langs: hasCustomSubs ? task.customSubs : baseSettings.sub_langs,
        clip_start: task.clipStart?.trim() || '',
        clip_end: task.clipEnd?.trim() || ''
      }
    }).catch((err) => {
      downloads = downloads.map((d) =>
        d.taskId === task.taskId ? { ...d, status: 'error', error: String(err) } : d
      );
    });
  }




  async function queueDownload(
    item: MediaItem,
    format: VideoFormatOption,
    selectedSubs?: string[],
    trim?: { clipStart: string; clipEnd: string }
  ) {
    const taskId = `${item.id}-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    const targetUrl = item.webpage_url || (item as any).url;

    if (!targetUrl) {
      console.error('Missing download URL:', item);
      return;
    }

    downloads = [
      {
        taskId,
        title: item.title,
        url: targetUrl,
        thumbnail: item.thumbnail,
        formatId: format.format_id,
        formatLabel: format.label,
        status: 'queued',
        progress: 0,
        speed: t('dl.in_queue'),
        eta: '--:--',
        sizeStr: format.filesize_mb
          ? format.filesize_mb >= 1024
            ? `${(format.filesize_mb / 1024).toFixed(2)} GB`
            : `${format.filesize_mb} MB`
          : '',
        customSubs: selectedSubs,
        clipStart: trim?.clipStart?.trim() || '',
        clipEnd: trim?.clipEnd?.trim() || ''
      } as QueuedDownloadTask,
      ...downloads
    ];

    activeSidebar = 'downloads';
    downloadSubTab = 'downloading';
  }

  $effect(() => {
    const activeCount = downloads.filter(
      (d) => d.status === 'downloading' || d.status === 'merging'
    ).length;
    const queuedCount = downloads.filter((d) => d.status === 'queued').length;

    if (queuedCount > 0) {
      untrack(() => {
        const max = getSavedSettings().max_concurrent || 3;
        if (activeCount < max) {
          const nextQueued = [...downloads].reverse().find((d) => d.status === 'queued');
          if (nextQueued) {
            triggerBackendDownload(nextQueued);
          }
        }
      });
    }
  });
  $effect(() => {
    const unlistenPromise = listen<LogEntry>('app-log', (e) => {
      appLogs = [...appLogs, e.payload];
    });
    return () => {
      unlistenPromise.then((fn) => fn());
    };
  });

  async function pauseDownload(task: DownloadTask) {
    if (task.status === 'queued') {
      downloads = downloads.map((d) =>
        d.taskId === task.taskId ? { ...d, status: 'paused', speed: t('dl.paused') } : d
      );
      return;
    }
    await invoke('pause_or_cancel_download', { taskId: task.taskId, action: 'pause' });
  }


  async function resumeDownload(task: DownloadTask) {
    downloads = downloads.map((d) =>
      d.taskId === task.taskId
        ? { ...d, status: 'queued', speed: t('dl.in_queue'), error: undefined }
        : d
    );
    activeSidebar = 'downloads';
    downloadSubTab = 'downloading';
  }


  async function cancelDownload(task: DownloadTask) {
    await invoke('pause_or_cancel_download', { taskId: task.taskId, action: 'cancel' });
    downloads = downloads.filter((d) => d.taskId !== task.taskId);
  }

  async function pauseAllDownloads() {
    for (const task of activeDownloads) {
      if (task.status === 'downloading') await pauseDownload(task);
    }
  }

  async function resumeAllDownloads() {
    for (const task of activeDownloads) {
      if (task.status === 'paused' || task.status === 'error') await resumeDownload(task);
    }
  }

  async function cancelAllDownloads() {
    for (const task of [...activeDownloads]) {
      await cancelDownload(task);
    }
  }
  function requeueBatchFromHistory(items: HistoryEntry[]) {
    const valid = items.filter((e) => !!e.url);
    if (valid.length === 0) return;

    searchQuery = valid.map((e) => e.url).join(' ');
    activeSidebar = 'search';
    handleSearch();
  }


  function requeueFromHistory(entry: HistoryEntry) {
    if (!entry.url) return;
    searchQuery = entry.url;
    activeSidebar = 'search';
    handleSearch();
  }

  async function pickDownloadFolder() {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: downloadPath || undefined,
        title: t('dl.folder_choose')
      });
      if (typeof selected === 'string' && selected.trim().length > 0) {
        downloadPath = selected;
        localStorage.setItem('dvm_download_dir', selected);
      }
    } catch (err) {
      console.error('Folder selection error:', err);
    }
  }

  async function openDownloadFolder() {
    if (!downloadPath) {
      showError = true;
      return;
    }
    try {
      await invoke('open_folder_in_explorer', { path: downloadPath });
    } catch {
      showError = true;
    }
  }

  function handleSidebarSelect(id: string) {
    if (id === 'folder') {
      openDownloadFolder();
    } else if (id === 'reset') {
      showResetConfirm = true;
    } else {
      activeSidebar = id;
    }
  }
    onMount(async () => {
    try {
      const raw = await invoke<string>('read_log_file');
      if (raw && appLogs.length === 0) {
        appLogs = raw
          .split('\n')
          .filter(Boolean)
          .slice(-400)
          .map((line) => {
            const m = line.match(/^(\S+)\s+\[(\w+)\]\s+([^:]+):\s*(.*)$/);
            return m
              ? { ts: m[1], level: m[2], source: m[3], message: m[4] }
              : { ts: '', level: 'INFO', source: 'app', message: line };
          });
      }
    } catch {}
  });
  const SEARCH_HIST_KEY = 'dvm_search_history_v1';
  let searchHistory = $state<string[]>([]);
  let showSearchHistory = $state(false);

  let filteredSearchHistory = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return searchHistory;
    return searchHistory.filter((item) => item.toLowerCase().includes(q) && item.toLowerCase() !== q);
  });

  function loadSearchHistory() {
    try {
      const raw = localStorage.getItem(SEARCH_HIST_KEY);
      if (raw) searchHistory = JSON.parse(raw);
    } catch {}
  }

  function rememberSearch(term: string) {
    const clean = term.trim();
    if (!clean) return;
    const updated = [clean, ...searchHistory.filter((item) => item.toLowerCase() !== clean.toLowerCase())].slice(0, 20);
    searchHistory = updated;
    try {
      localStorage.setItem(SEARCH_HIST_KEY, JSON.stringify(updated));
    } catch {}
  }

  function removeSearchHistoryItem(term: string) {
    searchHistory = searchHistory.filter((item) => item !== term);
    try {
      localStorage.setItem(SEARCH_HIST_KEY, JSON.stringify(searchHistory));
    } catch {}
  }
  async function requeueFromDownload(task: DownloadTask) {
    if (!task.url) return;
    if (task.status !== 'completed') {
      await cancelDownload(task);
    }
    searchQuery = task.url;
    activeSidebar = 'search';
    handleSearch();
  }

</script>

<div class="app-shell">
  <TitleBar />
  <div class="main-body">
<Sidebar
  activeTab={activeSidebar}
  onSelect={handleSidebarSelect}
  activeDownloadsCount={activeDownloads.length}
  historyCount={historyEntries.length}
  logsCount={appLogs.length}
/>


        <main
      class="workspace"
      class:full-bleed={['sniffer', 'logs', 'settings', 'help', 'info', 'tools'].includes(activeSidebar)}
    >
      {#key activeSidebar}
        <div class="workspace-fade">
          {#if activeSidebar === 'search'}
        <div class="search-bar" class:multiline={isMultilineInput}>
          <div class="search-input-wrap">
            <Link
              size={15}
              color="#9ca3af"
              style={isMultilineInput ? 'margin-top: 10px; align-self: flex-start;' : ''}
            />
            <div class="field-box">
              {#if isMultilineInput}
                <textarea
                  id="main-search-input"
                  class="multi-textarea"
                  rows="4"
                  bind:value={searchQuery}
                  onkeydown={(e) => {
                    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
                      e.preventDefault();
                      handleSearch();
                    }
                  }}
                  placeholder=" "
                ></textarea>
                <label for="main-search-input" class="floating-label">
                  {t('search.placeholder')}
                </label>
              {:else}
                <input
                  id="main-search-input"
                  type="text"
                  autocomplete="off"
                  spellcheck="false"
                  bind:value={searchQuery}
                  onfocus={() => (showSearchHistory = true)}
                  onclick={() => (showSearchHistory = true)}
                  oninput={() => (showSearchHistory = true)}
                  onblur={() => setTimeout(() => (showSearchHistory = false), 180)}
                  onkeydown={(e) => {
                    if (e.key === 'Enter') {
                      showSearchHistory = false;
                      handleSearch();
                    } else if (e.key === 'Escape') {
                      showSearchHistory = false;
                    }
                  }}
                  placeholder=" "
                />
                <label for="main-search-input" class="floating-label">
                  {t('search.placeholder')}
                </label>

                {#if showSearchHistory && filteredSearchHistory.length > 0}
                  <div class="search-history-dropdown">
                    {#each filteredSearchHistory as term (term)}
                      <!-- svelte-ignore a11y_no_static_element_interactions -->
                      <div
                        class="search-hist-item"
                        onmousedown={() => {
                          searchQuery = term;
                          showSearchHistory = false;
                          handleSearch();
                        }}
                      >
                        <Clock size={12} />
                        <span class="search-hist-txt">{term}</span>
                        <button
                          type="button"
                          class="search-hist-del"
                          onmousedown={(e) => {
                            e.stopPropagation();
                            removeSearchHistoryItem(term);
                          }}
                          title="Rimuovi"
                        >
                          <X size={12} />
                        </button>
                      </div>
                    {/each}
                  </div>
                {/if}
              {/if}
            </div>



            {#if searchQuery}
              {#if detectedPlaylistType}
                <span class="playlist-pill" title={t('search.playlist_detected')}>
                  <ListVideo size={12} />
                  <span>{detectedPlaylistType}</span>
                </span>
              {/if}
              <button
                type="button"
                class="clear-clip-btn"
                onclick={() => (searchQuery = '')}
                title={t('search.clear_search')}
              >
                <X size={13} />
              </button>
            {/if}
          </div>

          <div class="select-wrap">
            <select bind:value={searchEngine} title={t('search.yt_results')}>
              <option value="ytsearch12">YT • 12</option>
              <option value="ytsearch25">YT • 25</option>
              <option value="ytsearch50">YT • 50</option>
              <option value="ytsearch100">YT • 100</option>
              <option value="scsearch15">SoundCloud MP3</option>
              <option value="podcast">Podcast MP3</option>
              <option value="torrent">Torrent (P2P)</option>
              <option value="archive">Internet Archive</option>
              <option value="github">GitHub Software</option>
            </select>
            <ChevronDown size={14} class="chevron" />
          </div>

          <button
            type="button"
            class="batch-btn"
            class:active={isMultilineInput}
            onclick={() => (isMultilineInput = !isMultilineInput)}
            data-tip={t('search.expand_input')}
          >
            <ChevronsUpDown size={16} />
          </button>

          <button
            type="button"
            class="batch-btn"
            onclick={handleImportBatchFile}
            data-tip={t('search.batch_tip')}
          >
            <FileText size={16} />
          </button>


          <button class="search-submit" onclick={handleSearch} title={t('search.analyze_tip')}>
            <Search size={16} color="#ffffff" strokeWidth={2.2} />
          </button>
        </div>

        {#if clipboardUrl}
          <div class="clipboard-banner">
            <ClipboardPaste size={14} color="#00aeec" />
            <span class="clip-url" title={clipboardUrl}>{clipboardUrl}</span>
            <button
              type="button"
              class="clip-action"
              onclick={() => {
                searchQuery = clipboardUrl;
                clipboardUrl = '';
                handleSearch();
              }}
            >
              {t('search.analyze_btn')}
            </button>
            <button
              type="button"
              class="clear-clip-btn"
              onclick={() => (clipboardUrl = '')}
              title={t('search.ignore_btn')}
            >
              <X size={13} />
            </button>
          </div>
        {/if}

        <div class="list-area results-list">
          {#if isExtracting}
            <div class="center-msg">
              <span class="dots-loader"><i></i><i></i><i></i></span>
              <span>{t('search.extracting')}</span>
            </div>
          {/if}

          {#if extractError}
            <div class="error-banner">{extractError}</div>
          {/if}

          {#if searchResults.length > 0}
            {#each searchResults as item, i (`${item.id}-${i}`)}
              <MediaCard
                {item}
                playlistIndex={searchResults.length > 1 && /[?&]list=/i.test(searchQuery) ? i + 1 : undefined}
                bind:selected={() => !!selectedIds[item.id], (v) => (selectedIds[item.id] = v)}
                bind:selectedFormat={chosenFormats[item.id]}
                onPreview={(id, title, url) => {
                  previewVideoId = id;
                  previewTitle = title;
                  previewUrl = url;
                }}
                onDownload={queueDownload}
                onRemove={(id) => {
                  searchResults = searchResults.filter((r) => r.id !== id);
                  const nextSel = { ...selectedIds };
                  delete nextSel[id];
                  selectedIds = nextSel;
                }}
              />
            {/each}
          {:else if !isExtracting}
            <div class="center-msg muted">
              {t('search.empty')}
            </div>
          {/if}
        </div>


        {#if searchResults.length > 0}
          <div class="multi-bar">
            <div style="display: flex; gap: 8px;">
              <button class="sel-all-btn" onclick={toggleSelectAll}>
                {allSelected ? t('search.deselect_all') : `${t('search.select_all')} (${searchResults.length})`}
              </button>
              <button
                class="sel-all-btn"
                onclick={() => {
                  searchResults = [];
                  selectedIds = {};
                  chosenFormats = {};
                }}
              >
                {t('search.clear')}
              </button>
              <button
                class="sel-all-btn remove-sel-btn"
                disabled={selectedItems.length === 0}
                onclick={() => {
                  searchResults = searchResults.filter((r) => !selectedIds[r.id]);
                  selectedIds = {};
                }}
              >
                {t('search.remove_selected')} ({selectedItems.length})
              </button>
            </div>
<div class="multi-right">
              <span class="sel-count">{selectedItems.length} {t('search.selected_count')}</span>
              <button
                class="queue-sel-btn"
                disabled={selectedItems.length === 0}
                onclick={queueSelectedDownloads}
              >
                {t('search.download_selected')} ({selectedItems.length})
              </button>
            </div>
          </div>
        {/if}

      {:else if activeSidebar === 'inspector'}
        <JsonInspectorPage
          onDownloadWithFormat={(targetUrl, fmtId, title, thumb, customLabel) => {
            queueDownload(
              {
                id: crypto.randomUUID(),
                title: title || targetUrl,
                webpage_url: targetUrl,
                thumbnail: thumb || '',
                uploader: '',
                duration: 0,
                source: 'yt-dlp -f',
                formats: []
              } as unknown as MediaItem,
              {
                format_id: fmtId,
                label: customLabel || `ID -f ${fmtId}`,
                ext: 'mp4',
                vcodec: '',
                acodec: '',
                filesize_mb: 0,
                has_video: true,
                has_audio: true
              } as unknown as VideoFormatOption
            );
          }}
        />

      {:else if activeSidebar === 'queue'}
        {@const queuedList = downloads.filter((d) => d.status === 'queued' || d.status === 'paused')}
        <div class="list-area results-list">
          {#if queuedList.length === 0}
            <div class="center-msg muted">{t('dl.empty.active')}</div>
          {:else}
            {#each queuedList as task (task.taskId)}
<DownloadCard
  {task}
  onPause={pauseDownload}
  onResume={resumeDownload}
  onCancel={cancelDownload}
  onRequeue={requeueFromDownload}
/>
            {/each}
          {/if}
        </div>

      {:else if activeSidebar === 'downloads'}
        <div class="toolbar">
          <div class="path-group">
            <span class="label">{t('dl.folder')}</span>

            <input
              type="text"
              readonly
              value={downloadPath}
              onclick={pickDownloadFolder}
              title={t('dl.folder_change')}
              style="cursor: pointer;"
            />
<button class="folder-btn" onclick={pickDownloadFolder} title={t('dl.folder_choose')}>
  <FolderSearch size={15} />
</button>
<button class="folder-btn" onclick={openDownloadFolder} title={t('dl.folder_open')}>
  <FolderOpen size={15} />
</button>
          </div>

          {#if activeDownloads.length > 0}
            <div class="bulk-actions">
              <button class="bulk-btn" onclick={pauseAllDownloads} title={t('dl.pause_all_tip')}>
                <Pause size={13} />
                <span>{t('dl.pause_all')}</span>
              </button>
              <button class="bulk-btn resume" onclick={resumeAllDownloads} title={t('dl.resume_all_tip')}>
                <Play size={13} />
                <span>{t('dl.resume_all')}</span>
              </button>
              <button class="bulk-btn cancel" onclick={cancelAllDownloads} title={t('dl.cancel_all_tip')}>
                <XCircle size={13} />
                <span>{t('dl.cancel_all')}</span>
              </button>
            </div>
          {/if}
        </div>

        <p class="hint">
          {t('dl.hint')}
        </p>

<div class="list-area results-list">
          {#if downloadSubTab === 'downloading'}
            {#if activeDownloads.length === 0}
              <div class="center-msg muted">{t('dl.empty.active')}</div>
            {:else}
              {#each activeDownloads as task (task.taskId)}
                <DownloadCard
                  {task}
                  onPause={pauseDownload}
                  onResume={resumeDownload}
                  onCancel={cancelDownload}
                  onRequeue={requeueFromDownload}
                />
              {/each}
            {/if}
          {:else}
            {#if completedDownloads.length === 0}
              <div class="center-msg muted">{t('dl.empty.completed')}</div>
            {:else}
              {#each completedDownloads as task (task.taskId)}
                <DownloadCard {task} />
              {/each}
            {/if}
          {/if}
        </div>

        <div class="bottom-tabs">
          <button
            class:active={downloadSubTab === 'downloading'}
            onclick={() => (downloadSubTab = 'downloading')}
          >
            <ArrowDownCircle size={16} />
            <span>{t('dl.tab.downloading')} ({activeDownloads.length})</span>
          </button>
          <button
            class:active={downloadSubTab === 'completed'}
            onclick={() => (downloadSubTab = 'completed')}
          >
            <CheckCircle2 size={16} />
            <span>{t('dl.tab.completed')} ({completedDownloads.length})</span>
          </button>
        </div>

      {:else if activeSidebar === 'history'}

        <HistoryPage
          bind:entries={historyEntries}
          onClear={() => syncHistory([])}
          onRemove={(id) => syncHistory(historyEntries.filter((e) => e.id !== id))}
          onRequeue={requeueFromHistory}
          onRequeueBatch={requeueBatchFromHistory}
        />

   {:else if activeSidebar === 'playlists'}
     <PlaylistsPage onExplore={exploreSavedUrl} />

   {:else if activeSidebar === 'source'}
     <SourceViewerPage />

   {:else if activeSidebar === 'sniffer'}
     <div class="embedded-page-wrap">
       <SnifferModal
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
         onDownloadStream={handleDownloadSniffedStream}
       />
     </div>

   {:else if activeSidebar === 'logs'}
     <div class="embedded-page-wrap">
       <LogsModal
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
         bind:logs={appLogs}
         bind:writeFileLog
       />
     </div>

   {:else if activeSidebar === 'settings'}
     <div class="embedded-page-wrap">
       <SettingsModal
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
         onOpenTools={() => (activeSidebar = 'tools')}
       />
     </div>

   {:else if activeSidebar === 'help'}
     <div class="embedded-page-wrap">
       <YtdlpHelpModal
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
       />
     </div>

   {:else if activeSidebar === 'info'}
     <div class="embedded-page-wrap">
       <AboutModal
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
       />
     </div>

   {:else if activeSidebar === 'tools'}
     <div class="embedded-page-wrap">
       <ToolsPage
         bind:open={() => true, (v) => { if (!v) activeSidebar = 'search'; }}
         bind:tools={binaryTools}
         onOpenSetup={() => (showToolsSetup = true)}
       />
     </div>

      {:else}
        <div class="empty-view">
          Section: <strong>{activeSidebar}</strong>
        </div>
      {/if}
        </div>
      {/key}
    </main>
  </div>

  <ErrorToast bind:visible={showError} />
  <ToolsSetupModal bind:open={showToolsSetup} bind:tools={binaryTools} />
  <YoutubePreviewModal bind:videoId={previewVideoId} title={previewTitle} url={previewUrl} />

  {#if successToast}
    <div class="success-toast">
      <span class="check-circle">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
          <polyline points="20 6 9 17 4 12" />
        </svg>
      </span>
      <span>{successToast}</span>
    </div>
  {/if}
</div>


{#if showResetConfirm}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="confirm-backdrop" onclick={() => (showResetConfirm = false)}>
    <div class="confirm-box" onclick={(e) => e.stopPropagation()}>
      <h4>{t('reset.title')}</h4>
      <p>{t('reset.desc')}</p>
      <div class="confirm-actions">
        <button type="button" class="btn-no" onclick={() => (showResetConfirm = false)}>
          {t('reset.no')}
        </button>
        <button type="button" class="btn-yes" onclick={confirmResetForm}>
          {t('reset.yes')}
        </button>
      </div>
    </div>
  </div>
{/if}

{#if globalTip}
  <div
    class="global-dark-tooltip"
    style="left: {Math.max(12, globalTip.x)}px; top: {globalTip.y}px; transform: {globalTip.alignRight ? 'translateX(-100%)' : globalTip.x < 160 ? 'translateX(0)' : 'translateX(-50%)'};"
  >
    {globalTip.text}
  </div>
{/if}



<style>
  @import '$lib/styles/page.css';

  @keyframes gifFadeIn {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  .workspace-fade {
    display: flex;
    flex-direction: column;
    flex: 1;
    width: 100%;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    animation: gifFadeIn 0.45s ease forwards;
  }

  .embedded-page-wrap {
    display: flex;
    flex-direction: column;
    flex: 1;
    width: 100%;
    height: 100%;
    overflow: hidden;
    position: relative;
  }

  .embedded-page-wrap :global(> div) {
    position: relative !important;
    inset: auto !important;
    width: 100% !important;
    height: 100% !important;
    background: transparent !important;
    backdrop-filter: none !important;
    padding: 0 !important;
    z-index: 1 !important;
  }

  .embedded-page-wrap :global(> div > div) {
    width: 100% !important;
    max-width: 100% !important;
    height: 100% !important;
    max-height: 100% !important;
    border-radius: 0 !important;
    box-shadow: none !important;
    border: none !important;
  }

</style>

