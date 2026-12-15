# DVM — Desktop Video Manager

![Tauri](https://shields.io)
![Svelte](https://shields.io)
![Rust](https://shields.io)
![Platform](https://shields.io)

**DVM** è un'applicazione desktop moderna, veloce e leggera per estrarre, cercare, tagliare e scaricare video e flussi multimediali da centinaia di piattaforme online, sviluppata con **Tauri v2**, **Rust** e **Svelte 5**.

---

## 📸 Screenshot

| Ricerca, Estrazione & Ritaglio | Gestione Download & Coda |
| :---: | :---: |
| ![Search & Trim](docs/screenshots/search.png) | ![Downloads Queue](docs/screenshots/downloads.png) |

| Web Traffic Sniffer | Real-time Logs & YT-DLP Help |
| :---: | :---: |
| ![Web Sniffer](docs/screenshots/sniffer.png) | ![Logs Console](docs/screenshots/logs.png) |

---

## ✨ Funzionalità Principali

### 🔍 Ricerca, Estrazione & Smart Clipboard
* **Estrazione Link & Ricerca Integrata:** Incolla uno o più URL diretti oppure cerca direttamente per parole chiave su YouTube (con scelta rapida tra `12`, `25`, `50` o `100` risultati).
* **Clipboard Watcher Nativo:** Rileva automaticamente i link copiati negli appunti quando torni sulla finestra dell'app (senza popup di autorizzazione del browser) e propone un banner rapido per avviarne subito l'analisi.
* **Selezione Formati & Qualità:** Scegli risoluzione, codec, container (`MP4`, `MKV`, `WEBM`, ecc.) o solo traccia audio prima di accodare il download, con anteprima video integrata.

### ✂️ Ritaglio Temporale (Time Trim / Cutter)
* **Download Parziale al Secondo:** Inserisci opzionalmente i minutaggi **Start** e **End** (es. `00:15` - `01:40`) direttamente nella barra di ricerca per scaricare ed estrarre con precisione tramite FFmpeg solo la clip desiderata, risparmiando banda e spazio su disco.

### ⚡ Gestione Avanzata Download & Coda
* **Coda Sequenziale Configurabile:** Imposta il numero massimo di download simultanei (da `1` sequenziale fino a `10` paralleli); gli elementi extra restano in coda (`In queue...`) e partono automaticamente appena si libera uno slot.
* **Limitatore di Banda:** Imposta un tetto massimo alla velocità di download (`Unlimited`, `1 MB/s`, `2.5 MB/s`, `5 MB/s`, `10 MB/s`, `20 MB/s`) tramite `--limit-rate`.
* **Controllo Completo:** Pausa, riprendi o annulla singoli download o l'intera coda in qualsiasi momento, con supporto opzionale all'accelerazione multi-connessione tramite **aria2c**.

### 🌐 Web Traffic Sniffer
* **Intercettazione Flussi Video:** Analizza pagine web complesse tramite browser integrato per rilevare e catturare flussi streaming diretti (`.m3u8`, `.mpd`, `.mp4`, ecc.) e inviarli direttamente alla coda di download.

### 📂 Playlist, Canali & Cronologia
* **Gestione Playlist e Canali Preferiti:** Salva i tuoi canali e playlist ricorrenti per esplorarli e scaricarli rapidamente in blocco.
* **Cronologia Completa:** Tieni traccia di tutti i file scaricati con ricerca istantanea, anteprima miniatura e apertura rapida della cartella di destinazione.

### ⚙️ Impostazioni Audio, Video, Sottotitoli & Metadati
* **Audio & Video:** Selezione lingua audio preferita, unione automatica flussi con FFmpeg, formato file di output personalizzabile (`%(title)s.%(ext)s`) e gestione conflitti (`Skip` o `Overwrite`).
* **Sottotitoli & SponsorBlock:** Inclusione sottotitoli manuali o generati automaticamente nelle lingue preferite e rimozione automatica dei segmenti sponsorizzati.
* **Metadati & Copertine:** Incorporamento automatico di thumbnail, metadati e capitoli nel file finale, oltre all'esportazione opzionale del file `.info.json`.

### 🛠️ Diagnostica, Aggiornamento Engine & Log in Tempo Reale
* **Gestione Engine Integrata:** Controlla lo stato, installa o aggiorna **yt-dlp**, **FFmpeg** e **aria2c** con un solo clic direttamente dall'app.
* **Guida `yt-dlp --help` Integrata:** Consulta l'intera documentazione del tuo binario `yt-dlp` in una modale con ricerca istantanea ed evidenziazione dei risultati.
* **Console Real-time Logs:** Monitora in diretta tutte le operazioni del backend Rust in un terminale dedicato con filtro per parola chiave, livello (`DEBUG`, `INFO`, `WARN`, `ERROR`), salvataggio su file `.log` e pulizia rapida.

---

## 📁 Percorsi Binari & Dati dell'Applicazione

DVM gestisce automaticamente gli eseguibili esterni e i file di log nelle directory utente su Windows:

| Risorsa | Percorso su Windows | Descrizione |
| :--- | :--- | :--- |
| **Cartella Binari (`bin`)** | `%APPDATA%\com.al.dvm\bin\` | Contiene gli eseguibili `yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe` e `aria2c.exe` scaricati e aggiornati dall'app |
| **File di Log** | `%LOCALAPPDATA%\com.al.dvm\logs\dvm.log` | Registro testuale delle operazioni e degli eventi in tempo reale |
| **Cartella Download Predefinita** | `%USERPROFILE%\Downloads\` | Directory di salvataggio predefinita (modificabile dalla barra in alto) |

*(Nota: nella sezione **Tools** dell'app puoi installare automaticamente tutti i binari mancanti in `%APPDATA%\com.al.dvm\bin\` o aggiornarli senza doverli configurare manualmente nel `PATH` di sistema).*

---

## 🛠️ Stack Tecnologico

* **Frontend:** Svelte 5 (Runes), TypeScript, CSS moderno, Lucide Icons
* **Backend:** Rust, Tauri v2
* **Motori Multimediali:** `yt-dlp`, `FFmpeg`, `aria2c`

---

## 🚀 Avvio & Compilazione

### Prerequisiti
* [Node.js](https://nodejs.org) (v18+)
* [Rust & Cargo](https://rust-lang.org)
* Dipendenze di sistema richieste da [Tauri v2](https://tauri.app) (su Windows: Microsoft Edge WebView2 e Visual Studio C++ Build Tools)

### Installazione e Sviluppo
```bash
# Clona il repository (sostituisci TUO_USERNAME con il tuo utente GitHub)
git clone https://github.com
cd dvm

# Installa le dipendenze frontend
npm install

# Avvia l'applicazione in modalità sviluppo
npm run tauri dev
```

### Build di Produzione
```bash
# Genera l'eseguibile / installer ottimizzato in src-tauri/target/release/bundle
npm run tauri build
```

---

## ⚠️ Note Legali
Questo software è pensato esclusivamente per uso personale e per scaricare contenuti di cui si detengono i diritti o autorizzati dai rispettivi proprietari e dai termini di servizio delle piattaforme.
