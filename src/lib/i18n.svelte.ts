import { invoke } from '@tauri-apps/api/core';

export interface LanguagePack {
  code: string;
  name: string;
  strings: Record<string, string>;
}

export const defaultEnglishStrings: Record<string, string> = {
  // Sidebar & Navigation
  'nav.search': 'Extract URL / Search',
  'nav.playlists': 'Playlists & Channels',
  'nav.sniffer': 'Web Traffic Sniffer',
  'nav.history': 'Chronology',
  'nav.downloads': 'Download',
  'nav.logs': 'Real-time Logs',
  'nav.folder': 'Open Downloads Folder',
  'nav.tools': 'Tools',
  'nav.settings': 'YT-DLP settings',
  'nav.about': 'Info',
  'nav.help': 'YT-DLP Help',
  'nav.reset': 'Reset App',
  // Search & Main Workspace
  'search.placeholder': 'Paste a URL or search for keywords...',
  'search.extracting': 'Metadata extraction in progress...',
  'search.empty': 'Paste a link or search for keywords on YouTube and press Enter.',
  'search.select_all': 'Select all',
  'search.deselect_all': 'Deselect all',
  'search.clear': 'Clear list',
  'search.download_selected': 'Download selected items',
  'search.selected_count': 'selected',
  // MediaCard & Tabs
  'card.download': 'Download',
  'card.tab.video': 'Video',
  'card.tab.audio': 'Audio',
  'card.tab.mp3': 'MP3',
  'card.tab.subtitles': 'Subtitles',
  'card.mode.muxed': 'Video + Audio',
  'card.mode.video_only': 'Video Only',
  'card.mode.audio_only': 'Audio Only',
  'card.mode.merge_video': 'Merge with Video',
  // Downloads Tab
  'dl.folder': 'Downloads folder',
  'dl.folder_change': 'Click to change folder',
  'dl.folder_choose': 'Choose folder...',
  'dl.folder_open': 'Open in File Explorer',
  'dl.hint': 'Double-click a card to pause/resume, or use the quick-action buttons.',
  'dl.tab.downloading': 'Downloading',
  'dl.tab.completed': 'Completed',
  'dl.empty.active': 'No active downloads at the moment.',
  'dl.empty.completed': 'No files completed in this session.',
  'dl.completed': 'Completed',
  'dl.open': 'Open',
  'dl.pause_all': 'Break',
  'dl.resume_all': 'Resume',
  'dl.cancel_all': 'Stop',
  'dl.ffmpeg_processing': 'Processing with FFmpeg...',
  'dl.paused': 'Paused',
  'dl.connecting': 'Connecting / Processing...',
  'dl.wait': 'Wait...',
    // About Modal
  'about.close': 'Close',
  'about.subtitle': 'Fast desktop client for downloading videos, playlists, and audio in high quality.',
  'about.created_by': 'Created by',
  'about.version': 'Software version',
  'about.engine': 'Extractor engine',
  'about.framework': 'Framework',
  'about.supported_sites': 'Supported sites',
  'about.complete_list': 'Complete list (1000+)',
  'about.options': 'Options',
  'about.ytdlp_options': 'yt-dlp options',
  'about.footer_personal': 'Personal use • Based on Open Source components',
  'about.footer_license': 'Released under MIT License',
    // Logs Panel
  'logs.title': 'Real-time Logs',
  'logs.filter_placeholder': 'Filter by keyword...',
  'logs.open_folder': 'Open Log Folder',
  'logs.empty': 'No logs recorded yet.',
  'logs.save_to_file': 'Save logs to file',
  'logs.clear': 'Clear Real-time Logs',
    // Titlebar
  'titlebar.by': 'by',
  'titlebar.minimize': 'Minimize',
  'titlebar.maximize': 'Maximize',
  'titlebar.close': 'Close',
  // Video Preview Modal
  'preview.drag': 'Drag to move the window',
  'preview.title': 'Video Preview',
  'preview.open_yt': 'Open on YouTube',
  'preview.close': 'Close preview',
  // Help Modal
  'help.title': 'YT-DLP Help',
  'help.loading': 'Loading yt-dlp --help...',
  'help.empty_output': 'Empty output from yt-dlp --help.',
  'help.search_placeholder': 'Search option (e.g. --sub-langs)...',
  'help.no_matches': 'No matching options found.',
  // History Panel
  'hist.no_path': 'File path not recorded for this entry.',
  'hist.open_error': 'Unable to open the file:',
  'hist.moved_or_deleted': 'It may have been moved or deleted.',
  'hist.filter_placeholder': 'Filter by title or link in the history...',
  'hist.clear': 'Clear history',
  'hist.empty': 'No downloads in history.',
  'hist.requeue': 'Re-queue download',
  'hist.copy_link': 'Copy link',
  'hist.remove': 'Remove from history',
  // Error Toast
  'toast.error_title': 'Opening in file manager failed',
  'toast.error_default': 'The specified file could not be found.',
  // Error Log Modal
  'errlog.title': 'Error Log',
  'errlog.copied': 'Copied',
  'errlog.copy': 'Copy',
  'errlog.clean': 'Clean',
  'errlog.empty': 'No errors recorded in this session.',
    // Playlists Panel
  'pl.saved_playlist': 'Playlist saved',
  'pl.saved_channel': 'Channel saved',
  'pl.name_placeholder': 'Playlist or Channel name...',
  'pl.url_placeholder': 'Paste playlist or channel URL...',
  'pl.add': 'Add',
  'pl.empty': 'No saved channels or playlists. Add one above to explore it with a single click.',
  'pl.open_browser': 'Open in browser',
  'pl.explore': 'Explore videos',
  'pl.remove': 'Remove',
  // Stream Sniffer Modal
  'sniffer.title': 'Sniffer Web Streams (HLS/DASH/MP4)',
  'sniffer.listening': 'Listening...',
  'sniffer.placeholder': 'Paste the URL of the webpage to be analyzed (e.g. https://...)',
  'sniffer.stop': 'Stop',
  'sniffer.start': 'Start Sniffer',
  'sniffer.empty_listening': 'Analyzing the page in the background... Please wait a few seconds for the player to start the stream.',
  'sniffer.empty_idle': 'Enter the URL of a page containing an embedded video and press Start Sniffer.',
  'sniffer.copy_url': 'Copy direct URL',
  'sniffer.auto_max': 'Auto (Max)',
  'tools.badge.required': 'REQUIRED',
  'tools.badge.essential': 'ESSENTIAL',
  'tools.role.yt-dlp': 'Main extraction and download engine',
  'tools.role.ffmpeg': 'Audio/video muxing and conversion',
  'tools.role.ffprobe': 'Analysis of multimedia streams and metadata',
  'tools.role.aria2c': 'Multi-connection accelerated download',
  'tools.role.deno': 'JavaScript runtime for extracting web challenges',
  'tools.role.atomicparsley': 'Writing tags and covers on MP4/M4A',
  // Settings Modal
  'settings.title': 'Settings',
  'settings.tab.general': 'General',
  'settings.tab.av': 'Audio & Video',
  'settings.tab.subtitles': 'Subtitles',
  'settings.tab.metadata': 'Metadata',
  'settings.lang.title': 'Interface language',
  'settings.lang.desc': 'Select built-in English or load a custom .json language file',
  'settings.lang.import': 'Import .json',
  'settings.lang.export': 'Export template',
  'settings.cancel': 'Cancel',
  'settings.save': 'Save Settings',
    // Tools Setup Modal
  'setup.log_init': '[Init] Connecting to the Rust backend...',
  'setup.title': 'YT-DLP Component Management',
  'setup.subtitle': 'Verify, download, or update the executables managed by the app.',
  'setup.status_lbl': 'TOOL STATUS',
  'setup.all_installed': 'All 6 tracks are installed',
  'setup.pending_install': 'binaries require local installation',
  'setup.size_lbl': 'PACKAGE DIMENSIONS',
  'setup.reinstall_btn': 'Force reinstall / Update all',
  'setup.install_btn': 'Download and install components',
  'setup.config_title': 'Tool Configuration',
  'setup.config_subtitle': 'Installing local binary package...',
  'setup.overall_lbl': 'OVERALL PROGRESS',
  'setup.downloading_lbl': 'Downloading...',
  'setup.active_tool_lbl': 'ACTIVE INSTRUMENT',
  'setup.state_lbl': 'STATE',
  'setup.extracting_lbl': 'Downloading and extracting...',
  'setup.session_tools_lbl': 'TOOLS IN THIS SESSION',
  'search.analyze_tip': 'Analyze links or search',
  'settings.lang.import_tip': 'Load a .json translation file into AppData',
  'settings.lang.export_tip': 'Save the base JSON template to translate',
  'settings.lang.delete_tip': 'Remove this language file',
  'logs.level_all': 'ALL',
  'logs.level_debug': 'DEBUG',
  'logs.level_info': 'INFO',
  'logs.level_warn': 'WARN',
  'logs.level_error': 'ERROR',
    // Settings Modal - General & Sliders
  'settings.gen.conflict': 'If the file already exists',
  'settings.gen.conflict_desc': 'What to do if a duplicate file exists in the folder',
  'settings.gen.skip': 'Skip download',
  'settings.gen.overwrite': 'Overwrite file',
  'settings.gen.creator': 'Creator / Author name',
  'settings.gen.creator_desc': 'Displayed in the About section',
  'settings.gen.creator_ph': 'Your name...',
  'settings.gen.template': 'File name format',
  'settings.gen.template_desc': 'YT-DLP save template',
  'settings.gen.concurrent': 'Max simultaneous downloads',
  'settings.gen.concurrent_desc': 'Extra items will wait automatically in queue',
  'settings.gen.queue_lbl': 'Concurrent queue',
  'settings.conc.1_lbl': '1 (Sequential)',
  'settings.conc.1_desc': 'Downloads one file at a time in strict order',
  'settings.conc.2_lbl': '2 downloads',
  'settings.conc.2_desc': 'Light multitasking with minimal bandwidth split',
  'settings.conc.3_lbl': '3 downloads (Default)',
  'settings.conc.3_desc': 'Balanced queue speed for everyday use',
  'settings.conc.5_lbl': '5 downloads',
  'settings.conc.5_desc': 'Fast batch downloading for playlists',
  'settings.conc.10_lbl': '10 downloads',
  'settings.conc.10_desc': 'Maximum parallel queue throughput',
  'settings.gen.speed': 'Download speed limit',
  'settings.gen.speed_desc': 'Maximum bandwidth per single download',
  'settings.gen.throttle_lbl': 'Bandwidth throttle',
  'settings.spd.0_lbl': 'Unlimited',
  'settings.spd.0_desc': 'Uses full available network bandwidth',
  'settings.spd.1_desc': 'Low bandwidth cap for background downloads',
  'settings.spd.2_desc': 'Moderate cap while browsing or streaming',
  'settings.spd.5_desc': 'Steady high-speed limit per task',
  'settings.spd.10_desc': 'Fast download cap for high-speed fiber',
  'settings.spd.20_desc': 'Ultra-high cap before full unlimited speed',
  'settings.gen.tools': 'Download and conversion engines',
  'settings.gen.tools_desc': 'Check the status of or update yt-dlp, FFmpeg, and aria2c',
  'settings.gen.manage_tracks': 'Manage tracks',
  'settings.gen.clean_portable': 'Clean AppData & Tools (Portable Reset)',
  'settings.gen.clean_portable_desc': 'Removes yt-dlp, FFmpeg, cache, history, and logs from this PC',
  'settings.gen.clean_btn': 'Clean Data',
  'settings.gen.confirm_clean': 'Confirm Clean',
  // Settings Modal - Audio & Video
  'settings.av.streams': 'Download streams',
  'settings.av.streams_desc': 'Select whether to include video, audio, or both',
  'settings.av.compat': 'Compatible video mode (H.264 / AAC)',
  'settings.av.compat_desc': 'Prefer widely supported codecs instead of AV1/VP9',
  'settings.av.res': 'Preferred resolution',
  'settings.av.res_desc': 'Quality automatically selected on cards',
  'settings.av.best_q': 'Best Quality (Video-Audio)',
  'settings.av.audio_lang': 'Preferred audio language',
  'settings.av.audio_lang_desc': 'Search query for multi-language videos on YouTube',
  'settings.av.lang_it_en': 'Italian → English → Original (Default)',
  'settings.av.lang_orig': 'Original language only',
  'settings.av.lang_en': 'English → Original',
  'settings.av.lang_es': 'Spanish → Original',
  'settings.av.lang_fr': 'French → Original',
  'settings.av.lang_de': 'German → Original',
  'settings.av.lang_all': 'All audio tracks (Multi-track)',
  'settings.av.vcodec': 'Preferred video codec',
  'settings.av.vcodec_desc': 'Select specific video encoding priority',
  'settings.av.acodec': 'Preferred audio codec',
  'settings.av.acodec_desc': 'Select audio stream or conversion codec',
  'settings.av.auto_def': 'Auto (Default)',
  'settings.av.container': 'Container format',
  'settings.av.container_desc': 'Video (MP4, WebM, MKV) or Audio-only container',
  'settings.av.vid_containers': 'Video Containers',
  'settings.av.aud_containers': 'Audio Containers',
  'settings.av.ffmpeg_merge': 'Merge tracks with FFmpeg',
  'settings.av.ffmpeg_merge_desc': 'Combines high-definition video and audio streams',
  'settings.av.chapters': 'Embed chapters',
  'settings.av.chapters_desc': 'Add chapter bookmarks to the video file',
  'settings.av.sponsorblock': 'Remove SponsorBlock segments',
  'settings.av.sponsorblock_desc': 'Automatically cut intros and sponsors on YouTube',
  // Tools Modal
  'tools.title': 'Tools',
  'tools.control_error': 'Control error',
  'tools.updating_msg': 'Updating yt-dlp & Deno...',
  'tools.updated_msg': 'yt-dlp and Deno have been updated.',
  'tools.update_error': 'Update error',
  'tools.update_tip': 'Update yt-dlp to the latest version',
  'tools.updating_btn': 'Update...',
  'tools.update_btn': 'Update yt-dlp & Deno',
  'tools.bin_tip': 'Open binaries folder',
  'tools.bin_btn': 'Bin folder',
  'tools.aria_tip': 'Enable multi-connection acceleration',
  'tools.active': 'Active',
  'tools.ready': 'Ready',
  'tools.missing': 'Missing',
  'tools.repair_btn': 'Help installation / Repair tools',
  // Settings Modal - Subtitles & Metadata
  'settings.sub.embed': 'Include subtitles',
  'settings.sub.embed_desc': 'Insert the selected subtitles into the container',
  'settings.sub.auto': 'Include automatically generated subtitles',
  'settings.sub.auto_desc': 'Also download the automatic transcripts from YouTube',
  'settings.sub.langs': 'Subtitle languages',
  'settings.sub.langs_desc': 'Select one or more languages to include',
  'lang.it': 'Italian',
  'lang.en': 'English',
  'lang.es': 'Spanish',
  'lang.fr': 'French',
  'lang.de': 'German',
  'lang.pt': 'Portuguese',
  'lang.ru': 'Russian',
  'lang.ja': 'Japanese',
  'lang.zh': 'Chinese',
  'lang.all': 'All languages',
  'settings.meta.thumb': 'Embed thumbnail',
  'settings.meta.thumb_desc': 'Set the video cover in the file preview',
  'settings.meta.embed': 'Embed metadata',
  'settings.meta.embed_desc': 'Save title, author, date, and description in the tags',
  'settings.meta.infojson': 'Save file .info.json',
  'settings.meta.infojson_desc': 'Export all raw metadata alongside the video',
  'search.playlist_detected': 'Playlist or Radio URL detected',
  'search.clear_search': 'Clear search',
  'search.yt_results': 'YouTube Results',
  'search.trim_tip': 'Optional time trim (e.g. 01:20 to 03:45)',
  'search.trim_start': 'Start 00:00',
  'search.trim_end': 'End 00:00',
  'search.clear_trim': 'Clear trim times',
  'search.analyze_btn': 'Analyze',
  'search.ignore_btn': 'Ignore',
  'dl.starting': 'Starting...',
  'dl.in_queue': 'In queue...',
  'dl.toast_completed': 'Download completed',
  'dl.pause_all_tip': 'Pause everything',
  'dl.resume_all_tip': 'Resume everything',
  'dl.cancel_all_tip': 'Cancel all',
  'reset.title': 'Reset search form?',
  'reset.desc': 'All search fields, trim times, and current results will be cleared.',
  'reset.no': 'No',
  'reset.yes': 'Yes, reset',
  'card.desc_tip': 'Description',
  'pl.type_channel': 'Channel',
  'pl.type_playlist': 'Playlist',

};


let currentCode = $state<string>('en');
let customPacks = $state<LanguagePack[]>([]);

export const i18n = {
  get code() {
    return currentCode;
  },
  get packs() {
    return customPacks;
  },
  setLanguage(code: string) {
    currentCode = code || 'en';
    try {
      localStorage.setItem('dvm_ui_lang', currentCode);
    } catch {}
  },
  async init() {
    try {
      const saved = localStorage.getItem('dvm_ui_lang');
      if (saved) currentCode = saved;
    } catch {}
    await this.refreshPacks();
  },
  async refreshPacks() {
    try {
      const list = await invoke<LanguagePack[]>('list_custom_languages');
      customPacks = list ?? [];
      if (currentCode !== 'en' && !customPacks.some((p) => p.code === currentCode)) {
        currentCode = 'en';
      }
    } catch {
      customPacks = [];
    }
  },
  getTemplateJson(): string {
    return JSON.stringify(
      {
        code: 'it',
        name: 'Italiano',
        strings: defaultEnglishStrings
      },
      null,
      2
    );
  }
};

export function t(key: string): string {
  if (currentCode !== 'en') {
    const activePack = customPacks.find((p) => p.code === currentCode);
    const translated = activePack?.strings?.[key];
    if (translated && translated.trim().length > 0) {
      return translated;
    }
  }
  return defaultEnglishStrings[key] ?? key;
}
