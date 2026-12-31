mod downloader;
mod extractor;
mod tools;
mod sniffer;
mod search_engines;
mod py_worker;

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
        "level": level.to_uppercase(),
        "source": source,
        "message": message
    });
    let _ = app.emit("app-log", &payload);

    if write_to_file {
        if let Ok(dir) = app.path().app_log_dir() {
            let _ = fs::create_dir_all(&dir);
            let file_path = dir.join("dvm.log");
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&file_path) {
                let _ = writeln!(f, "{} [{}] {}: {}", ts, level.to_uppercase(), source, message);
            }
        }
    }
}

#[tauri::command]
fn write_ui_log(app: AppHandle, level: String, source: String, message: String, write_to_file: Option<bool>) {
    push_log(&app, &level, &source, &message, write_to_file.unwrap_or(true));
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
    push_log(&app, "WARN", "app", "Portable data reset initiated by user", true);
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

fn copy_dir_all(src: impl AsRef<std::path::Path>, dst: impl AsRef<std::path::Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

pub fn sync_ytdlp_plugins(app: &tauri::AppHandle) {
    if let Ok(res_dir) = app.path().resource_dir() {
        let src_plugins = res_dir.join("yt-dlp-plugins");
        if src_plugins.exists() {
            if let Ok(bin_dir) = tools::get_bin_dir(app) {
                let dst_plugins = bin_dir.join("yt-dlp-plugins");
                if let Err(e) = copy_dir_all(&src_plugins, &dst_plugins) {
                    push_log(app, "WARN", "app", &format!("Failed to sync yt-dlp-plugins: {}", e), true);
                }
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct LanguagePack {
    pub code: String,
    pub name: String,
    pub strings: std::collections::HashMap<String, String>,
}

fn get_languages_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let base_dir = if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            if exe_dir.join("portable.txt").exists() || exe_dir.join("bin").exists() {
                exe_dir.to_path_buf()
            } else {
                app.path().app_local_data_dir().map_err(|e| e.to_string())?
            }
        } else {
            app.path().app_local_data_dir().map_err(|e| e.to_string())?
        }
    } else {
        app.path().app_local_data_dir().map_err(|e| e.to_string())?
    };

    let lang_dir = base_dir.join("languages");
    if !lang_dir.exists() {
        std::fs::create_dir_all(&lang_dir).map_err(|e| e.to_string())?;
    }
    Ok(lang_dir)
}

#[tauri::command]
fn list_custom_languages(app: tauri::AppHandle) -> Result<Vec<LanguagePack>, String> {
    let dir = get_languages_dir(&app)?;
    let mut packs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(pack) = serde_json::from_str::<LanguagePack>(&content) {
                        if !pack.code.trim().is_empty() && !pack.name.trim().is_empty() {
                            packs.push(pack);
                        }
                    }
                }
            }
        }
    }
    packs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(packs)
}
#[tauri::command]
fn import_language_file(app: tauri::AppHandle, source_path: String) -> Result<LanguagePack, String> {
    let content = std::fs::read_to_string(&source_path)
        .map_err(|e| format!("Cannot read language file: {}", e))?;
    let pack: LanguagePack = serde_json::from_str(&content)
        .map_err(|e| format!("Invalid JSON format: {}", e))?;

    let safe_code: String = pack
        .code
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();

    if safe_code.is_empty() || pack.name.trim().is_empty() || pack.strings.is_empty() {
        return Err("Language file must contain 'code', 'name' and 'strings'.".into());
    }

    let dir = get_languages_dir(&app)?;
    let dest_path = dir.join(format!("{}.json", safe_code));
    std::fs::write(&dest_path, content)
        .map_err(|e| format!("Failed to save language in AppData: {}", e))?;

    push_log(&app, "INFO", "app", &format!("Imported custom language pack: {}", safe_code), true);

    Ok(LanguagePack {
        code: safe_code,
        name: pack.name.trim().to_string(),
        strings: pack.strings,
    })
}

#[tauri::command]
fn delete_custom_language(app: tauri::AppHandle, code: String) -> Result<(), String> {
    let dir = get_languages_dir(&app)?;
    let file_path = dir.join(format!("{}.json", code.trim().to_lowercase()));
    if file_path.exists() {
        std::fs::remove_file(file_path).map_err(|e| e.to_string())?;
        push_log(&app, "INFO", "app", &format!("Deleted language pack: {}", code), true);
    }
    Ok(())
}

#[tauri::command]
fn export_language_template(dest_path: String, json_content: String) -> Result<(), String> {
    std::fs::write(&dest_path, json_content)
        .map_err(|e| format!("Failed to export template: {}", e))
}

#[tauri::command]
fn save_text_file(dest_path: String, content: String) -> Result<(), String> {
    std::fs::write(&dest_path, content).map_err(|e| format!("Save error: {}", e))
}

#[tauri::command]
fn read_text_file(source_path: String) -> Result<String, String> {
    std::fs::read_to_string(&source_path).map_err(|e| format!("Read error: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            sync_ytdlp_plugins(app.handle());
            push_log(app.handle(), "INFO", "app", "DVM initialized and ready", true);

            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

            let show_i = MenuItem::with_id(app, "show", "Apri DvM", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Esci", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("DvM - Download Video Manager")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.unminimize();
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => {
                        downloader::kill_all_active_downloads();
                        py_worker::restart_worker();
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.unminimize();
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            let _tray = tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed = event {
                downloader::kill_all_active_downloads();
                py_worker::restart_worker();
            }
        })
        .invoke_handler(tauri::generate_handler![
            tools::check_all_tools,
            save_text_file,
            read_text_file,
            list_custom_languages,
            import_language_file,
            delete_custom_language,
            export_language_template,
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
            tools::inspect_raw_json,
            write_ui_log,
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
