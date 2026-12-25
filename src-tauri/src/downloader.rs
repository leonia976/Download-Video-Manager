use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

static ACTIVE_TASKS: LazyLock<Mutex<HashMap<String, u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static TASK_ACTIONS: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn default_audio_lang() -> String {
    "it_en".into()
}

#[derive(Deserialize, Clone)]
pub struct DownloadSettings {
    #[serde(default)]
    pub video_codec: String,
    #[serde(default)]
    pub audio_codec: String,
    pub video: bool,
    pub use_aria2c: Option<bool>,
    pub compatible_video: Option<bool>,
    pub extra_args: Option<String>,
    pub audio: bool,
    pub ffmpeg_merge: bool,
    pub embed_chapters: bool,
    pub sponsor_block: bool,
    pub embed_subs: bool,
    pub auto_subs: bool,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub write_info_json: bool,
    pub sub_langs: Option<Vec<String>>,
    pub file_conflict: String,
    pub output_template: String,
    pub container: String,
    #[serde(default = "default_audio_lang")]
    pub audio_lang: String,
    pub speed_limit: Option<String>,
    pub clip_start: Option<String>,
    pub cookies_source: Option<String>,
    pub cookies_file: Option<String>,
    pub clip_end: Option<String>,
}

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

#[derive(Serialize, Deserialize, Clone)]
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
}

fn resolve_real_path(raw: &str) -> String {
    let p = std::path::Path::new(raw);
    if p.exists() {
        return raw.to_string();
    }
    if let (Some(parent), Some(target_name)) = (p.parent(), p.file_name().and_then(|n| n.to_str())) {
        if let Ok(entries) = std::fs::read_dir(parent) {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            let prefix: String = target_name.chars().take_while(|&c| c != '\u{FFFD}').collect();
            for entry in entries.flatten() {
                let path_buf = entry.path();
                if let Some(name) = path_buf.file_name().and_then(|n| n.to_str()) {
                    if !prefix.is_empty() && name.starts_with(&prefix) && name.ends_with(ext) {
                        return path_buf.to_string_lossy().to_string();
                    }
                }
            }
        }
    }
    raw.to_string()
}

fn parse_custom_args(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = '"';

    for c in input.chars() {
        if in_quotes {
            if c == quote_char {
                in_quotes = false;
            } else {
                current.push(c);
            }
        } else if c == '"' || c == '\'' {
            in_quotes = true;
            quote_char = c;
        } else if c.is_whitespace() {
            if !current.is_empty() {
                result.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}
#[tauri::command]
pub async fn start_media_download(
    app: AppHandle,
    task_id: String,
    url: String,
    format_id: String,
    output_dir: String,
    use_aria2c: bool,
    settings: DownloadSettings,
) -> Result<(), String> {
    crate::push_log(&app, "INFO", "downloader", &format!("Download started: {}", url), true);
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let bin_dir = base.join("bin");
    let ytdlp = bin_dir.join("yt-dlp.exe");
    if !ytdlp.exists() {
        return Err("yt-dlp.exe not found. Install it from the Tools tab..".into());
    }

    let aria2c_exists = bin_dir.join("aria2c.exe").exists();
    let tid = task_id.clone();

    tauri::async_runtime::spawn_blocking(move || {
        {
            let mut actions = TASK_ACTIONS.lock().unwrap();
            actions.remove(&tid);
        }

        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut use_multistreams = false;
        let is_compat = settings.compatible_video.unwrap_or(false);
        let v_codec = if is_compat { "[vcodec^=avc1]" } else { "" };
        let a_codec = if is_compat { "[acodec^=mp4a]" } else { "" };

        let is_mp3_preset = format_id.starts_with("mp3_");
        let is_exact_format = !format_id.starts_with("best") && !is_mp3_preset;

        let effective_format = if is_exact_format {
            format!("{}/bestvideo[height<=1080]+bestaudio/best", format_id)
        } else if (!settings.video && settings.audio) || is_mp3_preset {
            match settings.audio_lang.as_str() {
                "original" => format!("bestaudio{0}/bestaudio/best", a_codec),
                custom if custom != "it_en" && !custom.is_empty() => {
                    format!(
                        "bestaudio{0}[language={1}]/bestaudio[language={1}]/bestaudio/best",
                        a_codec, custom
                    )
                }
                _ => format!(
                    "bestaudio{0}[language=it]/bestaudio{0}[language=en]/bestaudio[language=it]/bestaudio[language=en]/bestaudio/best",
                    a_codec
                ),
            }
        } else {
            let h_filter = if format_id.contains("2160") {
                "[height<=2160]"
            } else if format_id.contains("1440") {
                "[height<=1440]"
            } else if format_id.contains("1080") {
                "[height<=1080]"
            } else if format_id.contains("720") {
                "[height<=720]"
            } else if format_id.contains("480") {
                "[height<=480]"
            } else if format_id.contains("360") {
                "[height<=360]"
            } else if format_id.contains("240") {
                "[height<=240]"
            } else if format_id.contains("144") {
                "[height<=144]"
            } else {
                ""
            };

            match settings.audio_lang.as_str() {
                "original" => format!(
                    "bestvideo{0}{1}[protocol!=m3u8_native]+bestaudio{2}/bestvideo{0}[protocol!=m3u8_native]+bestaudio/bestvideo{0}+bestaudio/best{0}/best",
                    h_filter, v_codec, a_codec
                ),
                "all" => {
                    use_multistreams = true;
                    format!(
                        "bestvideo{0}{1}[protocol!=m3u8_native]+mergeall[vcodec=none]/bestvideo{0}[protocol!=m3u8_native]+mergeall[vcodec=none]/bestvideo{0}+bestaudio/best",
                        h_filter, v_codec
                    )
                }
                custom if custom != "it_en" && !custom.is_empty() => {
                    format!(
                        "bestvideo{0}{1}[protocol!=m3u8_native]+bestaudio{2}[language={3}]/bestvideo{0}[protocol!=m3u8_native]+bestaudio[language={3}]/bestvideo{0}+bestaudio/best{0}/best",
                        h_filter, v_codec, a_codec, custom
                    )
                }
                _ => format!(
                    "bestvideo{0}{1}[protocol!=m3u8_native]+bestaudio{2}[language=it]/bestvideo{0}{1}[protocol!=m3u8_native]+bestaudio{2}[language=en]/bestvideo{0}[protocol!=m3u8_native]+bestaudio[language=it]/bestvideo{0}[protocol!=m3u8_native]+bestaudio[language=en]/bestvideo{0}+bestaudio/best{0}/best",
                    h_filter, v_codec, a_codec
                ),
            }
        };
        let tmpl = if settings.output_template.trim().is_empty() {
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
            "--newline".to_string(),
            "--progress".to_string(),
            "--progress-template".to_string(),
            "download:PROG:%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress._total_bytes_str,progress._total_bytes_estimate_str,progress._downloaded_bytes_str)s".to_string(),
            "--no-warnings".to_string(),
            "--no-playlist".to_string(),
            "--no-check-certificates".to_string(),
            "--concurrent-fragments".to_string(),
            "8".to_string(),
            "--retries".to_string(),
            "10".to_string(),
            "--fragment-retries".to_string(),
            "10".to_string(),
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

        if settings.embed_chapters {
            args.push("--embed-chapters".to_string());
        }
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
        if settings.auto_subs {
            args.push("--write-auto-subs".to_string());
        }
        if settings.embed_thumbnail {
            args.push("--embed-thumbnail".to_string());
        }
        if settings.embed_metadata {
            args.push("--embed-metadata".to_string());
        }
        if settings.write_info_json {
            args.push("--write-info-json".to_string());
        }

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

        let _ = app.emit(
            "app-log",
            serde_json::json!({
                "timestamp": "",
                "level": "info",
                "source": "yt-dlp",
                "message": format!("$ yt-dlp {}", args.join(" "))
            }),
        );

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
                if n == 0 {
                    break;
                }
                let trimmed = err_line.trim();
                if !trimmed.is_empty() {
                    let is_err = trimmed.contains("ERROR:") || trimmed.starts_with("ERROR");
                    let _ = app_err.emit(
                        "app-log",
                        serde_json::json!({
                            "timestamp": "",
                            "level": if is_err { "error" } else { "info" },
                            "source": "yt-dlp",
                            "message": trimmed
                        }),
                    );
                    if is_err {
                        last_err = trimmed.to_string();
                    } else {
                        let mut dummy = None;
                        parse_line(
                            trimmed,
                            &app_err,
                            &tid_err,
                            &mut dummy,
                            &ffmpeg_flag_err,
                            &last_emit_err,
                        );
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
            if n == 0 {
                break;
            }
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("PROG:") && !trimmed.starts_with("DVM_PROGRESS:") {
                let display_msg = if let Some(path) = trimmed.strip_prefix("FINAL_PATH:") {
                    format!("File saved: {}", path)
                } else {
                    trimmed.to_string()
                };
                let _ = app.emit(
                    "app-log",
                    serde_json::json!({
                        "timestamp": "",
                        "level": "info",
                        "source": "yt-dlp",
                        "message": display_msg
                    }),
                );
            }

            parse_line(
                &line,
                &app,
                &tid,
                &mut final_file,
                &is_ffmpeg_active,
                &last_emit,
            );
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

                    let _ = app.emit(
                        "download-progress",
                        DownloadProgressPayload {
                            task_id: tid,
                            status: "completed".into(),
                            progress: 100.0,
                            speed: "".into(),
                            eta: "00:00".into(),
                            size_str: "".into(),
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
    if trimmed.is_empty() {
        return;
    }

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
        if ffmpeg_flag.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let parts: Vec<&str> = rest.split('|').collect();
        let pct_str = parts.first().unwrap_or(&"0").replace('%', "").trim().to_string();
        let progress = pct_str.parse::<f64>().unwrap_or(0.0);

        if progress < 99.9 {
            let mut guard = last_emit.lock().unwrap();
            if guard.elapsed() < Duration::from_millis(250) {
                return;
            }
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
        let size_str = if raw_size == "N/A" || raw_size == "Unknown" {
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
pub fn pause_or_cancel_download(task_id: String, action: String) -> Result<(), String> {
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
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let history_file = base.join("history.json");
    let json = serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())?;
    std::fs::write(history_file, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn load_download_history(app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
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
#[tauri::command]
pub async fn start_aria2_download(
    app: AppHandle,
    task_id: String,
    url: String,
    output_dir: String,
) -> Result<(), String> {
    let bin_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("bin");
    let aria2_path = bin_dir.join("aria2c.exe");

    if !aria2_path.exists() {
        return Err("aria2c.exe not found. Install it from Tools first.".into());
    }

    let tid = task_id.clone();
    std::thread::spawn(move || {
        use std::io::{BufReader, Read};
        use std::process::{Command, Stdio};
        #[cfg(windows)]
        use std::os::windows::process::CommandExt;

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
                        error: Some(format!("aria2c startup error: {}", e)),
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
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        let mut byte = [0u8; 1];

        let throttle_interval = Duration::from_millis(250);
        let mut last_emit = Instant::now() - throttle_interval;

        while let Ok(n) = reader.read(&mut byte) {
            if n == 0 {
                break;
            }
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
                                    let _ = app.emit(
                                        "download-log",
                                        serde_json::json!({
                                            "task_id": tid,
                                            "line": trimmed
                                        }),
                                    );

                                    let size_str = trimmed
                                        .split_whitespace()
                                        .nth(1)
                                        .and_then(|s| s.split('(').next())
                                        .unwrap_or("")
                                        .to_string();
                                    let speed = trimmed
                                        .split("DL:")
                                        .nth(1)
                                        .and_then(|s| s.split_whitespace().next())
                                        .unwrap_or("")
                                        .to_string();
                                    let eta = trimmed
                                        .split("ETA:")
                                        .nth(1)
                                        .and_then(|s| s.split(']').next())
                                        .unwrap_or("--:--")
                                        .to_string();

                                    let _ = app.emit(
                                        "download-progress",
                                        DownloadProgressPayload {
                                            task_id: tid.clone(),
                                            status: "downloading".into(),
                                            progress: pct,
                                            speed,
                                            eta,
                                            size_str,
                                            file_path: None,
                                            error: None,
                                        },
                                    );
                                }
                            }
                        } else {
                            let _ = app.emit(
                                "download-log",
                                serde_json::json!({
                                    "task_id": tid,
                                    "line": trimmed
                                }),
                            );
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
                let file_name = url
                    .split('?')
                    .next()
                    .and_then(|u| u.split('/').last())
                    .filter(|f| !f.is_empty() && !url.starts_with("magnet:"))
                    .map(|f| std::path::Path::new(&output_dir).join(f).to_string_lossy().to_string())
                    .unwrap_or(output_dir);

                let _ = app.emit(
                    "download-progress",
                    DownloadProgressPayload {
                        task_id: tid,
                        status: "completed".into(),
                        progress: 100.0,
                        speed: "".into(),
                        eta: "00:00".into(),
                        size_str: "".into(),
                        file_path: Some(file_name),
                        error: None,
                    },
                );
            }
            _ => {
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
                        error: Some("aria2c download interrupted or failed".into()),
                    },
                );
            }
        }
    });

    Ok(())
}
