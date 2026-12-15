mod downloader;
mod extractor;
mod tools;
mod sniffer;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

pub fn push_log(app: &AppHandle, level: &str, source: &str, message: &str, write_to_file: bool) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    let ts = format!("{:02}:{:02}:{:02}", h, m, s);

    let payload = serde_json::json!({
        "ts": ts,
        "level": level,
        "source": source,
        "message": message
    });
    let _ = app.emit("app-log", &payload);

    if write_to_file {
        if let Ok(dir) = app.path().app_log_dir() {
            let _ = fs::create_dir_all(&dir);
            let file_path = dir.join("dvm.log");
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&file_path) {
                let _ = writeln!(f, "{} [{}] {}: {}", ts, level, source, message);
            }
        }
    }
}

#[tauri::command]
fn get_logs_info(app: AppHandle) -> Result<(String, u64), String> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    let _ = fs::create_dir_all(&dir);
    let file_path = dir.join("dvm.log");
    let size = fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
    Ok((dir.to_string_lossy().to_string(), size))
}

#[tauri::command]
fn clear_log_file(app: AppHandle) -> Result<(), String> {
    if let Ok(dir) = app.path().app_log_dir() {
        let file_path = dir.join("dvm.log");
        if file_path.exists() {
            fs::write(&file_path, "").map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
fn read_log_file(app: AppHandle) -> Result<String, String> {
    if let Ok(dir) = app.path().app_log_dir() {
        let file_path = dir.join("dvm.log");
        if file_path.exists() {
            return fs::read_to_string(&file_path).map_err(|e| e.to_string());
        }
    }
    Ok(String::new())
}

#[tauri::command]
async fn read_clipboard_text() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let output = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", "Get-Clipboard"])
                .creation_flags(0x08000000)
                .output()
                .map_err(|e| e.to_string())?;
            return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
        }
        #[cfg(not(windows))]
        Ok(String::new())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed = event {
                downloader::kill_all_active_downloads();
            }
        })
        .invoke_handler(tauri::generate_handler![
            tools::check_all_tools,
            tools::install_all_tools,
            tools::get_default_download_dir,
            tools::open_folder_in_explorer,
            extractor::extract_media_info,
            extractor::fetch_video_formats,
            extractor::fetch_video_description,
            extractor::get_ytdlp_help,
            downloader::start_media_download,
            downloader::pause_or_cancel_download,
            downloader::load_download_history,
            downloader::save_download_history,
            sniffer::start_web_sniffer,
            sniffer::stop_web_sniffer,
            sniffer::report_sniffed_stream,
            tools::update_ytdlp,
            get_logs_info,
            clear_log_file,
            read_log_file,
            read_clipboard_text
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
