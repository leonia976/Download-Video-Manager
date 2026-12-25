use crate::tools::get_ytdlp_path;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use std::time::Instant;
use tauri::AppHandle;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Serialize, Deserialize, Clone)]
pub struct VideoFormatOption {
    pub format_id: String,
    pub label: String,
    pub ext: String,
    pub filesize_mb: Option<f64>,
    pub resolution: Option<String>,
    pub fps: Option<u64>,
    pub vcodec: Option<String>,
    pub is_hdr: bool,
    pub is_best: bool,
    pub has_audio: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AudioTrackOption {
    pub format_id: String,
    pub lang: String,
    pub lang_label: String,
    pub abr: u64,
    pub codec: String,
    pub filesize_mb: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SubtitleOption {
    pub lang: String,
    pub name: String,
    pub ext: String,
    pub is_auto: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub uploader: String,
    pub duration_str: String,
    pub thumbnail: String,
    pub webpage_url: String,
    pub extractor: String,
    pub description: Option<String>,
    pub formats: Vec<VideoFormatOption>,
    pub audio_tracks: Vec<AudioTrackOption>,
    pub subtitles: Vec<SubtitleOption>,
}

fn format_duration(secs: f64) -> String {
    let total = secs.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

fn mp3_preset_formats() -> Vec<VideoFormatOption> {
    ["320", "256", "192", "128"]
        .iter()
        .map(|&kbps| VideoFormatOption {
            format_id: format!("mp3_{}", kbps),
            label: format!("MP3 Audio • {} kbps", kbps),
            ext: "mp3".into(),
            filesize_mb: None,
            resolution: Some(format!("{}kbps", kbps)),
            fps: None,
            vcodec: Some("MP3".into()),
            is_hdr: false,
            is_best: kbps == "320",
            has_audio: false,
        })
        .collect()
}

fn default_formats() -> Vec<VideoFormatOption> {
    let mut list = vec![
        VideoFormatOption {
            format_id: "bestvideo+bestaudio/best".into(),
            label: "Best Quality (Video-Audio)".into(),
            ext: "mp4".into(),
            filesize_mb: None,
            resolution: Some("BEST".into()),
            fps: None,
            vcodec: None,
            is_hdr: false,
            is_best: true,
            has_audio: true,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=1080]+bestaudio/best[height<=1080]".into(),
            label: "1080p Full HD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
            resolution: Some("1080P".into()),
            fps: Some(30),
            vcodec: None,
            is_hdr: false,
            is_best: false,
            has_audio: true,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=720]+bestaudio/best[height<=720]".into(),
            label: "720p HD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
            resolution: Some("720P".into()),
            fps: Some(30),
            vcodec: None,
            is_hdr: false,
            is_best: false,
            has_audio: true,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=480]+bestaudio/best[height<=480]".into(),
            label: "480p SD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
            resolution: Some("480P".into()),
            fps: Some(30),
            vcodec: None,
            is_hdr: false,
            is_best: false,
            has_audio: true,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=360]+bestaudio/best[height<=360]".into(),
            label: "360p".into(),
            ext: "mp4".into(),
            filesize_mb: None,
            resolution: Some("360P".into()),
            fps: Some(30),
            vcodec: None,
            is_hdr: false,
            is_best: false,
            has_audio: true,
        },
    ];
    list.extend(mp3_preset_formats());
    list
}
async fn fetch_og_image(page_url: &str) -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(4))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .ok()?;

    let html = client.get(page_url).send().await.ok()?.text().await.ok()?;
    let head = &html[..html.len().min(60_000)];

    for marker in ["og:image", "twitter:image"] {
        if let Some(pos) = head.find(marker) {
            let slice = &head[pos..head.len().min(pos + 600)];
            if let Some(c_pos) = slice.find("content=") {
                let after = &slice[c_pos + 8..];
                let quote = after.chars().next()?;
                if quote == '"' || quote == '\'' {
                    let inner = &after[1..];
                    if let Some(end) = inner.find(quote) {
                        let img_url = inner[..end].trim();
                        if img_url.starts_with("http") {
                            return Some(img_url.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

fn parse_single_entry(v: &Value, fallback_url: &str) -> MediaItem {
    let id = v["id"].as_str().unwrap_or("unknown").to_string();
    let title = v["title"].as_str().unwrap_or("Unknown title").to_string();
    let uploader = v["uploader"]
        .as_str()
        .or_else(|| v["channel"].as_str())
        .unwrap_or("Unknown author")
        .to_string();
    let duration_str = v["duration"]
        .as_f64()
        .map(format_duration)
        .unwrap_or_else(|| "--:--".into());
    let thumbnail = v["thumbnail"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            v["thumbnails"]
                .as_array()
                .and_then(|arr| arr.iter().rev().find_map(|t| t["url"].as_str()))
        })
        .unwrap_or("")
        .to_string();
    let webpage_url = v["webpage_url"]
        .as_str()
        .unwrap_or(fallback_url)
        .to_string();
    let extractor = v["extractor_key"].as_str().unwrap_or("Web").to_string();
    let description = v["description"]
        .as_str()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(1500).collect::<String>());

    let mut video_formats: Vec<VideoFormatOption> = Vec::new();
    let mut audio_tracks: Vec<AudioTrackOption> = Vec::new();

    if let Some(raw_formats) = v["formats"].as_array() {
        for f in raw_formats.iter().rev() {
            let vcodec = f["vcodec"].as_str().unwrap_or("none");
            let acodec = f["acodec"].as_str().unwrap_or("none");
            let height = f["height"].as_u64().unwrap_or(0);
            let ext = f["ext"].as_str().unwrap_or("mp4").to_string();
            let fid = f["format_id"].as_str().unwrap_or("").to_string();
            let protocol = f["protocol"].as_str().unwrap_or("");

            if fid.is_empty() || ext == "mhtml" || protocol == "mhtml" {
                continue;
            }

            let size_mb = f["filesize"]
                .as_f64()
                .or_else(|| f["filesize_approx"].as_f64())
                .map(|b| (b / 1_048_576.0 * 10.0).round() / 10.0);

            if vcodec != "none" && height >= 144 {
                let fps = f["fps"].as_f64().unwrap_or(30.0).round() as u64;
                let has_audio = acodec != "none";
                let dynamic_range = f["dynamic_range"].as_str().unwrap_or("SDR");
                let is_hdr = dynamic_range.to_uppercase().contains("HDR")
                    || f["format_note"].as_str().unwrap_or("").to_uppercase().contains("HDR");

                let codec_tag = if vcodec.starts_with("av01") {
                    "AV1"
                } else if vcodec.starts_with("vp9") || vcodec.starts_with("vp09") {
                    "VP9"
                } else if vcodec.starts_with("avc1") || vcodec.starts_with("h264") {
                    "H.264"
                } else {
                    vcodec.split('.').next().unwrap_or("")
                };

                let res_label = format!("{}P", height);
                let mode_tag = if has_audio { "Video + Audio" } else { "Only Video" };
                let label = format!(
                    "{}p {}fps {} ({}) • {}",
                    height,
                    fps,
                    codec_tag,
                    ext.to_uppercase(),
                    mode_tag
                );

                if !video_formats.iter().any(|existing| {
                    existing.resolution.as_deref() == Some(res_label.as_str())
                        && existing.fps == Some(fps)
                        && existing.vcodec.as_deref() == Some(codec_tag)
                        && existing.ext == ext
                        && existing.has_audio == has_audio
                        && existing.is_hdr == is_hdr
                }) {
                    let is_best = video_formats.is_empty();
                    video_formats.push(VideoFormatOption {
                        format_id: fid,
                        label,
                        ext,
                        filesize_mb: size_mb,
                        resolution: Some(res_label),
                        fps: Some(fps),
                        vcodec: if codec_tag.is_empty() { None } else { Some(codec_tag.to_string()) },
                        is_hdr,
                        is_best,
                        has_audio,
                    });
                }
            } else if vcodec == "none" && acodec != "none" {
                let abr = f["abr"].as_f64().or_else(|| f["tbr"].as_f64()).unwrap_or(128.0).round() as u64;
                let lang = f["language"].as_str().unwrap_or("orig").to_string();
                let lang_label = lang.to_uppercase();
                let codec_clean = if acodec.contains("opus") {
                    "opus".to_string()
                } else if acodec.contains("mp4a") {
                    "m4a".to_string()
                } else {
                    ext.clone()
                };

                if !audio_tracks.iter().any(|a| a.format_id == fid) {
                    audio_tracks.push(AudioTrackOption {
                        format_id: fid,
                        lang,
                        lang_label,
                        abr,
                        codec: codec_clean,
                        filesize_mb: size_mb,
                    });
                }
            }
        }
    }

    let formats = if video_formats.is_empty() {
        default_formats()
    } else {
        video_formats.extend(mp3_preset_formats());
        video_formats
    };

    let mut subs_map: BTreeMap<String, SubtitleOption> = BTreeMap::new();
    for field in ["subtitles", "automatic_captions"] {
        let is_auto = field == "automatic_captions";
        if let Some(obj) = v[field].as_object() {
            for (lang_code, entries) in obj {
                if lang_code == "live_chat" || subs_map.contains_key(lang_code) {
                    continue;
                }
                let name = entries
                    .as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|item| item["name"].as_str())
                    .unwrap_or(lang_code)
                    .to_string();
                subs_map.insert(
                    lang_code.clone(),
                    SubtitleOption {
                        lang: lang_code.clone(),
                        name,
                        ext: "srt".into(),
                        is_auto,
                    },
                );
            }
        }
    }
    let subtitles: Vec<SubtitleOption> = subs_map.into_values().collect();

    MediaItem {
        id,
        title,
        uploader,
        duration_str,
        thumbnail,
        webpage_url,
        extractor,
        description,
        formats,
        audio_tracks,
        subtitles,
    }
}

fn parse_playlist_entries(
    parsed: &Value,
    engine: &str,
    is_keyword_search: bool,
    orig_url: &str,
) -> Vec<MediaItem> {
    let mut list = Vec::new();
    let Some(entries) = parsed["entries"].as_array() else {
        return list;
    };
    for entry in entries {
        let vid = entry["id"].as_str().unwrap_or("").to_string();
        if vid.is_empty() {
            continue;
        }
        let title = entry["title"].as_str().unwrap_or("YouTube result").to_string();
        let uploader = entry["uploader"]
            .as_str()
            .or_else(|| entry["channel"].as_str())
            .or_else(|| parsed["uploader"].as_str())
            .unwrap_or("YouTube")
            .to_string();
        let duration_str = entry["duration"]
            .as_f64()
            .map(format_duration)
            .unwrap_or_else(|| "HD".into());
        let webpage_url = entry["url"]
            .as_str()
            .filter(|s| s.starts_with("http"))
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!(concat!("https://", "www.youtube", ".com/watch?v={}"), vid));
        let thumbnail = entry["thumbnail"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                entry["thumbnails"]
                    .as_array()
                    .and_then(|arr| arr.iter().rev().find_map(|t| t["url"].as_str()))
            })
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!(concat!("https://", "i.ytimg", ".com/vi/{}/hqdefault.jpg"), vid));

        list.push(MediaItem {
            id: vid,
            title,
            uploader,
            duration_str,
            thumbnail,
            webpage_url,
            extractor: if engine.starts_with("scsearch") {
                "SoundCloud Search".into()
            } else if is_keyword_search {
                "YouTube Search".into()
            } else if orig_url.contains("list=RD") || orig_url.contains("start_radio=1") {
                "YouTube Radio / Mix".into()
            } else {
                "YouTube Playlists".into()
            },
            description: entry["description"]
                .as_str()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(1500).collect()),
            formats: default_formats(),
            audio_tracks: Vec::new(),
            subtitles: Vec::new(),
        });
    }
    list
}
fn apply_cookie_and_fast_args(
    cmd: &mut Command,
    cookies_source: &Option<String>,
    cookies_file: &Option<String>,
) {
    cmd.arg("--no-check-certificates");
    let mut has_cookies = false;

    if let Some(c_src) = cookies_source {
        match c_src.as_str() {
            "chrome" | "firefox" | "edge" | "brave" | "opera" | "vivaldi" => {
                cmd.args(["--cookies-from-browser", c_src]);
                has_cookies = true;
            }
            "file" => {
                if let Some(c_file) = cookies_file {
                    let clean_path = c_file.trim();
                    if !clean_path.is_empty() && std::path::Path::new(clean_path).exists() {
                        cmd.args(["--cookies", clean_path]);
                        has_cookies = true;
                    }
                }
            }
            _ => {}
        }
    }

    if !has_cookies {
        cmd.args(["--extractor-args", "youtube:player_client=default,-web_safari"]);
    }
}

#[tauri::command]
pub async fn extract_media_info(
    app: AppHandle,
    query: String,
    mode: Option<String>,
    search_type: Option<String>,
    engine: Option<String>,
    cookies_source: Option<String>,
    cookies_file: Option<String>,
) -> Result<Vec<MediaItem>, String> {
    let t0 = Instant::now();
    let url = query.trim().to_string();
    if url.is_empty() {
        return Err("Enter a valid URL or search keywords.".into());
    }

    let mode = mode.or(search_type).unwrap_or_else(|| "auto".into());
    let engine = engine.unwrap_or_else(|| "ytsearch12".into());

    crate::push_log(&app, "INFO", "extractor", &format!("Query [{}]: {}", engine, url), true);

    let is_keyword_search = !url.starts_with("http://") && !url.starts_with("https://");

    if is_keyword_search {
        let custom_res = match engine.as_str() {
            "archive" => Some(crate::search_engines::search_internet_archive(&url, 40).await),
            "torrent" => Some(crate::search_engines::search_torrents(&url).await),
            "github" => Some(crate::search_engines::search_github_releases(&url).await),
            "podcast" => Some(crate::search_engines::search_podcasts_mp3(&url).await),
            _ => None,
        };
        if let Some(res) = custom_res {
            let ms = t0.elapsed().as_millis();
            match &res {
                Ok(items) => crate::push_log(&app, "INFO", &engine, &format!("Found {} results in {} ms", items.len(), ms), true),
                Err(e) => crate::push_log(&app, "ERROR", &engine, e, true),
            }
            return res;
        }
    }

    let is_playlist = is_keyword_search
        || mode == "playlist"
        || (mode == "auto"
            && (url.contains("list=")
                || url.contains("/playlist")
                || url.contains("/sets/")
                || url.contains("/album/")));

    if is_playlist {
        let target_query = if is_keyword_search {
            let count: usize = engine
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(12)
                .clamp(1, 200);

            if engine.starts_with("scsearch") {
                format!("scsearch{}:{}", count, url)
            } else {
                format!("ytsearch{}:{}", count, url)
            }
        } else {
            url.clone()
        };

        let pl_end = if target_query.contains("list=RD") || target_query.contains("start_radio=1") { 25 } else { 0 };

        // 1. Tentativo rapido (<100ms) via Python Worker persistente
        let app_py = app.clone();
        let tq_py = target_query.clone();
        let cs_py = cookies_source.clone();
        let cf_py = cookies_file.clone();
        if let Ok(Some(Ok(parsed))) = tauri::async_runtime::spawn_blocking(move || {
            crate::py_worker::query_ytdlp(&app_py, &tq_py, true, cs_py.as_deref(), cf_py.as_deref(), pl_end)
        })
        .await
        {
            let list = parse_playlist_entries(&parsed, &engine, is_keyword_search, &url);
            if !list.is_empty() {
                crate::push_log(&app, "INFO", "py-worker", &format!("Fast search returned {} items in {} ms", list.len(), t0.elapsed().as_millis()), true);
                return Ok(list);
            }
        }

        // 2. Fallback classico tramite yt-dlp.exe
        let ytdlp = get_ytdlp_path(&app)?;
        let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let c_src_pl = cookies_source.clone();
        let c_file_pl = cookies_file.clone();

        let output = tauri::async_runtime::spawn_blocking(move || {
            let current_path = std::env::var("PATH").unwrap_or_default();
            let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

            let mut cmd = Command::new(&ytdlp);
            cmd.env("PATH", new_path);
            cmd.env("PYTHONIOENCODING", "utf-8");
            cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
            apply_cookie_and_fast_args(&mut cmd, &c_src_pl, &c_file_pl);
            if pl_end > 0 { cmd.args(["--playlist-end", "25"]); }
            cmd.args(["--encoding", "utf-8", "--flat-playlist", "--dump-single-json", "--no-warnings", &target_query]);
            #[cfg(windows)]
            cmd.creation_flags(0x08000000);
            cmd.output()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("yt-dlp startup error: {}", e))?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Ok(parsed) = serde_json::from_str::<Value>(&stdout) {
                let list = parse_playlist_entries(&parsed, &engine, is_keyword_search, &url);
                if !list.is_empty() {
                    crate::push_log(&app, "INFO", "extractor", &format!("Playlist/Search returned {} items in {} ms", list.len(), t0.elapsed().as_millis()), true);
                    return Ok(list);
                }
            }
        }
    }
    // Singolo video: 1. Tentativo rapido (<100ms) via Python Worker persistente
    let app_py = app.clone();
    let url_py = url.clone();
    let cs_py = cookies_source.clone();
    let cf_py = cookies_file.clone();
    if let Ok(Some(py_res)) = tauri::async_runtime::spawn_blocking(move || {
        crate::py_worker::query_ytdlp(&app_py, &url_py, false, cs_py.as_deref(), cf_py.as_deref(), 0)
    })
    .await
    {
        if let Ok(parsed) = py_res {
            let mut item = parse_single_entry(&parsed, &url);
            if item.thumbnail.is_empty() && item.webpage_url.starts_with("http") {
                if let Some(og) = fetch_og_image(&item.webpage_url).await {
                    item.thumbnail = og;
                }
            }
            crate::push_log(
                &app,
                "INFO",
                "py-worker",
                &format!("Fast extracted '{}' ({} formats) in {} ms", item.title, item.formats.len(), t0.elapsed().as_millis()),
                true,
            );
            return Ok(vec![item]);
        }
    }

    // 2. Fallback classico tramite yt-dlp.exe
    let ytdlp = get_ytdlp_path(&app)?;
    let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let target_url = url.clone();

    let output = tauri::async_runtime::spawn_blocking(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let deno_path = bin_dir.join("deno.exe");
        if deno_path.exists() {
            cmd.args(["--js-runtimes", &format!("deno:{}", deno_path.to_string_lossy())]);
        }

        apply_cookie_and_fast_args(&mut cmd, &cookies_source, &cookies_file);

        cmd.args([
            "--encoding",
            "utf-8",
            "--no-playlist",
            "--dump-single-json",
            "--no-warnings",
            &target_url,
        ]);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp startup error: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let final_err = if err.is_empty() {
            "Unable to extract media from this URL.".into()
        } else {
            err
        };
        crate::push_log(&app, "ERROR", "extractor", &final_err, true);
        return Err(final_err);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value =
        serde_json::from_str(&stdout).map_err(|e| format!("Invalid JSON metadata: {}", e))?;

    let mut item = parse_single_entry(&parsed, &url);
    if item.thumbnail.is_empty() && item.webpage_url.starts_with("http") {
        if let Some(og) = fetch_og_image(&item.webpage_url).await {
            item.thumbnail = og;
        }
    }

    crate::push_log(
        &app,
        "INFO",
        "extractor",
        &format!("Extracted '{}' ({} formats) in {} ms", item.title, item.formats.len(), t0.elapsed().as_millis()),
        true,
    );

    Ok(vec![item])
}

#[tauri::command]
pub async fn fetch_video_formats(app: AppHandle, url: String) -> Result<Vec<VideoFormatOption>, String> {
    let app_py = app.clone();
    let url_py = url.clone();
    if let Ok(Some(Ok(parsed))) = tauri::async_runtime::spawn_blocking(move || {
        crate::py_worker::query_ytdlp(&app_py, &url_py, false, None, None, 0)
    })
    .await
    {
        let item = parse_single_entry(&parsed, &url);
        return Ok(item.formats);
    }

    let ytdlp = get_ytdlp_path(&app)?;
    let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let target_url = url.clone();

    let output = tauri::async_runtime::spawn_blocking(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd.args(["--no-playlist", "--no-check-certificates", "--extractor-args", "youtube:player_client=default,-web_safari", "--dump-single-json", "--no-warnings", &target_url]);
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp error: {}", e))?;

    if !output.status.success() {
        return Ok(default_formats());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Ok(parsed) = serde_json::from_str::<Value>(&stdout) {
        let item = parse_single_entry(&parsed, &url);
        return Ok(item.formats);
    }

    Ok(default_formats())
}

#[tauri::command]
pub async fn fetch_video_description(app: AppHandle, url: String) -> Result<String, String> {
    let ytdlp = get_ytdlp_path(&app)?;
    let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();

    let output = tauri::async_runtime::spawn_blocking(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd.args(["--encoding", "utf-8", "--get-description", "--no-check-certificates", "--extractor-args", "youtube:player_client=default,-web_safari", "--no-warnings", "--no-playlist", &url]);
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp error: {}", e))?;

    let desc = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if desc.is_empty() { Ok("No description available for this video.".into()) } else { Ok(desc.chars().take(1500).collect()) }
}

#[tauri::command]
pub async fn get_ytdlp_help(app: AppHandle) -> Result<String, String> {
    let ytdlp = get_ytdlp_path(&app)?;
    let output = tauri::async_runtime::spawn_blocking(move || {
        let mut cmd = Command::new(&ytdlp);
        cmd.arg("--help");
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp error: {}", e))?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
