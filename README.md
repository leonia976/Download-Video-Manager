# DVM — Desktop Video & Media Downloader

<p align="center">
  <img width="1188" height="850" alt="dvm_Gljv4ZeDO8" src="https://github.com/user-attachments/assets/4c5ced42-c4a5-404c-964b-3aa88676a10c" />

</p>

**DVM** è un'applicazione desktop moderna, veloce e leggera per Windows costruita con **Tauri v2 (Rust)** e **Svelte 5 (TypeScript)**. Offre un'interfaccia grafica completa e intuitiva per cercare, analizzare, ispezionare e scaricare video, audio, sottotitoli e playlist da YouTube e da centinaia di altre piattaforme tramite **yt-dlp**, **FFmpeg** e **aria2c**.

> 🇬🇧 **[English version below](#-english-version)**

---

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

* **Backend:** Rust + Tauri v2
* **Frontend:** Svelte 5 (Runes), TypeScript, CSS Variables
* **Motore Multimediale:** `yt-dlp`, `FFmpeg`, `aria2c`
* **Icone:** `@lucide/svelte`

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

1. Vai su **[Releases](https://github.com/leonia976/Download-Video-Manager/releases)** e scarica `dvm.exe` o `Setup.exe *(oppure l'ultimo archivio compresso)*.
2. Posiziona `dvm.exe` in una cartella a tua scelta *(non è richiesta alcuna installazione)*.
3. Avvia `dvm.exe` e vai su **Impostazioni → Strumenti** per scaricare e aggiornare automaticamente `yt-dlp`, `FFmpeg`, `aria2c` e `Deno` al primo avvio.
---

## 🇬🇧 English Version

### ✨ Key Features

* **Fast Search & Metadata Extraction:**
  * Paste a direct link (single video, channel, or playlist) or search by keywords directly on YouTube (configurable result count: 12, 25, 50, 100).
  * **Multi-line Input & Batch Import (`.txt`):** expand the search bar to paste multiple URLs at once or load a text file containing a list of links.
  * **Smart Clipboard Detection:** automatically detects copied URLs and offers one-click extraction.
  * **Built-in Video Preview:** preview videos directly inside the app before downloading.

* **Advanced Format Selection & Clip Trimming:**
  * Detailed 4-tab drawer for every media card: **Video**, **Audio**, **MP3**, and **Subtitles** (with language filtering and auto-generated subtitle support).
  * Clear badges for resolution, codecs (`AV1`, `VP9`, `H.264`, `OPUS`, `AAC`), FPS, **HDR**, **Best**, and estimated file size.
  * **Time Range Trimming:** specify start and end timestamps (`HH:MM:SS`) to download only the exact segment you need.
  * **Batch Downloads:** select multiple items from search results and queue them all at once.

* **Raw JSON Inspector (`-j` / `-J`) & Custom Format ID (`-f`) Builder:**
  * Run raw `yt-dlp -j` (single video) or `-J` (full playlist) inspections directly from the sidebar.
  * **Interactive Stream Table:** click on raw stream **IDs** (e.g., `248` + `251`) to automatically build the `CODE (-f)` string and trigger a direct download with that exact combination.
  * **Syntax-Highlighted Full JSON View:** inspect the complete formatted JSON payload with one-click copy.

* **Built-in Web Traffic Sniffer:**
  * Capture streaming media (`HLS / .m3u8`, `DASH / .mpd`, `MP4`, audio streams) from web pages in real time and send them straight to the download queue.

* **Download Queue, Saved Playlists & History:**
  * **Configurable Concurrency:** adjust the maximum number of simultaneous downloads and control every task (Pause, Resume, Cancel, or double-click any card to toggle pause).
  * **Saved Playlists & Channels:** bookmark favorite channels or playlists to browse new uploads anytime.
  * **Full Chronology:** view completed downloads, open output folders, or re-queue single or batch items.

* **Dependency Manager & Portable Mode:**
  * **One-Click Setup & Updates:** automatically download, verify, and update `yt-dlp` (including *Nightly* builds), `FFmpeg`, and `aria2c` inside the app.
  * **Portable Mode Support:** run cleanly as a portable app with built-in portable data cleanup.

* **Customization & Built-in Developer Tools:**
  * **Dual Theme System:** switch seamlessly between **Graphite Dark** and **Pure White & Blue** themes via the Sun/Moon toggle in the custom title bar.
  * **Extensible Localization (i18n):** built-in multi-language support with `.json` language pack import/export.
  * **Real-Time Logs & Source Code Viewer:** live console output for troubleshooting and an integrated project source code browser.
---
## 🇬🇧 English Version
> 🇮🇹 **[Versione italiana](#-versione-italiana)**
> 
### ✨ Key Features

* **Fast Search & Metadata Extraction:**
  * Paste a direct link (single video, channel, or playlist) or search by keywords directly on YouTube (configurable result count: 12, 25, 50, 100).
  * **Multi-line Input & Batch Import (`.txt`):** expand the search bar to paste multiple URLs at once or load a text file containing a list of links.
  * **Smart Clipboard Detection:** automatically detects copied URLs and offers one-click extraction.
  * **Built-in Video Preview:** preview videos directly inside the app before downloading.

* **Advanced Format Selection & Clip Trimming:**
  * Detailed 4-tab drawer for every media card: **Video**, **Audio**, **MP3**, and **Subtitles** (with language filtering and auto-generated subtitle support).
  * Clear badges for resolution, codecs (`AV1`, `VP9`, `H.264`, `OPUS`, `AAC`), FPS, **HDR**, **Best**, and estimated file size.
  * **Time Range Trimming:** specify start and end timestamps (`HH:MM:SS`) to download only the exact segment you need.
  * **Batch Downloads:** select multiple items from search results and queue them all at once.

* **Raw JSON Inspector (`-j` / `-J`) & Custom Format ID (`-f`) Builder:**
  * Run raw `yt-dlp -j` (single video) or `-J` (full playlist) inspections directly from the sidebar.
  * **Interactive Stream Table:** click on raw stream **IDs** (e.g., `248` + `251`) to automatically build the `CODE (-f)` string and trigger a direct download with that exact combination.
  * **Syntax-Highlighted Full JSON View:** inspect the complete formatted JSON payload with one-click copy.

* **Built-in Web Traffic Sniffer:**
  * Capture streaming media (`HLS / .m3u8`, `DASH / .mpd`, `MP4`, audio streams) from web pages in real time and send them straight to the download queue.

* **Download Queue, Saved Playlists & History:**
  * **Configurable Concurrency:** adjust the maximum number of simultaneous downloads and control every task (Pause, Resume, Cancel, or double-click any card to toggle pause).
  * **Saved Playlists & Channels:** bookmark favorite channels or playlists to browse new uploads anytime.
  * **Full Chronology:** view completed downloads, open output folders, or re-queue single or batch items.

* **Dependency Manager & Portable Mode:**
  * **One-Click Setup & Updates:** automatically download, verify, and update `yt-dlp` (including *Nightly* builds), `FFmpeg`, and `aria2c` inside the app.
  * **Portable Mode Support:** run cleanly as a portable app with built-in portable data cleanup.

* **Customization & Built-in Developer Tools:**
  * **Dual Theme System:** switch seamlessly between **Graphite Dark** and **Pure White & Blue** themes via the Sun/Moon toggle in the custom title bar.
  * **Extensible Localization (i18n):** built-in multi-language support with `.json` language pack import/export.
  * **Real-Time Logs & Source Code Viewer:** live console output for troubleshooting and an integrated project source code browser.

---

---

## Tech Stack

* **Frontend:** SvelteKit, Svelte 5 (Runes), TypeScript, Lucide Icons
* **Backend:** Rust, Tauri v2, `tokio`, `reqwest`, `serde_json`
* **External Engines:** `yt-dlp`, `FFmpeg`, `aria2c`, `Deno`

---

### 🛠️ Tech Stack

* **Backend:** Rust + Tauri v2
* **Frontend:** Svelte 5 (Runes), TypeScript, CSS Custom Properties
* **Media Engines:** `yt-dlp`, `FFmpeg`, `aria2c`
* **Icons:** `@lucide/svelte`

---

### 🚀 Development & Build

```bash
# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Build production Windows executable
npm run tauri build
```
---

## Download & Releases

Download the latest portable Windows executable (`dvm.exe`) directly from the **Releases** page:

1. Go to **[Releases](https://github.com/leonia976/Download-Video-Manager/releases)** and download `dvm.exe` `Setup.exe` (or the latest archive).
2. Place `dvm.exe` in any folder of your choice (no installation required).
3. Launch `dvm.exe` and open **Settings → Tools** to automatically download/update `yt-dlp`, `FFmpeg`, `aria2c`, and `Deno` on first run.

---
## Disclaimer

This software is intended for personal and educational use only. Users are responsible for complying with the terms of service of any platform and applicable copyright laws in their jurisdiction.

---
## 📄 License

Distributed under the MIT [LICENSE](https://github.com/leonia976/Download-Video-Manager/blob/main/LICENSE) for more information.



