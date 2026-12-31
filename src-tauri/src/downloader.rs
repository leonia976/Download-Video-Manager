use std::sync::LazyLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

static ACTIVE_TASKS: LazyLock<Mutex<HashMap<String, u32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static TASK_ACTIONS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Serialize, Clone)]
pub struct DownloadProgressPayload {
    pub task_id: String,
    pub status: String,
    pub progress: f64,
    pub speed: String,
    pub eta: String,
    pub size_str: String,
    pub file_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DownloadSettings {
    pub video: bool,
    pub audio: bool,
    pub container: String,
    pub video_codec: String,
    pub audio_codec: String,
    pub audio_lang: String,
    pub speed_limit: Option<String>,
    pub output_template: String,
    pub file_conflict: String,
    pub embed_chapters: bool,
    pub sponsor_block: bool,
    pub embed_subs: bool,
    pub auto_subs: bool,
    pub sub_langs: Option<Vec<String>>,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub write_info_json: bool,
    pub ffmpeg_merge: bool,
    pub use_aria2c: Option<bool>,
    pub compatible_video: Option<bool>,
    pub cookies_source: Option<String>,
    pub cookies_file: Option<String>,
    pub extra_args: Option<String>,
    pub clip_start: Option<String>,
    pub clip_end: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub thumbnail: String,
    pub format_id: String,
    pub format_label: String,
    pub size_str: String,
    pub file_path: String,
    pub downloaded_at: String,
    pub timestamp: String,
}

fn resolve_real_path(raw: &str) -> String {
    let clean = raw.trim().trim_matches('"');
    if clean.is_empty() {
        return String::new();
    }
    let p = std::path::Path::new(clean);
    if p.exists() {
        return clean.to_string();
    }

    if let (Some(parent), Some(fname)) = (p.parent(), p.file_name().and_then(|f| f.to_str())) {
        if let Ok(entries) = std::fs::read_dir(parent) {
            let target_chars: Vec<char> = fname.chars().collect();
            for entry in entries.flatten() {
                let candidate = entry.file_name();
                let cand_str = candidate.to_string_lossy();
                let cand_chars: Vec<char> = cand_str.chars().collect();
                if cand_chars.len() == target_chars.len() {
                    let matches = target_chars
                        .iter()
                        .zip(cand_chars.iter())
                        .all(|(tc, cc)| *tc == '\u{FFFD}' || tc == cc);
                    if matches {
                        return entry.path().to_string_lossy().to_string();
                    }
                }
            }
        }
    }

    clean.to_string()
}

#[tauri::command]
pub async fn start_media_download(
    app: AppHandle,
    task_id: String,
    url: String,
    format_id: String,
    output_dir: String,
    use_aria2c: bool,
    custom_title: Option<String>,
    settings: DownloadSettings,
) -> Result<(), String> {
    let bin_dir = crate::tools::get_bin_dir(&app)?;
    let ytdlp = bin_dir.join("yt-dlp.exe");

    if !ytdlp.exists() {
        return Err("yt-dlp.exe not found. Please install the components from Tools first.".into());
    }
    {
        let mut actions = TASK_ACTIONS.lock().unwrap();
        actions.remove(&task_id);
    }

    let tid = task_id.clone();
    std::thread::spawn(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);
        let aria2c_exists = bin_dir.join("aria2c.exe").exists();

        let is_mp3_preset = format_id.starts_with("mp3_");
        let is_exact_format = !format_id.is_empty()
            && !is_mp3_preset
            && !format_id.starts_with("bestvideo")
            && format_id != "best";

        let mut use_multistreams = false;
        let effective_format = if is_mp3_preset {
            "bestaudio/best".to_string()
        } else if !settings.video && settings.audio {
            if is_exact_format {
                format_id.clone()
            } else {
                "bestaudio/best".to_string()
            }
        } else if is_exact_format {
            if format_id.contains('+') {
                format_id.clone()
            } else {
                format!("{}+bestaudio/{}/best", format_id, format_id)
            }
        } else if settings.compatible_video.unwrap_or(false) {
            let max_h = if format_id.contains("1080") {
                "[height<=1080]"
            } else if format_id.contains("720") {
                "[height<=720]"
            } else if format_id.contains("480") {
                "[height<=480]"
            } else if format_id.contains("360") {
                "[height<=360]"
            } else {
                ""
            };
            format!(
                "bestvideo{}[vcodec^=avc1]+bestaudio[acodec^=mp4a]/best{}[ext=mp4]/best",
                max_h, max_h
            )
        } else if settings.audio_lang == "all" {
            use_multistreams = true;
            if format_id.contains('+') {
                format_id.replace("+bestaudio", "+mergeall[vcodec=none]")
            } else {
                "bestvideo+mergeall[vcodec=none]/best".to_string()
            }
        } else if !settings.audio_lang.is_empty() && settings.audio_lang != "default" {
            let lang = &settings.audio_lang;
            if format_id.contains('+') {
                let parts: Vec<&str> = format_id.splitn(2, '+').collect();
                format!(
                    "{}+bestaudio[language^={}]/bestvideo+bestaudio[language^={}]/best",
                    parts[0], lang, lang
                )
            } else {
                format!("bestvideo+bestaudio[language^={}]/best", lang)
            }
        } else if format_id.is_empty() {
            "bestvideo+bestaudio/best".to_string()
        } else {
            format_id.clone()
        };

        let clean_custom = custom_title
            .unwrap_or_default()
            .trim()
            .replace('%', "_");

        let has_valid_chars = clean_custom.chars().any(|c| c.is_alphanumeric());

        let tmpl = if has_valid_chars {
            format!("{}.%(ext)s", clean_custom)
        } else if settings.output_template.trim().is_empty() {
            "%(title)s.%(ext)s".to_string()
        } else {
            settings.output_template.trim().to_string()
        };

        let output_template = PathBuf::from(&output_dir)
            .join(tmpl)
            .to_string_lossy()
            .to_string();

        let mut args = vec![
            "--encoding".to_string(),
            "utf-8".to_string(),
            "--windows-filenames".to_string(),
            "--trim-filenames".to_string(),
            "150".to_string(),
            "--newline".to_string(),
            "--progress".to_string(),
            "--progress-template".to_string(),
            "download:PROG:%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress._downloaded_bytes_str)s / %(progress._total_bytes_str,progress._total_bytes_estimate_str)s".to_string(),
            "--no-warnings".to_string(),
            "--no-playlist".to_string(),
            "--no-check-certificates".to_string(),
            "--concurrent-fragments".to_string(),
            "3".to_string(),
            "--file-access-retries".to_string(),
            "10".to_string(),
            "--retries".to_string(),
            "15".to_string(),
            "--fragment-retries".to_string(),
            "20".to_string(),
            "-f".to_string(),
            effective_format,
            "--ffmpeg-location".to_string(),
            bin_dir.to_string_lossy().to_string(),
            "--print".to_string(),
            "after_move:FINAL_PATH:%(filepath)s".to_string(),
            "-o".to_string(),
            output_template,
        ];
        if let Some(ref limit) = settings.speed_limit {
            if !limit.is_empty() && limit != "0" {
                args.push("--limit-rate".to_string());
                args.push(limit.clone());
            }
        }
        let deno_path = bin_dir.join("deno.exe");
        if deno_path.exists() {
            args.push("--js-runtimes".to_string());
            args.push(format!("deno:{}", deno_path.to_string_lossy()));
        }

        if use_multistreams {
            args.push("--audio-multistreams".to_string());
        }

        let is_audio_only_container = matches!(
            settings.container.as_str(),
            "m4a" | "mp3" | "ogg" | "flac" | "opus" | "webm_audio"
        ) && !settings.video;

        let mut ff_args = Vec::new();
        match settings.video_codec.as_str() {
            "h265" => ff_args.push("-c:v libx265 -crf 22 -preset fast".to_string()),
            "h264" => ff_args.push("-c:v libx264 -crf 20 -preset fast".to_string()),
            "av01" => ff_args.push("-c:v libsvtav1 -crf 28 -preset 6".to_string()),
            "vp9" | "vp9.2" => ff_args.push("-c:v libvpx-vp9 -crf 30 -b:v 0".to_string()),
            "vp8" => ff_args.push("-c:v libvpx -crf 10 -b:v 2M".to_string()),
            "theora" => ff_args.push("-c:v libtheora -q:v 7".to_string()),
            _ => {}
        }
        match settings.audio_codec.as_str() {
            "ac3" => ff_args.push("-c:a ac3 -b:a 384k".to_string()),
            "eac3" => ff_args.push("-c:a eac3 -b:a 384k".to_string()),
            "dts" => ff_args.push("-c:a dca -strict -2 -b:a 768k".to_string()),
            "aac" | "mp4a" => ff_args.push("-c:a aac -b:a 256k".to_string()),
            "mp3" => ff_args.push("-c:a libmp3lame -b:a 320k".to_string()),
            "opus" => ff_args.push("-c:a libopus -b:a 192k".to_string()),
            "vorbis" => ff_args.push("-c:a libvorbis -q:a 6".to_string()),
            "flac" => ff_args.push("-c:a flac".to_string()),
            "alac" => ff_args.push("-c:a alac".to_string()),
            "wav" => ff_args.push("-c:a pcm_s16le".to_string()),
            _ => {}
        }

        if is_mp3_preset {
            let bitrate = match format_id.as_str() {
                "mp3_320" => "320K",
                "mp3_256" => "256K",
                "mp3_192" => "192K",
                "mp3_128" => "128K",
                _ => "192K",
            };
            args.push("-x".to_string());
            args.push("--audio-format".to_string());
            args.push("mp3".to_string());
            args.push("--audio-quality".to_string());
            args.push(bitrate.to_string());
        } else if !settings.video && settings.audio {
            args.push("-x".to_string());
            let target_audio_fmt = match settings.audio_codec.as_str() {
                "flac" | "alac" | "wav" | "aiff" | "opus" | "vorbis" | "mp3" | "m4a" => {
                    settings.audio_codec.as_str()
                }
                "aac" | "mp4a" => "m4a",
                _ => match settings.container.as_str() {
                    "ogg" => "vorbis",
                    "webm_audio" => "opus",
                    "m4a" | "mp3" | "flac" | "opus" => settings.container.as_str(),
                    _ => "best",
                },
            };
            if target_audio_fmt != "best" {
                args.push("--audio-format".to_string());
                args.push(target_audio_fmt.to_string());
            }
        } else if !ff_args.is_empty() && !is_audio_only_container {
            let video_container = match settings.container.as_str() {
                "mp4" | "webm" | "mkv" => settings.container.as_str(),
                _ => "mkv",
            };
            if ff_args.iter().all(|a| a.starts_with("-c:a")) {
                ff_args.insert(0, "-c:v copy".to_string());
            }
            if ff_args.iter().all(|a| a.starts_with("-c:v")) {
                ff_args.push("-c:a copy".to_string());
            }
            args.push("--recode-video".to_string());
            args.push(video_container.to_string());
            args.push("--postprocessor-args".to_string());
            args.push(format!("VideoConvertor:{}", ff_args.join(" ")));
        } else if settings.ffmpeg_merge
            && !settings.container.is_empty()
            && !is_audio_only_container
            && (!is_exact_format || format_id.contains('+'))
        {
            let video_container = match settings.container.as_str() {
                "mp4" | "webm" | "mkv" => settings.container.as_str(),
                _ => "mp4",
            };
            args.push("--merge-output-format".to_string());
            args.push(video_container.to_string());
        }

        match settings.file_conflict.as_str() {
            "overwrite" => args.push("--force-overwrites".to_string()),
            _ => args.push("--no-overwrites".to_string()),
        }

        if settings.embed_chapters { args.push("--embed-chapters".to_string()); }
        if settings.sponsor_block {
            args.push("--sponsorblock-remove".to_string());
            args.push("all".to_string());
        }
        if settings.embed_subs {
            let langs = settings
                .sub_langs
                .as_ref()
                .filter(|v| !v.is_empty())
                .map(|v| v.join(","))
                .unwrap_or_else(|| "it,en".to_string());
            args.push("--embed-subs".to_string());
            args.push("--sub-langs".to_string());
            args.push(langs);
        }
        if settings.auto_subs { args.push("--write-auto-subs".to_string()); }
        if settings.embed_thumbnail { args.push("--embed-thumbnail".to_string()); }
        if settings.embed_metadata { args.push("--embed-metadata".to_string()); }
        if settings.write_info_json { args.push("--write-info-json".to_string()); }
        let start = settings.clip_start.as_deref().unwrap_or("").trim();
        let end = settings.clip_end.as_deref().unwrap_or("").trim();
        if !start.is_empty() || !end.is_empty() {
            let s = if start.is_empty() { "00:00" } else { start };
            let e = if end.is_empty() { "inf" } else { end };
            args.push("--download-sections".to_string());
            args.push(format!("*{}-{}", s, e));
            args.push("--force-keyframes-at-cuts".to_string());
        }
        let enable_aria2c = settings.use_aria2c.unwrap_or(use_aria2c);
        let is_youtube = url.contains("youtube.com") || url.contains("youtu.be");

        if enable_aria2c && aria2c_exists && !is_youtube {
            args.push("--downloader".to_string());
            args.push("aria2c".to_string());
            args.push("--downloader-args".to_string());
            args.push("aria2c:-x 8 -s 8 -k 1M".to_string());
        }

        let mut has_cookies = false;
        if let Some(ref c_src) = settings.cookies_source {
            match c_src.as_str() {
                "chrome" | "firefox" | "edge" | "brave" | "opera" | "vivaldi" => {
                    args.push("--cookies-from-browser".to_string());
                    args.push(c_src.clone());
                    has_cookies = true;
                }
                "file" => {
                    if let Some(ref c_file) = settings.cookies_file {
                        let clean_path = c_file.trim();
                        if !clean_path.is_empty() && std::path::Path::new(clean_path).exists() {
                            args.push("--cookies".to_string());
                            args.push(clean_path.to_string());
                            has_cookies = true;
                        }
                    }
                }
                _ => {}
            }
        }

        if !has_cookies {
            args.push("--extractor-args".to_string());
            args.push("youtube:player_client=default,-web_safari".to_string());
        }

        if let Some(ref raw_extra) = settings.extra_args {
            let trimmed = raw_extra.trim();
            if !trimmed.is_empty() {
                args.extend(parse_custom_args(trimmed));
            }
        }
        args.push(url.clone());

        crate::push_log(&app, "INFO", "yt-dlp", &format!("$ yt-dlp {}", args.join(" ")), true);
        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.env("PYTHONUTF8", "1");
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.env("PYTHONUNBUFFERED", "1");
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.args(&args);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                crate::push_log(&app, "ERROR", "yt-dlp", &format!("Startup error: {}", e), true);
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressPayload {
                        task_id: tid,
                        status: "error".into(),
                        progress: 0.0,
                        speed: "".into(),
                        eta: "".into(),
                        size_str: "".into(),
                        file_path: None,
                        error: Some(format!("yt-dlp startup error: {}", e)),
                    },
                );
                return;
            }
        };

        {
            let mut map = ACTIVE_TASKS.lock().unwrap();
            map.insert(tid.clone(), child.id());
        }

        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();

        let last_emit = Arc::new(Mutex::new(Instant::now() - Duration::from_millis(250)));
        let app_err = app.clone();
        let tid_err = tid.clone();
        let is_ffmpeg_active = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ffmpeg_flag_err = is_ffmpeg_active.clone();
        let last_emit_err = last_emit.clone();

        let stderr_handle = std::thread::spawn(move || {
            let mut err_reader = BufReader::new(stderr);
            let mut err_line = String::new();
            let mut last_err = String::new();
            while let Ok(n) = err_reader.read_line(&mut err_line) {
                if n == 0 { break; }
                let trimmed = err_line.trim();
                if !trimmed.is_empty() {
                    let is_err = trimmed.contains("ERROR:") || trimmed.starts_with("ERROR");
                    crate::push_log(&app_err, if is_err { "ERROR" } else { "INFO" }, "yt-dlp", trimmed, true);
                    if is_err {
                        last_err = trimmed.to_string();
                    } else {
                        let mut dummy = None;
                        parse_line(trimmed, &app_err, &tid_err, &mut dummy, &ffmpeg_flag_err, &last_emit_err);
                    }
                }
                err_line.clear();
            }
            last_err
        });

        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let mut final_file: Option<String> = None;

        while let Ok(n) = reader.read_line(&mut line) {
            if n == 0 { break; }
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("PROG:") && !trimmed.starts_with("DVM_PROGRESS:") {
                let display_msg = if let Some(path) = trimmed.strip_prefix("FINAL_PATH:") {
                    format!("File saved: {}", path)
                } else {
                    trimmed.to_string()
                };
                crate::push_log(&app, "INFO", "yt-dlp", &display_msg, true);
            }
            parse_line(&line, &app, &tid, &mut final_file, &is_ffmpeg_active, &last_emit);
            line.clear();
        }
        let status = child.wait();
        let last_stderr = stderr_handle.join().unwrap_or_default();
        {
            let mut map = ACTIVE_TASKS.lock().unwrap();
            map.remove(&tid);
        }

        let user_action = {
            let mut actions = TASK_ACTIONS.lock().unwrap();
            actions.remove(&tid)
        };

        if let Some(act) = user_action {
            if act == "pause" {
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressPayload {
                        task_id: tid,
                        status: "paused".into(),
                        progress: -1.0,
                        speed: "On a break".into(),
                        eta: "--:--".into(),
                        size_str: "".into(),
                        file_path: None,
                        error: None,
                    },
                );
            }
            return;
        }

        match status {
            Ok(s) if s.success() => {
                let valid_file = final_file
                    .as_ref()
                    .filter(|p| !p.trim().is_empty() && std::path::Path::new(p.trim()).exists())
                    .cloned();

                if let Some(mut real_path) = valid_file {
                    if !is_youtube {
                        let p = std::path::Path::new(&real_path);
                        if let (Some(parent), Some(stem), Some(ext)) = (
                            p.parent(),
                            p.file_stem().and_then(|s| s.to_str()),
                            p.extension().and_then(|e| e.to_str()),
                        ) {
                            if let Some(clean_stem) = stem.strip_suffix("_1") {
                                if !clean_stem.is_empty() {
                                    let target = parent.join(format!("{}.{}", clean_stem, ext));
                                    if !target.exists() && std::fs::rename(p, &target).is_ok() {
                                        real_path = target.to_string_lossy().to_string();
                                    }
                                }
                            }
                        }
                    }

                    let final_size_str = std::fs::metadata(&real_path)
                        .map(|m| {
                            let bytes = m.len() as f64;
                            if bytes >= 1_073_741_824.0 {
                                format!("{:.2} GB", bytes / 1_073_741_824.0)
                            } else if bytes >= 1_048_576.0 {
                                format!("{:.2} MB", bytes / 1_048_576.0)
                            } else if bytes >= 1_024.0 {
                                format!("{:.1} KB", bytes / 1_024.0)
                            } else {
                                format!("{} B", m.len())
                            }
                        })
                        .unwrap_or_default();

                    crate::push_log(&app, "INFO", "downloader", &format!("Completed: {}", real_path), true);
                    let _ = app.emit(
                        "download-progress",
                        DownloadProgressPayload {
                            task_id: tid,
                            status: "completed".into(),
                            progress: 100.0,
                            speed: "".into(),
                            eta: "00:00".into(),
                            size_str: final_size_str,
                            file_path: Some(real_path),
                            error: None,
                        },
                    );
                } else {
                    let err_msg = if last_stderr.is_empty() {
                        "File was not created on disk (stream blocked or HTTP 403).".into()
                    } else {
                        last_stderr
                    };
                    crate::push_log(&app, "ERROR", "downloader", &err_msg, true);
                    let _ = app.emit(
                        "download-progress",
                        DownloadProgressPayload {
                            task_id: tid,
                            status: "error".into(),
                            progress: 0.0,
                            speed: "".into(),
                            eta: "".into(),
                            size_str: "".into(),
                            file_path: None,
                            error: Some(err_msg),
                        },
                    );
                }
            }
            _ => {
                let err_msg = if last_stderr.is_empty() {
                    "Download interrupted or format unavailable".into()
                } else {
                    last_stderr
                };
                crate::push_log(&app, "ERROR", "downloader", &err_msg, true);
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressPayload {
                        task_id: tid,
                        status: "error".into(),
                        progress: 0.0,
                        speed: "".into(),
                        eta: "".into(),
                        size_str: "".into(),
                        file_path: None,
                        error: Some(err_msg),
                    },
                );
            }
        }
    });

    Ok(())
}



fn parse_line(
    line: &str,
    app: &AppHandle,
    tid: &str,
    final_file: &mut Option<String>,
    ffmpeg_flag: &std::sync::atomic::AtomicBool,
    last_emit: &Arc<Mutex<Instant>>,
) {
    let trimmed = line.trim();
    if trimmed.is_empty() { return; }

    if let Some(path) = trimmed.strip_prefix("FINAL_PATH:") {
        *final_file = Some(resolve_real_path(path.trim()));
        return;
    }

    if trimmed.starts_with("[Merger]")
        || trimmed.starts_with("[ExtractAudio]")
        || trimmed.starts_with("[VideoConvertor]")
        || trimmed.starts_with("[Fixup")
    {
        ffmpeg_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        let msg = if trimmed.starts_with("[VideoConvertor]") {
            "FFmpeg encoding codec..."
        } else {
            "FFmpeg processing..."
        };
        let _ = app.emit(
            "download-progress",
            DownloadProgressPayload {
                task_id: tid.to_string(),
                status: "merging".into(),
                progress: 99.0,
                speed: msg.into(),
                eta: "Wait...".into(),
                size_str: "".into(),
                file_path: None,
                error: None,
            },
        );
        return;
    }

    if let Some(rest) = trimmed.strip_prefix("PROG:") {
        if ffmpeg_flag.load(std::sync::atomic::Ordering::SeqCst) { return; }
        let parts: Vec<&str> = rest.split('|').collect();
        let pct_str = parts.first().unwrap_or(&"0").replace('%', "").trim().to_string();
        let progress = pct_str.parse::<f64>().unwrap_or(0.0);

        if progress < 99.9 {
            let mut guard = last_emit.lock().unwrap();
            if guard.elapsed() < Duration::from_millis(250) { return; }
            *guard = Instant::now();
        }

        let raw_speed = parts.get(1).unwrap_or(&"").trim();
        let speed = if progress >= 99.9 {
            "FFmpeg starting...".to_string()
        } else if raw_speed == "N/A" || raw_speed == "Unknown" {
            "".to_string()
        } else {
            raw_speed.to_string()
        };

        let raw_eta = parts.get(2).unwrap_or(&"").trim();
        let eta = if raw_eta == "N/A" || raw_eta == "Unknown" {
            "--:--".to_string()
        } else {
            raw_eta.to_string()
        };

        let raw_size = parts.get(3).unwrap_or(&"").trim();
        let size_str = if raw_size.is_empty() || raw_size.contains("NA") || raw_size.contains("Unknown") {
            "".to_string()
        } else {
            raw_size.to_string()
        };

        let _ = app.emit(
            "download-progress",
            DownloadProgressPayload {
                task_id: tid.to_string(),
                status: if progress >= 99.9 { "merging".into() } else { "downloading".into() },
                progress,
                speed,
                eta,
                size_str,
                file_path: None,
                error: None,
            },
        );
    }
}

#[tauri::command]
pub fn pause_or_cancel_download(app: AppHandle, task_id: String, action: String) -> Result<(), String> {
    crate::push_log(&app, "WARN", "queue", &format!("Task {} action: {}", task_id, action), true);
    {
        let mut actions = TASK_ACTIONS.lock().unwrap();
        actions.insert(task_id.clone(), action);
    }

    let pid_opt = {
        let map = ACTIVE_TASKS.lock().unwrap();
        map.get(&task_id).copied()
    };

    if let Some(pid) = pid_opt {
        #[cfg(windows)]
        {
            let mut kill_cmd = Command::new("taskkill");
            kill_cmd.args(["/F", "/T", "/PID", &pid.to_string()]);
            kill_cmd.creation_flags(0x08000000);
            let _ = kill_cmd.output();
        }
    }
    Ok(())
}

pub fn kill_all_active_downloads() {
    let pids: Vec<u32> = {
        let mut map = ACTIVE_TASKS.lock().unwrap();
        let list = map.values().copied().collect();
        map.clear();
        list
    };

    #[cfg(windows)]
    for pid in pids {
        let mut kill_cmd = Command::new("taskkill");
        kill_cmd.args(["/F", "/T", "/PID", &pid.to_string()]);
        kill_cmd.creation_flags(0x08000000);
        let _ = kill_cmd.output();
    }
}

#[tauri::command]
pub fn save_download_history(app: AppHandle, entries: Vec<HistoryEntry>) -> Result<(), String> {
    let base = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let history_file = base.join("history.json");
    let json = serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())?;
    std::fs::write(history_file, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn load_download_history(app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    let base = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    let history_file = base.join("history.json");
    if !history_file.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(&history_file).map_err(|e| e.to_string())?;
    let mut entries: Vec<HistoryEntry> = serde_json::from_str(&content).unwrap_or_default();

    let mut changed = false;
    for entry in &mut entries {
        if entry.file_path.contains('\u{FFFD}') {
            let fixed = resolve_real_path(&entry.file_path);
            if fixed != entry.file_path {
                entry.file_path = fixed;
                changed = true;
            }
        }
    }
    if changed {
        if let Ok(json) = serde_json::to_string_pretty(&entries) {
            let _ = std::fs::write(&history_file, json);
        }
    }

    Ok(entries)
}

fn parse_custom_args(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quote: Option<char> = None;

    for c in raw.chars() {
        match (in_quote, c) {
            (Some(q), ch) if ch == q => {
                in_quote = None;
            }
            (Some(_), ch) => {
                current.push(ch);
            }
            (None, '"' | '\'') => {
                in_quote = Some(c);
            }
            (None, ch) if ch.is_whitespace() => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            (None, ch) => {
                current.push(ch);
            }
        }
    }

    if !current.is_empty() {
        args.push(current);
    }

    args
}

#[tauri::command]
pub async fn start_aria2_download(
    app: AppHandle,
    task_id: String,
    url: String,
    output_dir: String,
) -> Result<(), String> {
    let bin_dir = crate::tools::get_bin_dir(&app)?;
    let aria2_path = bin_dir.join("aria2c.exe");

    if !aria2_path.exists() {
        return Err("aria2c.exe not found. Install it from Tools first.".into());
    }

    crate::push_log(&app, "INFO", "aria2c", &format!("Starting aria2c (16x): {}", url), true);

    let tid = task_id.clone();
    std::thread::spawn(move || {
        use std::io::{BufReader, Read};
        use std::process::{Command, Stdio};
        #[cfg(windows)]
        use std::os::windows::process::CommandExt;

        let bt_trackers_arg = format!(
            "--bt-tracker={}",
            crate::search_engines::get_trackers().join(",")
        );

        let mut cmd = Command::new(&aria2_path);
        cmd.args([
            &url,
            "-d",
            &output_dir,
            "-x",
            "16",
            "-s",
            "16",
            "-k",
            "1M",
            "--continue=true",
            "--content-disposition=true",
            "--enable-dht=true",
            "--bt-enable-lpd=true",
            "--enable-peer-exchange=true",
            "--bt-max-peers=80",
            "--bt-tracker-connect-timeout=10",
            "--bt-tracker-timeout=10",
            &bt_trackers_arg,
            "--seed-time=0",
            "--summary-interval=1",
            "--console-log-level=notice",
        ]);


        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                crate::push_log(&app, "ERROR", "aria2c", &format!("Startup error: {}", e), true);
                let _ = app.emit("download-progress", DownloadProgressPayload { task_id: tid, status: "error".into(), progress: 0.0, speed: "".into(), eta: "".into(), size_str: "".into(), file_path: None, error: Some(format!("aria2c startup error: {}", e)) });
                return;
            }
        };

        {
            let mut map = ACTIVE_TASKS.lock().unwrap();
            map.insert(tid.clone(), child.id());
        }

        let stdout = child.stdout.take().unwrap();
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        let mut byte = [0u8; 1];
        let throttle_interval = Duration::from_millis(250);
        let mut last_emit = Instant::now() - throttle_interval;

        while let Ok(n) = reader.read(&mut byte) {
            if n == 0 { break; }
            if byte[0] == b'\n' || byte[0] == b'\r' {
                if !buf.is_empty() {
                    let line = String::from_utf8_lossy(&buf).to_string();
                    buf.clear();
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        if let (Some(p_start), Some(p_end)) = (trimmed.find('('), trimmed.find("%)")) {
                            if let Ok(pct) = trimmed[p_start + 1..p_end].parse::<f64>() {
                                if last_emit.elapsed() >= throttle_interval || pct >= 99.9 {
                                    last_emit = Instant::now();
                                    let size_str = trimmed.split_whitespace().nth(1).and_then(|s| s.split('(').next()).unwrap_or("").to_string();
                                    let speed = trimmed.split("DL:").nth(1).and_then(|s| s.split_whitespace().next()).unwrap_or("").to_string();
                                    let eta = trimmed.split("ETA:").nth(1).and_then(|s| s.split(']').next()).unwrap_or("--:--").to_string();
                                    let _ = app.emit("download-progress", DownloadProgressPayload { task_id: tid.clone(), status: "downloading".into(), progress: pct, speed, eta, size_str, file_path: None, error: None });
                                }
                            }
                        } else if trimmed.contains("Download complete:") || trimmed.contains("ERROR") {
                            crate::push_log(&app, if trimmed.contains("ERROR") { "ERROR" } else { "INFO" }, "aria2c", trimmed, true);
                        }
                    }
                }
            } else {
                buf.push(byte[0]);
            }
        }

        let status = child.wait();
        {
            let mut map = ACTIVE_TASKS.lock().unwrap();
            map.remove(&tid);
        }

        let user_action = {
            let mut actions = TASK_ACTIONS.lock().unwrap();
            actions.remove(&tid)
        };

        if let Some(act) = user_action {
            if act == "pause" {
                let _ = app.emit("download-progress", DownloadProgressPayload { task_id: tid, status: "paused".into(), progress: -1.0, speed: "On a break".into(), eta: "--:--".into(), size_str: "".into(), file_path: None, error: None });
            }
            return;
        }

        match status {
            Ok(s) if s.success() => {
                let file_name = url.split('?').next().and_then(|u| u.split('/').last()).filter(|f| !f.is_empty() && !url.starts_with("magnet:")).map(|f| std::path::Path::new(&output_dir).join(f).to_string_lossy().to_string()).unwrap_or(output_dir);
                crate::push_log(&app, "INFO", "aria2c", &format!("Completed: {}", file_name), true);
                let _ = app.emit("download-progress", DownloadProgressPayload { task_id: tid, status: "completed".into(), progress: 100.0, speed: "".into(), eta: "00:00".into(), size_str: "".into(), file_path: Some(file_name), error: None });
            }
            _ => {
                crate::push_log(&app, "ERROR", "aria2c", "aria2c download interrupted or failed", true);
                let _ = app.emit("download-progress", DownloadProgressPayload { task_id: tid, status: "error".into(), progress: 0.0, speed: "".into(), eta: "".into(), size_str: "".into(), file_path: None, error: Some("aria2c download interrupted or failed".into()) });
            }
        }
    });

    Ok(())
}
