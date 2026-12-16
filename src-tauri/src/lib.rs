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

#[tauri::command]
fn is_portable_mode() -> bool {
    std::env::current_exe()
        .ok()
        .map(|p| {
            let path_str = p.to_string_lossy().to_lowercase();
            !path_str.contains("program files")
                && !path_str.contains("appdata\\local\\programs")
                && !path_str.contains("appdata\\local\\dvm")
        })
        .unwrap_or(true)
}


#[tauri::command]
fn cleanup_portable_data(app: AppHandle) -> Result<(), String> {
    downloader::kill_all_active_downloads();

    let clean_path = |p: std::path::PathBuf| -> String {
        p.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_string()
    };

    let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let local_data = app.path().app_local_data_dir().map_err(|e| e.to_string())?;

    let roaming_dvm = app_data
        .parent()
        .map(|p| p.join("dvm"))
        .unwrap_or_else(|| app_data.clone());
    let local_dvm = local_data
        .parent()
        .map(|p| p.join("dvm"))
        .unwrap_or_else(|| local_data.clone());

    let targets = vec![
        clean_path(app_data),
        clean_path(local_data),
        clean_path(roaming_dvm),
        clean_path(local_dvm),
    ];

    for dir in &targets {
        let _ = std::fs::remove_dir_all(dir);
    }

    let cmd_line = format!(
        "ping 127.0.0.1 -n 3 > nul & rd /s /q \"{}\" & rd /s /q \"{}\" & rd /s /q \"{}\" & rd /s /q \"{}\"",
        targets[0], targets[1], targets[2], targets[3]
    );

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const DETACHED_PROCESS: u32 = 0x00000008;

        std::process::Command::new("cmd.exe")
            .raw_arg(format!("/C \"{}\"", cmd_line))
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(150));
        std::process::exit(0);
    });

    Ok(())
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
            downloader::start_aria2_download,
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
            read_clipboard_text,
            is_portable_mode,
            cleanup_portable_data
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
