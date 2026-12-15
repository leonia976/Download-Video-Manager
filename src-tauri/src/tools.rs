use futures_util::StreamExt;
use serde::Serialize;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter, Manager};
use zip::ZipArchive;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Serialize, Clone)]
pub struct ToolStatus {
    pub id: String,
    pub installed: bool,
    pub path: String,
    pub version: String,
}

#[derive(Serialize, Clone)]
pub struct ToolProgressPayload {
    pub id: String,
    pub status: String,
    pub progress: u8,
    pub message: String,
}

fn get_bin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let bin_dir = base.join("bin");
    if !bin_dir.exists() {
        fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    }
    Ok(bin_dir)
}

fn exe_name(id: &str) -> &'static str {
    match id {
        "yt-dlp" => "yt-dlp.exe",
        "ffmpeg" => "ffmpeg.exe",
        "ffprobe" => "ffprobe.exe",
        "aria2c" => "aria2c.exe",
        "deno" => "deno.exe",
        "atomicparsley" => "AtomicParsley.exe",
        _ => "",
    }
}
pub fn get_ytdlp_path(app: &AppHandle) -> Result<PathBuf, String> {
    let bin_dir = get_bin_dir(app)?;
    let path = bin_dir.join(exe_name("yt-dlp"));
    if path.exists() {
        Ok(path)
    } else {
        Ok(PathBuf::from("yt-dlp"))
    }
}
fn read_binary_version(id: &str, path: &Path) -> String {
    if !path.exists() {
        return "Mancante".into();
    }

    let arg = match id {
        "ffmpeg" | "ffprobe" => "-version",
        _ => "--version",
    };

    let mut cmd = Command::new(path);
    cmd.arg(arg);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);

    if let Ok(out) = cmd.output() {
        let text = String::from_utf8_lossy(&out.stdout);
        let first_line = text.lines().next().unwrap_or("").trim();

        let cleaned = match id {
            "ffmpeg" | "ffprobe" => first_line
                .split_whitespace()
                .nth(2)
                .unwrap_or(first_line)
                .to_string(),
            "aria2c" => first_line
                .split_whitespace()
                .last()
                .unwrap_or(first_line)
                .to_string(),
            "deno" => first_line
                .split_whitespace()
                .nth(1)
                .unwrap_or(first_line)
                .to_string(),
            "atomicparsley" => first_line
                .split(':')
                .last()
                .unwrap_or(first_line)
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string(),
            _ => first_line.to_string(),
        };

        if !cleaned.is_empty() {
            return cleaned;
        }
    }

    "Pronto".into()
}

#[tauri::command]
pub fn get_default_download_dir(app: AppHandle) -> Result<String, String> {
    let dir = app.path().download_dir().unwrap_or_else(|_| {
        app.path()
            .app_data_dir()
            .unwrap_or_default()
            .join("download")
    });
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn check_all_tools(app: AppHandle) -> Result<Vec<ToolStatus>, String> {
    let bin_dir = get_bin_dir(&app)?;
    let ids = [
        "yt-dlp",
        "ffmpeg",
        "ffprobe",
        "aria2c",
        "deno",
        "atomicparsley",
    ];
    let mut results = Vec::new();

    for id in ids {
        let path = bin_dir.join(exe_name(id));
        let installed = path.exists();
        let version = read_binary_version(id, &path);

        results.push(ToolStatus {
            id: id.to_string(),
            installed,
            path: path.to_string_lossy().to_string(),
            version,
        });
    }

    Ok(results)
}
#[tauri::command]
pub async fn install_all_tools(app: AppHandle, force: bool) -> Result<(), String> {
    let bin_dir = get_bin_dir(&app)?;
    if force && bin_dir.exists() {
        let _ = fs::remove_dir_all(&bin_dir);
        fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    }

    let client = reqwest::Client::builder()
        .user_agent("DVM-Downloader/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    // 1. yt-dlp
    if !bin_dir.join("yt-dlp.exe").exists() {
        let url = concat!("https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe");
        let bytes = download_with_progress(&app, &client, "yt-dlp", url).await?;
        fs::write(bin_dir.join("yt-dlp.exe"), bytes).map_err(|e| e.to_string())?;
        emit_state(
            &app,
            "yt-dlp",
            "ready",
            100,
            "[yt-dlp] Successfully installed.",
        );
    }

    // 2. FFmpeg + FFprobe
    if !bin_dir.join("ffmpeg.exe").exists() || !bin_dir.join("ffprobe.exe").exists() {
        let url = concat!(
            "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
        );
        let bytes = download_with_progress(&app, &client, "ffmpeg", url).await?;
        emit_state(
            &app,
            "ffmpeg",
            "extracting",
            92,
            "[FFmpeg] Extracting ffmpeg.exe and ffprobe.exe...",
        );
        extract_exe_from_zip(&bytes, "ffmpeg.exe", &bin_dir.join("ffmpeg.exe"))?;
        extract_exe_from_zip(&bytes, "ffprobe.exe", &bin_dir.join("ffprobe.exe"))?;
        emit_state(&app, "ffmpeg", "ready", 100, "[FFmpeg] Ready.");
        emit_state(&app, "ffprobe", "ready", 100, "[FFprobe] Ready.");
    }

    // 3. aria2c (64-bit)
    if !bin_dir.join("aria2c.exe").exists() {
        let url = concat!(
            "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-win-64bit-build1.zip"
        );
        let bytes = download_with_progress(&app, &client, "aria2c", url).await?;
        emit_state(
            &app,
            "aria2c",
            "extracting",
            92,
            "[aria2c] Archive extraction...",
        );
        extract_exe_from_zip(&bytes, "aria2c.exe", &bin_dir.join("aria2c.exe"))?;
        emit_state(&app, "aria2c", "ready", 100, "[aria2c] Ready.");
    }

    // 4. Deno
    if !bin_dir.join("deno.exe").exists() {
        let url = concat!(
            "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip"
        );
        let bytes = download_with_progress(&app, &client, "deno", url).await?;
        emit_state(
            &app,
            "deno",
            "extracting",
            92,
            "[Deno] Extraction deno.exe...",
        );
        extract_exe_from_zip(&bytes, "deno.exe", &bin_dir.join("deno.exe"))?;
        emit_state(&app, "deno", "ready", 100, "[Deno] Ready.");
    }

    // 5. AtomicParsley
    if !bin_dir.join("AtomicParsley.exe").exists() {
        let url = concat!(
            "https://github.com/wez/atomicparsley/releases/latest/download/AtomicParsleyWindows.zip"
        );
        let bytes = download_with_progress(&app, &client, "atomicparsley", url).await?;
        emit_state(
            &app,
            "atomicparsley",
            "extracting",
            92,
            "[AtomicParsley] Archive extraction...",
        );
        extract_exe_from_zip(
            &bytes,
            "AtomicParsley.exe",
            &bin_dir.join("AtomicParsley.exe"),
        )?;
        emit_state(
            &app,
            "atomicparsley",
            "ready",
            100,
            "[AtomicParsley] Ready.",
        );
    }

    Ok(())
}

async fn download_with_progress(
    app: &AppHandle,
    client: &reqwest::Client,
    id: &str,
    url: &str,
) -> Result<Vec<u8>, String> {
    emit_state(
        app,
        id,
        "downloading",
        1,
        &format!("[{}] Connection to GitHub...", id),
    );

    let res = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!(
            "HTTP Error {} while downloading {}",
            res.status(),
            id
        ));
    }

    let total = res.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut buffer = Vec::new();
    let mut stream = res.bytes_stream();
    let mut last_pct = 0;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        buffer.extend_from_slice(&chunk);

        if total > 0 {
            let pct = ((downloaded * 90) / total) as u8;
            if pct >= last_pct + 3 {
                last_pct = pct;
                let mb_done = downloaded as f64 / 1_048_576.0;
                let mb_tot = total as f64 / 1_048_576.0;
                emit_state(
                    app,
                    id,
                    "downloading",
                    pct,
                    &format!(
                        "[{}] Download {:.1} / {:.1} MB ({}%)",
                        id, mb_done, mb_tot, pct
                    ),
                );
            }
        }
    }

    Ok(buffer)
}

fn extract_exe_from_zip(
    zip_bytes: &[u8],
    target_filename: &str,
    dest_path: &Path,
) -> Result<(), String> {
    let reader = Cursor::new(zip_bytes);
    let mut archive = ZipArchive::new(reader).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if file.name().ends_with(target_filename) {
            let mut out = File::create(dest_path).map_err(|e| e.to_string())?;
            let mut content = Vec::new();
            file.read_to_end(&mut content).map_err(|e| e.to_string())?;
            out.write_all(&content).map_err(|e| e.to_string())?;
            return Ok(());
        }
    }

    Err(format!(
        "File {} not found in the downloaded archive",
        target_filename
    ))
}

fn emit_state(app: &AppHandle, id: &str, status: &str, progress: u8, message: &str) {
    let _ = app.emit(
        "tool-progress",
        ToolProgressPayload {
            id: id.to_string(),
            status: status.to_string(),
            progress,
            message: message.to_string(),
        },
    );
}
#[tauri::command]
pub async fn update_ytdlp(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::Manager;
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let bin_dir = base.join("bin");
    let ytdlp = bin_dir.join("yt-dlp.exe");
    let deno = bin_dir.join("deno.exe");

    if !ytdlp.exists() {
        return Err("yt-dlp.exe not found in bin folder.".into());
    }

    tauri::async_runtime::spawn_blocking(move || {
        let mut results = Vec::new();

        // 1. Aggiorna yt-dlp
        let mut cmd_yt = std::process::Command::new(&ytdlp);
        cmd_yt.arg("-U");
        #[cfg(windows)]
        cmd_yt.creation_flags(0x08000000);

        match cmd_yt.output() {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let msg = if !stdout.is_empty() { stdout } else { stderr };
                if out.status.success() {
                    results.push(format!("yt-dlp: {}", if msg.is_empty() { "already updated" } else { &msg }));
                } else {
                    return Err(format!("yt-dlp error: {}", msg));
                }
            }
            Err(e) => return Err(format!("yt-dlp startup error: {}", e)),
        }

        // 2. Aggiorna Deno (se installato)
        if deno.exists() {
            let mut cmd_deno = std::process::Command::new(&deno);
            cmd_deno.arg("upgrade");
            #[cfg(windows)]
            cmd_deno.creation_flags(0x08000000);

            if let Ok(out) = cmd_deno.output() {
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let msg = if !stderr.is_empty() { stderr } else { stdout };
                if out.status.success() {
                    results.push(format!("Deno: {}", if msg.is_empty() { "already updated" } else { &msg }));
                } else {
                    results.push(format!("Deno (I notify): {}", msg));
                }
            }
        }

        Ok(results.join("  •  "))
    })
    .await
    .map_err(|e| e.to_string())?
}


#[tauri::command]
pub fn open_folder_in_explorer(path: String) -> Result<(), String> {
    let dir = std::path::PathBuf::from(&path);
    if !dir.exists() {
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Unable to create the folder: {}", e))?;
    }

    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("File Explorer startup error: {}", e))?;
    }

    Ok(())
}
