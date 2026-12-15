use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use tauri::{AppHandle, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Serialize, Deserialize, Clone)]
pub struct VideoFormatOption {
    pub format_id: String,
    pub label: String,
    pub ext: String,
    pub filesize_mb: Option<f64>,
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
    .map_err(|e| format!("Error running yt-dlp: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if stdout.trim().is_empty() {
        return Ok(String::from_utf8_lossy(&output.stderr).to_string());
    }
    Ok(stdout)
}


fn get_ytdlp_path(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let ytdlp = base.join("bin").join("yt-dlp.exe");
    if !ytdlp.exists() {
        return Err("yt-dlp.exe not found. Install it from the Tools tab..".into());
    }
    Ok(ytdlp)
}

fn format_duration(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

fn extract_youtube_id(url: &str) -> Option<String> {
    if let Some(pos) = url.find("youtu.be/") {
        let rest = &url[pos + 9..];
        let id: String = rest
            .chars()
            .take_while(|c| *c != '?' && *c != '&' && *c != '/')
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    if let Some(pos) = url.find("v=") {
        let rest = &url[pos + 2..];
        let id: String = rest
            .chars()
            .take_while(|c| *c != '&' && *c != '#')
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    if let Some(pos) = url.find("/shorts/") {
        let rest = &url[pos + 8..];
        let id: String = rest
            .chars()
            .take_while(|c| *c != '?' && *c != '&' && *c != '/')
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    None
}

fn default_formats() -> Vec<VideoFormatOption> {
    vec![
        VideoFormatOption {
            format_id: "bestvideo+bestaudio/best".into(),
            label: "Best Quality (Video-Audio)".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=1080]+bestaudio/best[height<=1080]".into(),
            label: "1080p Full HD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=720]+bestaudio/best[height<=720]".into(),
            label: "720p HD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=480]+bestaudio/best[height<=480]".into(),
            label: "480p SD".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=360]+bestaudio/best[height<=360]".into(),
            label: "360p".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=240]+bestaudio/best[height<=240]".into(),
            label: "240p".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestvideo[height<=144]+bestaudio/best[height<=144]".into(),
            label: "144p".into(),
            ext: "mp4".into(),
            filesize_mb: None,
        },
        VideoFormatOption {
            format_id: "bestaudio/best".into(),
            label: "Only Audio (M4A / MP3)".into(),
            ext: "m4a".into(),
            filesize_mb: None,
        },
    ]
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
    let thumbnail = v["thumbnail"].as_str().unwrap_or("").to_string();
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

    let mut formats = default_formats();

    if let Some(raw_formats) = v["formats"].as_array() {
        for f in raw_formats.iter().rev() {
            let vcodec = f["vcodec"].as_str().unwrap_or("none");
            let acodec = f["acodec"].as_str().unwrap_or("none");
            let height = f["height"].as_u64().unwrap_or(0);
            let ext = f["ext"].as_str().unwrap_or("mp4").to_string();
            let fid = f["format_id"].as_str().unwrap_or("").to_string();

            if vcodec != "none" && height >= 144 && !fid.is_empty() {
                let fps = f["fps"].as_f64().unwrap_or(30.0).round() as u64;
                let size_mb = f["filesize"]
                    .as_f64()
                    .or_else(|| f["filesize_approx"].as_f64())
                    .map(|b| (b / 1_048_576.0 * 10.0).round() / 10.0);

                let label = if acodec == "none" {
                    format!(
                        "{}p{} ({}) + Audio",
                        height,
                        if fps > 30 { format!(" {}fps", fps) } else { "".into() },
                        ext.to_uppercase()
                    )
                } else {
                    format!("{}p ({})", height, ext.to_uppercase())
                };

                let full_fid = if acodec == "none" {
                    format!("{}+bestaudio", fid)
                } else {
                    fid
                };

                if !formats.iter().any(|existing| existing.label == label) {
                    formats.push(VideoFormatOption {
                        format_id: full_fid,
                        label,
                        ext,
                        filesize_mb: size_mb,
                    });
                }
            }
        }
    }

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
    }
}

#[tauri::command]
pub async fn extract_media_info(
    app: AppHandle,
    query: String,
	search_engine: Option<String>,
) -> Result<Vec<MediaItem>, String> {
    let url = query.trim().to_string();
    if url.is_empty() {
        return Err("Paste a video link or enter keywords.".into());
    }


    let is_keyword_search = !url.starts_with("http://") && !url.starts_with("https://");
    let is_playlist = is_keyword_search || url.contains("list=");

    let engine = search_engine.unwrap_or_else(|| "ytsearch12".into());
    let watch_base = format!("{}://{}.{}.{}/watch?v=", "https", "www", "youtube", "com");
    let oembed_base = format!("{}://{}.{}.{}/oembed?url=", "https", "www", "youtube", "com");
    let thumb_base = format!("{}://{}.{}.{}/vi/", "https", "i", "ytimg", "com");

    // 1A. Video singolo YouTube istantaneo tramite oEmbed (solo per URL diretti)
    if !is_playlist {
        if let Some(video_id) = extract_youtube_id(&url) {
            let clean_yt_url = format!("{}{}", watch_base, video_id);
            let oembed_url = format!("{}{}&format=json", oembed_base, clean_yt_url);
            let fallback_thumb = format!("{}{}/hqdefault.jpg", thumb_base, video_id);

            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(4))
                .build()
                .map_err(|e| e.to_string())?;

            if let Ok(res) = client.get(&oembed_url).send().await {
                if res.status().is_success() {
                    if let Ok(json) = res.json::<Value>().await {
                        let title = json["title"].as_str().unwrap_or("YouTube Video").to_string();
                        let uploader = json["author_name"].as_str().unwrap_or("YouTube").to_string();
                        let thumbnail = json["thumbnail_url"]
                            .as_str()
                            .unwrap_or(&fallback_thumb)
                            .to_string();

                        return Ok(vec![MediaItem {
                            id: video_id,
                            title,
                            uploader,
                            duration_str: "HD".into(),
                            thumbnail,
                            webpage_url: clean_yt_url,
                            extractor: "YouTube".into(),
                            formats: default_formats(),
							description: None,
                        }]);
                    }
                }
            }
        }
    }

    // 1B. Estrazione Playlist oppure Ricerca per Parole Chiave su YouTube (ytsearch12:)
    if is_playlist {
        let ytdlp = get_ytdlp_path(&app)?;
        let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let target_query = if is_keyword_search {
            let safe_prefix = match engine.as_str() {
                "ytsearch25" => "ytsearch25",
                "ytsearch50" => "ytsearch50",
                "ytsearch100" => "ytsearch100",
                _ => "ytsearch12",
            };
            format!("{}:{}", safe_prefix, url)
        } else {
            url.clone()
        };

        let output = tauri::async_runtime::spawn_blocking(move || {
            let current_path = std::env::var("PATH").unwrap_or_default();
            let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

            let mut cmd = Command::new(&ytdlp);
            cmd.env("PATH", new_path);
            cmd.stdin(Stdio::null());
            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());

            if target_query.contains("list=RD") || target_query.contains("start_radio=1") {
                cmd.args(["--playlist-end", "25"]);
            }

            cmd.args([
                "--flat-playlist",
                "--dump-single-json",
                "--no-warnings",
                &target_query,
            ]);

            #[cfg(windows)]
            cmd.creation_flags(0x08000000);

            cmd.output()
        })

        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("yt-dlp startup error: {}", e))?;

        if !output.status.success() {
            return Err("No results found for the search.".into());
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed: Value = serde_json::from_str(&stdout)
            .map_err(|e| format!("Invalid JSON results: {}", e))?;

        if let Some(entries) = parsed["entries"].as_array() {
            let mut list = Vec::new();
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
                    .unwrap_or_else(|| format!("{}{}", watch_base, vid));
                let thumbnail = format!("{}{}/hqdefault.jpg", thumb_base, vid);

                list.push(MediaItem {
                    id: vid,
                    title,
                    uploader,
                    duration_str,
                    thumbnail,
                    webpage_url,
                    extractor: if is_keyword_search {
                        "YouTube Search".into()
                    } else if url.contains("list=RD") || url.contains("start_radio=1") {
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
                });

            }
            if !list.is_empty() {
                return Ok(list);
            }
        }
    }


    if is_playlist {
        let ytdlp = get_ytdlp_path(&app)?;
        let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let url_clone = url.clone();

        let output = tauri::async_runtime::spawn_blocking(move || {
            let current_path = std::env::var("PATH").unwrap_or_default();
            let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

            let mut cmd = Command::new(&ytdlp);
            cmd.env("PATH", new_path);
            cmd.stdin(Stdio::null());
            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());
            cmd.args([
                "--flat-playlist",
                "--dump-single-json",
                "--no-warnings",
                &url_clone,
            ]);

            #[cfg(windows)]
            cmd.creation_flags(0x08000000);

            cmd.output()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("yt-dlp startup error: {}", e))?;

        if !output.status.success() {
            let msg = if is_keyword_search {
                format!("No results found for \"{}\".", url)
            } else {
                format!("Unable to extract the playlist: {}", url)
            };
            return Err(msg);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed: Value = serde_json::from_str(&stdout)
            .map_err(|e| format!("Invalid JSON playlist: {}", e))?;

        if let Some(entries) = parsed["entries"].as_array() {
            let mut list = Vec::new();
            for entry in entries {
                let vid = entry["id"].as_str().unwrap_or("").to_string();
                if vid.is_empty() {
                    continue;
                }
                let title = entry["title"].as_str().unwrap_or("Video Playlists").to_string();
                let uploader = entry["uploader"]
                    .as_str()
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
                    .unwrap_or_else(|| format!("{}{}", watch_base, vid));
                let thumbnail = format!("{}{}/hqdefault.jpg", thumb_base, vid);

                list.push(MediaItem {
                    id: vid,
                    title,
                    uploader,
                    duration_str,
                    thumbnail,
					description: None,
                    webpage_url,
                    extractor: "YouTube Playlists".into(),
                    formats: default_formats(),
                });
            }
            if !list.is_empty() {
                return Ok(list);
            }
        }
    }
	
    let ytdlp = get_ytdlp_path(&app)?;
    let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let url_clone = url.clone();

    let output = tauri::async_runtime::spawn_blocking(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.args([
            "--dump-single-json",
            "--no-warnings",
            "--no-playlist",
            "--skip-download",
            "--no-check-formats",
            &url_clone,
        ]);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp startup error: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let err_msg = stderr
            .lines()
            .filter(|l| l.contains("ERROR:"))
            .last()
            .or_else(|| stderr.lines().last())
            .unwrap_or("Unable to extract the video.");
        return Err(err_msg.to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("Invalid JSON response: {}", e))?;

    Ok(vec![parse_single_entry(&parsed, &url)])
}

#[tauri::command]
pub async fn fetch_video_formats(
    app: AppHandle,
    url: String,
) -> Result<Vec<VideoFormatOption>, String> {
    let ytdlp = get_ytdlp_path(&app)?;
    let bin_dir = ytdlp.parent().map(|p| p.to_path_buf()).unwrap_or_default();

    let output = tauri::async_runtime::spawn_blocking(move || {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{};{}", bin_dir.to_string_lossy(), current_path);

        let mut cmd = Command::new(&ytdlp);
        cmd.env("PATH", new_path);
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.args([
            "--dump-single-json",
            "--no-warnings",
            "--no-playlist",
            "--skip-download",
            "--no-check-formats",
            "--extractor-args",
            "youtube:player_client=android",
            &url,
        ]);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;

    if !output.status.success() {
        return Err("Unable to read the detailed formats".into());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value = serde_json::from_str(&stdout).map_err(|e| e.to_string())?;
    let item = parse_single_entry(&parsed, "");
    Ok(item.formats)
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
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.args([
            "--encoding",
            "utf-8",
            "--get-description",
            "--no-warnings",
            "--no-playlist",
            &url,
        ]);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        cmd.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("yt-dlp error: {}", e))?;

    let desc = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if desc.is_empty() {
        Ok("No description available for this video.".into())
    } else {
        Ok(desc.chars().take(1500).collect())
    }
}

