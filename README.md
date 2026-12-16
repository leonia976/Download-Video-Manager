# DVM — Download Video Manager

**DVM** is a modern, fast, and lightweight desktop application for extracting, searching, trimming, and downloading videos and media streams from hundreds of online platforms, built with **Tauri v2**, **Rust**, and **Svelte 5**.

---

## 📸 Screenshots
<img width="1188" height="850" alt="dvm_X6dKHc6RqG" src="https://github.com/user-attachments/assets/939d871d-8ff0-47bf-bc7c-a339283727c7" />

---

## ✨ Key Features

### 🔍 Search, Extraction & Smart Clipboard
* **URL Extraction & Built-in Search:** Paste one or multiple direct URLs, or search directly by keywords on YouTube (with quick selection for `12`, `25`, `50`, or `100` results).
* **Native Clipboard Watcher:** Automatically detects URLs copied to your clipboard when returning to the app window (without intrusive browser permission popups) and displays a quick action banner to analyze them immediately.
* **Format & Quality Selection:** Choose resolution, codec, container (`MP4`, `MKV`, `WEBM`, etc.), or audio-only tracks before queuing a download, complete with built-in video preview.

### ✂️ Time Trimming (Partial Download / Cutter)
* **Frame-Accurate Section Downloads:** Optionally enter **Start** and **End** timestamps (e.g., `00:15` - `01:40`) directly in the search bar to download and extract only the desired clip via FFmpeg, saving both bandwidth and disk space.

### ⚡ Advanced Download & Queue Management
* **Configurable Sequential Queue:** Set the maximum number of simultaneous downloads (from `1` sequential up to `10` parallel tasks); extra items stay in queue (`In queue...`) and start automatically as soon as a slot frees up.
* **Bandwidth Limiter:** Cap download speed per task (`Unlimited`, `1 MB/s`, `2.5 MB/s`, `5 MB/s`, `10 MB/s`, `20 MB/s`) via `--limit-rate`.
* **Full Playback & Task Control:** Pause, resume, or cancel individual downloads or the entire queue at any time, with optional multi-connection acceleration via **aria2c**.

### 🌐 Web Traffic Sniffer
* **Media Stream Interception:** Inspect complex web pages through an integrated browser window to detect and capture direct streaming URLs (`.m3u8`, `.mpd`, `.mp4`, etc.) and send them straight to the download queue.

### 📂 Playlists, Channels & History
* **Favorite Playlists & Channels:** Save recurring channels and playlists to browse and batch-download items effortlessly.
* **Complete Download History:** Keep track of all downloaded files with instant search, thumbnail previews, and one-click folder access.

### ⚙️ Audio, Video, Subtitles & Metadata Settings
* **Audio & Video:** Preferred audio language selection, automatic stream merging via FFmpeg, customizable output filename templates (`%(title)s.%(ext)s`), and file conflict handling (`Skip` or `Overwrite`).
* **Subtitles & SponsorBlock:** Embed manual or auto-generated subtitles in preferred languages and automatically remove sponsored segments.
* **Metadata & Thumbnails:** Automatically embed cover thumbnails, metadata tags, and chapters into final files, plus optional `.info.json` export.

### 🛠️ Diagnostics, Engine Updater & Real-time Logs
* **Built-in Engine Manager:** Check status, install, or update **yt-dlp**, **FFmpeg**, and **aria2c** with a single click directly inside the app.
* **Integrated `yt-dlp --help` Reference:** Browse your local `yt-dlp` binary documentation in a dedicated modal with instant keyword filtering and match highlighting.
* **Real-time Logs Console:** Monitor live Rust backend operations in a terminal-style console featuring keyword filtering, log level selection (`DEBUG`, `INFO`, `WARN`, `ERROR`), `.log` file persistence, and one-click log clearing.

---

## 📁 Binary & Application Data Paths

DVM automatically manages external binaries and log files inside standard Windows user directories:

| Resource | Windows Path | Description |
| :--- | :--- | :--- |
| **Binaries Folder (`bin`)** | `%APPDATA%\com.al.dvm\bin\` | Stores `yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe`, and `aria2c.exe` downloaded and updated by the app |
| **Log File** | `%LOCALAPPDATA%\com.al.dvm\logs\dvm.log` | Persistent text log of real-time backend operations and events |
| **Default Downloads Folder** | `%USERPROFILE%\Downloads\` | Default output directory (customizable from the top bar) |

*(Note: In the **Tools** section of the app, you can automatically install all missing binaries into `%APPDATA%\com.al.dvm\bin\` or update them without manually editing your system `PATH`).*

---

## 🛠️ Tech Stack

* **Frontend:** Svelte 5 (Runes), TypeScript, Modern CSS, Lucide Icons
* **Backend:** Rust, Tauri v2
* **Media Engines:** `yt-dlp`, `FFmpeg`, `aria2c`

---

## 🚀 Getting Started & Building

### Prerequisites
* [Node.js](https://nodejs.org) (v18+)
* [Rust & Cargo](https://rust-lang.org)
* System dependencies required by [Tauri v2](https://tauri.app) (on Windows: Microsoft Edge WebView2 and Visual Studio C++ Build Tools)

### Installation & Development
```bash
# Clone the repository
git clone https://github.com/leonia976/Download-Video-Manager.git
cd Download-Video-Manager

# Install frontend dependencies
pnpm install

# Run the application in development mode
pnpm tauri dev
```


# Install frontend dependencies
npm install

# Run the application in development mode
npm run tauri dev
```

### Production Build
```bash
# Generate the optimized executable / installer in src-tauri/target/release/bundle
npm run tauri build
```

---
## 📄 License

Distributed under the MIT [LICENSE](https://opensource.org/license/mit) for more information.

## ⚠️ Disclaimer / Educational Purpose Only

This project has been developed **strictly for educational, learning, and research purposes**.

* **No Warranty:** The code is provided *"as-is"*, without any express or implied warranties of functionality, security, or fitness for production environments.
* **Liability:** The author assumes no responsibility or liability for any damages, data loss, or misuse resulting from the execution or modification of this software.
* **Ethical & Legal Use:** Users are solely responsible for complying with all applicable local and international laws. Using this software for unauthorized or malicious activities is strictly prohibited.
