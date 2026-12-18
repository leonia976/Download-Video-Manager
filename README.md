# DVM — Desktop Video & Media Downloader
## Screenshots

<p align="center">
<img width="1188" height="850" alt="1" src="https://github.com/user-attachments/assets/a5223f90-705a-443c-947a-9a75a0a99946" />
<img width="1188" height="850" alt="2" src="https://github.com/user-attachments/assets/7aafa19a-acc0-4c78-9a56-a43343d5ccb7" />
  <img width="1188" height="850" alt="dvm_VIB4eM5Dx3" src="https://github.com/user-attachments/assets/b612a0d0-2a74-4f1a-8833-4bf11c0da46e" />
<img width="1188" height="850" alt="3" src="https://github.com/user-attachments/assets/1203dbe2-c72e-48bb-9b63-f6ec48ef3eaa" />
<img width="1188" height="850" alt="4" src="https://github.com/user-attachments/assets/7d560d92-893f-43d8-876f-a569ce376fad" />
<img width="1188" height="850" alt="5" src="https://github.com/user-attachments/assets/d8017989-cee8-4602-a3ac-834700a9e90b" />

</p>

---
A fast, lightweight, modern desktop application for Windows built with **Tauri v2**, **Rust**, and **SvelteKit (Svelte 5)**. DVM integrates `yt-dlp`, `FFmpeg`, `aria2c`, `Deno`, and an embedded WebView network sniffer into a clean, responsive interface.

---

## Download & Releases

Download the latest portable Windows executable (`dvm.exe`) directly from the **Releases** page:

1. Go to **[Releases](https://github.com/leonia976/Download-Video-Manager/releases)** and download `dvm.exe` `Setup.exe` `Setup.msi` (or the latest `.zip` archive).
2. Place `dvm.exe` in any folder of your choice (no installation required).
3. Launch `dvm.exe` and open **Settings → Tools** to automatically download/update `yt-dlp`, `FFmpeg`, `aria2c`, and `Deno` on first run.

---

## Key Features

### Media Extraction & Search
* **Universal URL & Keyword Search:** Extract metadata, thumbnails, descriptions, and streams from YouTube and hundreds of supported sites, or search directly by keywords (`12`, `25`, `50`, or `100` results).
* **Smart Batch & Dirty-Text URL Extractor:** Paste raw text blocks with mixed characters, symbols, or multiple URLs—or import a `.txt` / `.csv` / `.md` file—to automatically extract, clean, deduplicate, and queue all valid links.
* **Playlist & Radio Mix Support:** Automatically detects playlists and mixes, allowing selective or bulk downloading.
* **Time-Range Trimming:** Cut and download specific segments (`HH:MM:SS` or `MM:SS`) without downloading the entire video.

### High-Speed Multi-Engine Downloading
* **yt-dlp + FFmpeg Integration:** Select exact video resolutions (up to 4K/8K HDR, AV1/VP9/H.264), audio-only presets (`MP3` 128–320 kbps, `M4A`, `OPUS`), multi-language audio tracks, and embedded or separate subtitles.
* **aria2c 16-Connection Accelerator:** Automatically accelerates direct file links (`.mp4`, `.mkv`, `.zip`, `.iso`, etc.) and `magnet:?` links using multi-threaded connections.
* **Live Queue & Speed Sparklines:** Manage concurrent downloads (`1` to `10` simultaneous tasks), set bandwidth limits (`1 MB/s` to `Unlimited`), pause/resume individual or bulk tasks, and monitor real-time throughput curves per download card.
* **SponsorBlock & Metadata Embedding:** Automatically skip sponsor segments, embed chapters, cover thumbnails, and metadata tags.

### Built-in Web Stream Sniffer
* **Embedded Network Interceptor:** Open any webpage in a background WebView to capture hidden `.m3u8` (HLS master/variant playlists), `.mpd` (DASH), and direct `.mp4` streams along with required `Referer` headers.

### Activity History & Customization
* **Interactive Activity Heatmap:** GitHub-style contribution calendar (`30`, `90`, or `365` days) tracking daily downloads, active days, and consecutive streaks with locale-aware date formatting.
* **Authentication Cookies:** Use active browser sessions (`Chrome`, `Edge`, `Firefox`, `Brave`, `Opera`, `Vivaldi`) or a Netscape `cookies.txt` file for age-restricted or private content.
* **Dynamic JSON Localization & Config Backup:** Export/import custom UI language packs (`.json`) and full configuration backups in one click.
* **Built-in Tool Manager:** Check versions and update `yt-dlp`, `FFmpeg`, `aria2c`, and `Deno` directly from the settings panel.

---

## Tech Stack

* **Frontend:** SvelteKit, Svelte 5 (Runes), TypeScript, Lucide Icons
* **Backend:** Rust, Tauri v2, `tokio`, `reqwest`, `serde_json`
* **External Engines:** `yt-dlp`, `FFmpeg`, `aria2c`, `Deno`

---

## Build from Source

### Prerequisites
1. **Node.js** (v18+) & **pnpm** (`npm install -g pnpm`)
2. **Rust Toolchain** (`rustup` with MSVC build tools on Windows)
3. **WebView2 Runtime** (pre-installed on Windows 10/11)

### Steps
```bash
# 1. Install dependencies
pnpm install

# 2. Run in development mode
pnpm tauri dev

# 3. Build standalone portable executable
pnpm tauri build --no-bundle
```
The compiled binary will be generated at `src-tauri/target/release/dvm.exe`.

---

## Disclaimer

This software is intended for personal and educational use only. Users are responsible for complying with the terms of service of any platform and applicable copyright laws in their jurisdiction.

---
## 📄 License

Distributed under the MIT [LICENSE](https://github.com/leonia976/Download-Video-Manager/blob/main/LICENSE) for more information.



