<script lang="ts">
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

  import {
    FolderOpen,
    FolderSearch,
    ArrowDownCircle,
    CheckCircle2,
    Search,
    ChevronDown,
    Loader2,
    Pause,
    Play,
    XCircle,
    X,
    ClipboardPaste,
    RotateCcw,
    ListVideo,
	Link,
	FileText
  } from '@lucide/svelte';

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

  function isDirectAria2Url(q: string): boolean {
    const clean = q.trim();
    if (clean.startsWith('magnet:?')) return true;
    if (!clean.startsWith('http://') && !clean.startsWith('https://')) return false;
    const pathOnly = clean.split('?')[0].toLowerCase();
    return /\.(mp4|mkv|webm|avi|mov|mp3|flac|wav|m4a|zip|rar|7z|iso|exe|msi|pdf|torrent)$/.test(pathOnly);
  }

  async function checkClipboardForUrl() {
    try {
      const text = (await invoke<string>('read_clipboard_text')).trim();
      if (
        text &&
        text !== lastSeenClipboard &&
        text !== searchQuery.trim() &&
        (text.startsWith('http://') || text.startsWith('https://'))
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
  let clipStart = $state('');
  let clipEnd = $state('');
  let previewVideoId = $state<string | null>(null);
  let previewTitle = $state('');
  let previewUrl = $state('');
  let showAbout = $state(false);
  let downloadSubTab = $state<'downloading' | 'completed'>('downloading');
  let showError = $state(false);
  let downloadPath = $state('');
  let searchQuery = $state('');
  let searchType = $state('auto');
  let searchEngine = $state('ytsearch12');
  let isExtracting = $state(false);
  let extractError = $state('');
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
    queueDownload(
      {
        id: `sniff-${Date.now()}`,
        title: stream.title || 'Stream Web',
        webpage_url: stream.url,
        thumbnail: '',
        duration: '',
        uploader: 'Web Sniffer',
        formats: [{ format_id: 'best', label: stream.streamType, ext: 'mp4', size_str: '' }]
      },
      { format_id: 'best', label: stream.streamType, ext: 'mp4', size_str: '' }
    );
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

    const ariaLinks = urls.filter((u) => isDirectAria2Url(u));
    const mediaLinks = urls.filter((u) => !isDirectAria2Url(u));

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
            searchEngine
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
    if (!searchQuery.trim() || isExtracting) return;

    const detectedUrls = extractUrlsFromText(searchQuery);
    if (detectedUrls.length > 1 || (detectedUrls.length === 1 && detectedUrls[0] !== searchQuery.trim())) {
      searchQuery = '';
      await processExtractedUrls(detectedUrls);
      return;
    }

    if (isDirectAria2Url(searchQuery)) {
      const rawUrl = searchQuery.trim();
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
      searchQuery = '';

      invoke('start_aria2_download', {
        taskId: task.taskId,
        url: task.url,
        outputDir: downloadPath
      }).catch((err) => {
        downloads = downloads.map((d) =>
          d.taskId === task.taskId ? { ...d, status: 'error', error: String(err) } : d
        );
      });
      return;
    }

    isExtracting = true;
    extractError = '';

    try {
      const items = await invoke<MediaItem[]>('extract_media_info', {
        query: searchQuery,
        searchEngine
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


  function triggerBackendDownload(task: DownloadTask & { customSubs?: string[] }) {
    const ariaEnabled = binaryTools.find((t) => t.id === 'aria2c')?.enabled ?? false;
    downloads = downloads.map((d) =>
      d.taskId === task.taskId
        ? { ...d, status: 'downloading', speed: t('dl.starting'), error: undefined }
        : d
    );

    const baseSettings = getSavedSettings();
    const hasCustomSubs = task.customSubs && task.customSubs.length > 0;

    invoke('start_media_download', {
      taskId: task.taskId,
      url: task.url,
      formatId: task.formatId,
      outputDir: downloadPath,
      useAria2c: ariaEnabled,
      settings: {
        ...baseSettings,
        embed_subs: hasCustomSubs ? true : baseSettings.embed_subs,
        sub_langs: hasCustomSubs ? task.customSubs : baseSettings.sub_langs,
        clip_start: clipStart.trim(),
        clip_end: clipEnd.trim()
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
    selectedSubs?: string[]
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
        customSubs: selectedSubs
      } as DownloadTask & { customSubs?: string[] },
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
    showSettings = false;
    showAbout = false;
    showTools = false;
    showSniffer = false;
    showHelp = false;
    showLogs = false;

    if (id === 'settings') {
      showSettings = true;
    } else if (id === 'info') {
      showAbout = true;
    } else if (id === 'tools') {
      showTools = true;
    } else if (id === 'sniffer') {
      showSniffer = true;
    } else if (id === 'folder') {
      openDownloadFolder();
    } else if (id === 'help') {
      showHelp = true;
    } else if (id === 'logs') {
      showLogs = true;
    } else if (id === 'reset') {
      showResetConfirm = true;
    } else {
      activeSidebar = id;
    }
  }
</script>

<div class="app-shell">
  <TitleBar />
  <div class="main-body">
    <Sidebar
      activeTab={activeSidebar}
      onSelect={handleSidebarSelect}
      {activeDownloadsCount}
      historyCount={historyEntries.length}
    />

    <main class="workspace">
      {#if activeSidebar === 'search'}
        <div class="search-bar">
          <div class="search-input-wrap">
            <Link size={15} color="#9ca3af" />
            <div class="field-box">
              <input
                id="main-search-input"
                type="text"
                bind:value={searchQuery}
                onkeydown={(e) => e.key === 'Enter' && handleSearch()}
                placeholder=" "
              />
              <label for="main-search-input" class="floating-label">
                {t('search.placeholder')}
              </label>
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
              <option value="ytsearch12">12</option>
              <option value="ytsearch25">25</option>
              <option value="ytsearch50">50</option>
              <option value="ytsearch100">100</option>
            </select>
            <ChevronDown size={14} class="chevron" />
          </div>

          <div class="clip-wrap" title={t('search.trim_tip')}>
            <input
              type="text"
              bind:value={clipStart}
              placeholder={t('search.trim_start')}
            />
            <span class="clip-sep">-</span>
            <input
              type="text"
              bind:value={clipEnd}
              placeholder={t('search.trim_end')}
            />
            {#if clipStart || clipEnd}
              <button
                type="button"
                class="clear-clip-btn"
                onclick={() => {
                  clipStart = '';
                  clipEnd = '';
                }}
                title={t('search.clear_trim')}
              >
                <X size={12} />
              </button>
            {/if}
          </div>

          <button
            type="button"
            class="folder-btn"
            onclick={handleImportBatchFile}
            title={t('search.batch_tip')}
            style="height: 36px; width: 36px; flex-shrink: 0;"
          >
            <FileText size={16} color="#4b5563" />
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
              <FolderSearch size={15} color="#4b5563" />
            </button>
            <button class="folder-btn" onclick={openDownloadFolder} title={t('dl.folder_open')}>
              <FolderOpen size={15} color="#00aeec" />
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
        />
      {:else if activeSidebar === 'playlists'}
        <PlaylistsPage onExplore={exploreSavedUrl} />

      {:else}
        <div class="empty-view">
          Section: <strong>{activeSidebar}</strong>
        </div>
      {/if}
    </main>
  </div>

  <AboutModal bind:open={showAbout} />
  <ErrorToast bind:visible={showError} />
  <SnifferModal bind:open={showSniffer} onDownloadStream={handleDownloadSniffedStream} />
  <SettingsModal bind:open={showSettings} onOpenTools={() => (showTools = true)} />
  <YtdlpHelpModal bind:open={showHelp} />
  <LogsModal bind:open={showLogs} bind:logs={appLogs} bind:writeFileLog />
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

<ToolsPage
  bind:open={showTools}
  bind:tools={binaryTools}
  onOpenSetup={() => {
    showTools = false;
    showToolsSetup = true;
  }}
/>

<style>
  .clear-clip-btn {
    background: none;
    border: none;
    color: #71717a;
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    transition: all 0.12s;
  }
  .clear-clip-btn:hover {
    color: #f87171;
    background: rgba(239, 68, 68, 0.14);
  }

  .clip-wrap {
    display: flex;
    align-items: center;
    height: 100%;
    border-left: 1px solid #27272a;
    padding: 0 6px;
    background: #18181b;
    flex-shrink: 0;
  }
  .clip-wrap input {
    width: 74px;
    border: none;
    outline: none;
    background: transparent;
    font-size: 11.5px;
    color: #f4f4f5;
    text-align: center;
  }
  .clip-wrap input::placeholder {
    color: #71717a;
  }
  .clip-sep {
    color: #71717a;
    font-size: 12px;
  }

  .app-shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: #0d0d0f;
    color: #f4f4f5;
    border: 1px solid #27272a;
  }
  .main-body {
    display: flex;
    flex: 1;
    overflow: hidden;
    background: #0d0d0f;
  }
  .workspace {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    padding: 12px 16px 0 16px;
    background: #0d0d0f;
  }

  .search-bar {
    display: flex;
    align-items: center;
    width: 100%;
    max-width: 100%;
    min-width: 0;
    height: 34px;
    border: 1px solid #27272a;
    border-radius: 4px;
    overflow: visible !important;
    background: #141416;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .search-bar:hover {
    border-color: #3f3f46;
  }
  .search-bar:focus-within {
    border-color: var(--primary-blue, #38bdf8);
    box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.18);
  }
  .search-input-wrap {
    position: relative;
    flex: 1;
    min-width: 60px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    height: 100%;
    color: #a1a1aa;
    overflow: visible !important;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .search-input-wrap:focus-within {
    border-color: #38bdf8 !important;
    box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.18);
  }
  .search-input-wrap input {
    flex: 1;
    width: 100%;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 13px;
    color: #f4f4f5;
  }
  .search-input-wrap input::placeholder {
    color: #71717a;
  }
  .select-wrap {
    position: relative;
    display: flex;
    align-items: center;
    height: 100%;
    border-left: 1px solid #27272a;
    background: #18181b;
    flex-shrink: 0;
  }
  .select-wrap select {
    appearance: none;
    border: none;
    outline: none;
    background: transparent;
    padding: 0 22px 0 8px;
    font-size: 12px;
    color: #d4d4d8;
    color-scheme: dark;
    cursor: pointer;
    height: 100%;
  }
  .search-submit {
    width: 48px;
    height: 100%;
    border: none;
    border-top-right-radius: 3px;
    border-bottom-right-radius: 3px;
    background: #0284c7;
    color: #ffffff;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 0.15s ease;
  }
  .search-submit:hover {
    background: #0369a1;
  }

  .results-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 0;
  }
  .center-msg {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font-size: 13px;
    color: #a1a1aa;
  }
  .center-msg.muted {
    color: #71717a;
  }
  .error-banner {
    background: rgba(239, 68, 68, 0.12);
    border: 1px solid rgba(248, 113, 113, 0.28);
    color: #fca5a5;
    font-size: 12.5px;
    padding: 10px 12px;
    border-radius: 6px;
  }

  .toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
  }
  .path-group {
    display: flex;
    align-items: center;
    flex: 1;
    border: 1px solid #27272a;
    border-radius: 4px;
    overflow: hidden;
    height: 32px;
    background: #141416;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .path-group:hover {
    border-color: #3f3f46;
  }
  .path-group:focus-within {
    border-color: var(--primary-blue, #38bdf8);
    box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.18);
  }
  .path-group .label {
    background: #18181b;
    padding: 0 10px;
    font-size: 12px;
    color: #a1a1aa;
    border-right: 1px solid #27272a;
    height: 100%;
    display: flex;
    align-items: center;
    white-space: nowrap;
  }
  .path-group input {
    flex: 1;
    border: none;
    padding: 0 10px;
    font-size: 12px;
    color: #f4f4f5;
    outline: none;
    background: #141416;
  }
  .folder-btn {
    border: none;
    background: #18181b;
    color: #a1a1aa;
    padding: 0 10px;
    height: 100%;
    cursor: pointer;
    border-left: 1px solid #27272a;
    display: flex;
    align-items: center;
    transition: all 0.12s;
  }
  .folder-btn:hover {
    background: #27272a;
    color: #f4f4f5;
  }

  .bulk-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .bulk-btn {
    height: 30px;
    padding: 0 10px;
    border: 1px solid #27272a;
    background: #141416;
    color: #a1a1aa;
    border-radius: 4px;
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .bulk-btn:hover {
    border-color: rgba(56, 189, 248, 0.45);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .bulk-btn.resume:hover {
    border-color: rgba(52, 211, 153, 0.4);
    color: #34d399;
    background: rgba(16, 185, 129, 0.12);
  }
  .bulk-btn.cancel:hover {
    border-color: rgba(248, 113, 113, 0.4);
    color: #f87171;
    background: rgba(239, 68, 68, 0.12);
  }

  .hint {
    font-size: 12px;
    color: var(--primary-blue, #38bdf8);
    margin-top: 8px;
  }
  .list-area {
    flex: 1;
    overflow-y: auto;
    color-scheme: dark;
  }
  .bottom-tabs {
    height: 42px;
    border-top: 1px solid #27272a;
    display: flex;
    align-items: center;
    gap: 24px;
  }
  .bottom-tabs button {
    background: none;
    border: none;
    font-size: 13px;
    color: #a1a1aa;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 6px;
    transition: color 0.12s;
  }
  .bottom-tabs button:hover {
    color: #f4f4f5;
  }
  .bottom-tabs button.active {
    color: var(--primary-blue, #38bdf8);
    font-weight: 500;
  }
  .empty-view {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #71717a;
    font-size: 14px;
  }
  .multi-bar {
    height: 44px;
    border-top: 1px solid #27272a;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: #0d0d0f;
  }
  .sel-all-btn {
    background: #141416;
    border: 1px solid #27272a;
    color: #d4d4d8;
    font-size: 12px;
    padding: 5px 12px;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .sel-all-btn:hover {
    border-color: rgba(56, 189, 248, 0.45);
    color: var(--primary-blue, #38bdf8);
    background: rgba(56, 189, 248, 0.12);
  }
  .multi-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .sel-count {
    font-size: 12px;
    color: #a1a1aa;
  }
  .queue-sel-btn {
    background: #0284c7;
    color: #ffffff;
    border: none;
    font-size: 12.5px;
    font-weight: 500;
    padding: 6px 14px;
    border-radius: 4px;
    cursor: pointer;
    transition: background 0.15s;
  }
  .queue-sel-btn:hover:not(:disabled) {
    background: #0369a1;
  }
  .queue-sel-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .clipboard-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    padding: 6px 10px;
    background: rgba(56, 189, 248, 0.1);
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 5px;
    font-size: 12px;
  }
  .clip-url {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: #7dd3fc;
  }
  .clip-action {
    background: #0284c7;
    color: #ffffff;
    border: none;
    border-radius: 4px;
    padding: 3px 10px;
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s;
  }
  .clip-action:hover {
    background: #0369a1;
  }

  .field-box {
    position: relative;
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    align-items: center;
  }
  .field-box input {
    width: 100%;
    height: 100%;
    border: none;
    outline: none;
    background: transparent;
    font-size: 13px;
    color: #f4f4f5;
  }
  .floating-label {
    position: absolute;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    font-size: 12.5px;
    color: #71717a;
    pointer-events: none;
    background: #141416;
    padding: 0 5px;
    border-radius: 3px;
    white-space: nowrap;
    transition: all 0.16s cubic-bezier(0.25, 0.1, 0.25, 1);
  }
  .field-box input:focus + .floating-label,
  .field-box input:not(:placeholder-shown) + .floating-label {
    top: -1px;
    left: -16px;
    transform: translateY(-50%);
    font-size: 11px;
    font-weight: 500;
    color: #38bdf8;
    background: #141416;
  }

  .confirm-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 400;
  }
  .confirm-box {
    width: 340px;
    max-width: 90vw;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 10px;
    padding: 18px 20px;
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.75);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .confirm-box h4 {
    margin: 0;
    font-size: 15px;
    color: #f4f4f5;
  }
  .confirm-box p {
    margin: 0;
    font-size: 12.5px;
    color: #a1a1aa;
    line-height: 1.45;
  }
  .confirm-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 6px;
  }
  .btn-no,
  .btn-yes {
    height: 32px;
    padding: 0 14px;
    border-radius: 5px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.12s;
  }
  .btn-no {
    border: 1px solid #2e2e33;
    background: #1c1c1f;
    color: #d4d4d8;
  }
  .btn-no:hover {
    background: #27272a;
    color: #f4f4f5;
  }
  .btn-yes {
    border: none;
    background: #dc2626;
    color: #ffffff;
  }
  .btn-yes:hover {
    background: #b91c1c;
  }

  .success-toast {
    position: fixed;
    top: 58px;
    left: 50%;
    transform: translateX(-50%);
    background: #18181b;
    color: #f4f4f5;
    padding: 12px 22px;
    border-radius: 6px;
    border: 1px solid #27272a;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.7);
    display: inline-flex;
    align-items: center;
    gap: 12px;
    font-size: 14.5px;
    font-weight: 400;
    z-index: 500;
    pointer-events: none;
    animation: toastPop 0.25s cubic-bezier(0.2, 0.8, 0.2, 1) forwards;
  }
  .check-circle {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: #16a34a;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  @keyframes toastPop {
    from {
      opacity: 0;
      transform: translate(-50%, -10px);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0);
    }
  }

  .playlist-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(56, 189, 248, 0.14);
    border: 1px solid rgba(56, 189, 248, 0.25);
    color: var(--primary-blue, #38bdf8);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    flex-shrink: 0;
  }

</style>

