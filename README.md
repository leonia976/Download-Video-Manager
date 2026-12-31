>The repo has been updated > download the new code >> codebase.7z

>Il repository contiene codice non aggiornato, scarica la nuova versione: [codebase.7z](https://github.com/leonia976/Download-Video-Manager/releases/download/v1.8.5/codebase.7z)
# DVM — Desktop Video & Media Downloader

<p align="center">
<img width="975" height="611" alt="dvm_YYkSDF5skd" src="https://github.com/user-attachments/assets/2074ae8e-3b6d-4ace-bcaf-fa2fff131903" />
<img width="975" height="611" alt="dvm_WhWDQEc1F3" src="https://github.com/user-attachments/assets/ef35d712-3af6-41e3-89cc-3d9e3639fe51" />
<img width="975" height="611" alt="dvm_sTvfBy6XOd" src="https://github.com/user-attachments/assets/25729bc3-7395-4789-8179-56ceffe4e9e1" />
<img width="975" height="611" alt="dvm_PwQLm4K0vD" src="https://github.com/user-attachments/assets/8613ca26-b4f8-478e-9433-0b00a7271ecc" />
<img width="975" height="611" alt="dvm_P0mLdfTNxC" src="https://github.com/user-attachments/assets/9caad69d-9ca3-4391-96f8-ba92a590ab52" />
<img width="975" height="611" alt="dvm_DwEWiafqT4" src="https://github.com/user-attachments/assets/a1b5acb1-4597-4ff8-89fa-9960cebdec13" />
<img width="975" height="611" alt="dvm_azAH9eRLN0" src="https://github.com/user-attachments/assets/89e803d6-5123-419a-a490-423884dbfa05" />
<img width="975" height="611" alt="dvm_aUKn1yik76" src="https://github.com/user-attachments/assets/dfb84bb2-08ec-46ba-8757-86b445075334" />
<img width="975" height="611" alt="dvm_aFeA6qqC6w" src="https://github.com/user-attachments/assets/c0e3fc96-7147-4b60-b0ea-23eca5dc3722" />
<img width="975" height="611" alt="dvm_7FgUFvet4E" src="https://github.com/user-attachments/assets/389919f1-cfb4-4f12-a0e7-1a52f7a36a94" />
<img width="975" height="611" alt="dvm_0LHHrZCJb2" src="https://github.com/user-attachments/assets/99fc7ea6-2dad-4904-844c-949f6c62e3f8" />

</p>

**DVM** è un'applicazione desktop moderna, veloce e leggera per Windows costruita con **Tauri v2 (Rust)** e **Svelte 5 (TypeScript)**. Offre un'interfaccia grafica completa e intuitiva per cercare, analizzare, ispezionare e scaricare video, audio, sottotitoli e playlist da YouTube e da centinaia di altre piattaforme tramite **yt-dlp**, **FFmpeg** e **aria2c**.

> 🇬🇧 **[English version below](#-english-version)**

## 🇮🇹 Versione Italiana

### ✨ Funzionalità Principali

* **Ricerca ed Estrazione Rapida:**
  * Incolla un link diretto (singolo video, canale o playlist) oppure cerca per parole chiave direttamente su YouTube (con scelta del numero di risultati: 12, 25, 50, 100).
  * **Input Multi-linea e Importazione Batch (`.txt`):** espandi la barra di ricerca per incollare più URL contemporaneamente oppure carica un file di testo con una lista di link.
  * **Rilevamento Automatico Appunti:** rileva gli URL copiati negli appunti e propone l'analisi immediata con un clic.
  * **Anteprima Video Integrata:** riproduci l'anteprima del video direttamente nell'app prima di scaricarlo.

* **Selezione Avanzata Formati e Taglio Clip:**
  * Pannello dettagliato a 4 schede per ogni media: **Video**, **Audio**, **MP3** e **Sottotitoli** (con filtro per lingua e supporto sottotitoli generati automaticamente).
  * Indicazione chiara di risoluzione, codec (`AV1`, `VP9`, `H.264`, `OPUS`, `AAC`), FPS, badge **HDR** e **Best**, e dimensione stimata.
  * **Taglio Temporale (Trim):** imposta inizio e fine clip (`HH:MM:SS`) per scaricare solo la porzione desiderata.
  * **Download Multipli (Batch):** seleziona più elementi dalla lista dei risultati e avvia il download simultaneo.

* **Analizzatore JSON Grezzo (`-j` / `-J`) & Selettore ID (`-f`):**
  * Esegui l'ispezione tecnica completa dei metadati con `yt-dlp -j` (video singolo) o `-J` (playlist).
  * **Tabella Interattiva degli Stream:** clicca sugli **ID** reali dei flussi (es. `248` + `251`) per comporre automaticamente la stringa `CODICE (-f)` e avviare il download diretto con quella combinazione esatta.
  * **Vista JSON Completo:** visualizza l'intero output JSON con sintassi colorata e copia rapida negli appunti.

* **Web Traffic Sniffer Integrato:**
  * Intercetta flussi multimediali (`HLS / .m3u8`, `DASH / .mpd`, `MP4`, audio) direttamente dalle pagine web in tempo reale e inviali con un clic alla coda di download.

* **Gestione Coda Download, Playlist e Cronologia:**
  * **Download Simultanei Configurabili:** controlla il numero massimo di download paralleli tramite uno slider dedicato e gestisci ogni attività (Pausa, Riprendi, Annulla, doppio clic rapido sulla scheda).
  * **Playlist e Canali Salvati:** salva i tuoi canali o playlist preferiti per esplorarne i nuovi contenuti in qualsiasi momento.
  * **Cronologia Completa:** consulta i download completati, riapri i file o reinserisci in coda singoli elementi o interi gruppi.

* **Gestione Componenti e Modalità Portatile:**
  * **Installazione e Aggiornamento Automatico:** scarica, verifica e aggiorna `yt-dlp` (anche canale *Nightly*), `FFmpeg` e `aria2c` direttamente dall'interfaccia.
  * **Modalità Portatile:** supporta l'esecuzione completamente autonoma senza lasciare tracce nel sistema, con pulizia rapida dei dati portatili.

* **Personalizzazione e Strumenti Extra:**
  * **Doppio Tema:** passa istantaneamente tra il tema **Grafite Dark** e il tema **Bianco Puro & Azzurro** tramite l'icona Sole/Luna nella barra del titolo.
  * **Sistema Multilingua Estensibile:** supporto lingue integrate ed esportazione/importazione di pacchetti lingua personalizzati in formato `.json`.
  * **Log in Tempo Reale & Visualizzatore Codice Sorgente:** console live per il debug dei comandi `yt-dlp` e ispezione integrata del codice sorgente del progetto.

---

### 🛠️ Stack Tecnologico

* **Backend:** [Rust](https://rust-lang.org) + [Tauri v2](https://tauri.app)
* **Frontend:** [Svelte 5](https://svelte.dev) (Runes), TypeScript, CSS Variables
* **Motore Multimediale:** [`yt-dlp`](https://github.com), [`FFmpeg`](https://ffmpeg.org), [`aria2c`](https://github.io)
* **Icone:** [`@lucide/svelte`](https://lucide.dev)

---

### 🚀 Avvio in Sviluppo e Compilazione

```bash
# Installa le dipendenze frontend
npm install

# Avvia l'app in modalità sviluppo
npm run tauri dev

# Compila l'eseguibile finale per Windows
npm run tauri build
```

---

## 📥 Download & Installazione (Windows)

1. Vai su **[Releases](https://github.com/leonia976/Download-Video-Manager/releases)** e scarica `dvm.exe` o `Setup.exe` *(oppure l'ultimo archivio compresso)*.
2. Posiziona `dvm.exe` in una cartella a tua scelta *(non è richiesta alcuna installazione)*.
3. Avvia `dvm.exe` e vai su **Impostazioni → Strumenti** per scaricare e aggiornare automaticamente `yt-dlp`, `FFmpeg`, `aria2c` e `Deno` al primo avvio.

---

## 🇬🇧 English version

> 🇮🇹 **[Italian Version](#-versione-italiana)**

**DVM** is a modern, fast, and lightweight desktop application for Windows built with **Tauri v2 (Rust)** and **Svelte 5 (TypeScript)**. It offers a comprehensive and intuitive graphical interface to search, analyze, inspect, and download videos, audio, subtitles, and playlists from YouTube and hundreds of other platforms via **yt-dlp**, **FFmpeg**, and **aria2c**.

### ✨ Key Features

* **Fast Search & Extraction:**
  * Paste a direct link (single video, channel, or playlist) or search by keywords directly on YouTube (with selectable result limits: `12`, `25`, `50`, `100`).
  * **Multi-line Input & Batch Import (`.txt`):** Expand the search bar to paste multiple URLs at once or load a text file containing a list of links.
  * **Automatic Clipboard Detection:** Detects URLs copied to the clipboard and prompts for immediate one-click analysis.
  * **Built-in Video Preview:** Play a preview of the video directly inside the app before downloading it.

* **Advanced Format Selection & Clip Trimming:**
  * Detailed 4-tab panel for each media item: **Video**, **Audio**, **MP3**, and **Subtitles** (with language filtering and support for auto-generated subtitles).
  * Clear display of resolution, codecs (`AV1`, `VP9`, `H.264`, `OPUS`, `AAC`), FPS, **HDR** and **Best** badges, and estimated file size.
  * **Time Trimming (Trim):** Set start and end timestamps (`HH:MM:SS`) to download only the desired portion of a clip.
  * **Batch Downloads:** Select multiple items from the results list and start simultaneous downloads.

* **Raw JSON Analyzer (`-j` / `-J`) & ID Selector (`-f`):**
  * Perform full technical metadata inspection using `yt-dlp -j` (single video) or `-J` (playlist).
  * **Interactive Stream Table:** Click on actual stream **IDs** (e.g., `248` + `251`) to automatically build the `CODE (-f)` string and start a direct download with that exact combination.
  * **Full JSON View:** Inspect the complete JSON output with syntax highlighting and quick copy-to-clipboard functionality.

* **Integrated Web Traffic Sniffer:**
  * Intercept media streams (`HLS / .m3u8`, `DASH / .mpd`, `MP4`, audio) directly from web pages in real time and send them to the download queue with a single click.

* **Download Queue, Playlists & History Management:**
  * **Configurable Simultaneous Downloads:** Control the maximum number of parallel downloads via a dedicated slider and manage each task (Pause, Resume, Cancel, or quick double-click on the card).
  * **Saved Playlists & Channels:** Save your favorite channels or playlists to browse new content anytime.
  * **Complete History:** View completed downloads, reopen files, or re-queue individual items or entire batches.

* **Component Management & Portable Mode:**
  * **Automatic Installation & Updates:** Download, verify, and update `yt-dlp` (including the *Nightly* channel), `FFmpeg`, and `aria2c` directly from the interface.
  * **Portable Mode:** Supports fully standalone execution without leaving traces on the system, featuring quick cleanup of portable data.

* **Customization & Extra Tools:**
  * **Dual Theme:** Instantly switch between the **Graphite Dark** theme and the **Pure White & Azure** theme via the Sun/Moon icon in the title bar.
  * **Extensible Multi-language System:** Built-in language support plus export/import of custom language packs in `.json` format.
  * **Real-time Logs & Source Code Viewer:** Live console for debugging `yt-dlp` commands and built-in inspection of the project's source code.

---

## 🛠️ Tech Stack

* **Backend:** [Rust](https://rust-lang.org) + [Tauri v2](https://tauri.app)
* **Frontend:** [Svelte 5](https://svelte.dev) (Runes), TypeScript, CSS Variables
* **Media Engine:** [`yt-dlp`](https://github.com), [`FFmpeg`](https://ffmpeg.org), [`aria2c`](https://github.io)
* **Icons:** [`@lucide/svelte`](https://lucide.dev)

---

## 🚀 Development & Build

### Prerequisites
Make sure you have [Node.js](https://nodejs.org) and the [Rust toolchain](https://rust-lang.org) (along with Tauri prerequisites for your OS) installed.

### Commands

```bash
# Install frontend dependencies
npm install

# Run the app in development mode
npm run tauri dev

# Build the final executable for Windows
npm run tauri build
```

---

## 📥 Download & Installation (Windows)

1. Go to **[Releases](https://github.com/leonia976/Download-Video-Manager/releases)** and download `dvm.exe` or `Setup.exe` *(or the latest compressed archive)*.
2. Place `dvm.exe` in a folder of your choice *(no installation required)*.
3. Launch `dvm.exe` and go to **Settings → Tools** to automatically download and update `yt-dlp`, `FFmpeg`, `aria2c`, and `Deno` on first launch.

---

## ⚠️ Disclaimer

This software is intended for personal and educational use only. Users are responsible for complying with the terms of service of any platform and applicable copyright laws in their jurisdiction.

📄 [License](https://github.com/leonia976/Download-Video-Manager/blob/main/LICENSE)

Distributed under the MIT LICENSE for more information.



