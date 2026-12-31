use serde::Serialize;
use std::process::Command;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Serialize, Clone)]
pub struct StreamVariant {
    pub label: String,
    pub url: String,
}

#[derive(Serialize, Clone)]
pub struct SniffedStreamPayload {
    pub url: String,
    pub stream_type: String,
    pub referer: String,
    pub title: String,
    pub thumbnail: String,
    pub is_master: bool,
    pub variants: Vec<StreamVariant>,
}

fn encode_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((data.len() + 2) / 3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((triple >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(triple & 0x3F) as usize] as char } else { '=' });
    }
    out
}

fn resolve_ffmpeg(app: &AppHandle) -> std::path::PathBuf {
    let bin_name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p1 = dir.join("bin").join(bin_name);
            if p1.exists() { return p1; }
            let p2 = dir.join(bin_name);
            if p2.exists() { return p2; }
        }
    }
    if let Ok(local_dir) = app.path().app_local_data_dir() {
        let p3 = local_dir.join("bin").join(bin_name);
        if p3.exists() { return p3; }
    }
    std::path::PathBuf::from(bin_name)
}

async fn extract_frame_ffmpeg(app: &AppHandle, stream_url: &str, referer: &str) -> Option<String> {
    let ffmpeg = resolve_ffmpeg(app);
    let url_owned = stream_url.to_string();
    let ref_owned = referer.to_string();

    let task = tauri::async_runtime::spawn_blocking(move || {
        let mut cmd = Command::new(&ffmpeg);
        let mut headers = String::from("User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36\r\n");
        if !ref_owned.is_empty() {
            headers.push_str(&format!("Referer: {}\r\n", ref_owned));
        }

        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-headers",
            &headers,
            "-ss",
            "00:00:01",
            "-i",
            &url_owned,
            "-frames:v",
            "1",
            "-vf",
            "scale=320:-1",
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "-",
        ]);

        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        let out = cmd.output().ok()?;
        if !out.status.success() || out.stdout.is_empty() {
            return None;
        }

        Some(format!("data:image/jpeg;base64,{}", encode_base64(&out.stdout)))
    });

    // Timeout lato Rust (6 secondi): non blocca l'app e lascia funzionare FFmpeg normalmente
    match tokio::time::timeout(std::time::Duration::from_secs(6), task).await {
        Ok(Ok(res)) => res,
        _ => None,
    }
}


async fn inspect_hls(url: &str, referer: &str) -> Option<(bool, Vec<StreamVariant>)> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;

    let mut req = client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36");
    if !referer.is_empty() {
        req = req.header("Referer", referer);
    }

    let body = req.send().await.ok()?.text().await.ok()?;
    if !body.contains("#EXTM3U") {
        return None;
    }

    let base_url = tauri::Url::parse(url).ok()?;
    let mut variants = Vec::new();
    let lines: Vec<&str> = body.lines().map(|l| l.trim()).collect();

    for i in 0..lines.len() {
        if lines[i].starts_with("#EXT-X-STREAM-INF:") {
            let info = lines[i];
            let mut label = "Stream".to_string();

            if let Some(res_part) = info.split("RESOLUTION=").nth(1) {
                let res = res_part.split(',').next().unwrap_or("");
                if let Some(height) = res.split('x').nth(1) {
                    label = format!("{}p", height);
                }
            } else if let Some(bw_part) = info.split("BANDWIDTH=").nth(1) {
                let bw: u64 = bw_part.split(',').next().unwrap_or("0").parse().unwrap_or(0);
                if bw > 0 {
                    label = format!("{} kbps", bw / 1000);
                }
            }

            if let Some(next_uri) = lines.iter().skip(i + 1).find(|l| !l.is_empty() && !l.starts_with('#')) {
                if let Ok(resolved) = base_url.join(next_uri) {
                    variants.push(StreamVariant {
                        label,
                        url: resolved.to_string(),
                    });
                }
            }
        }
    }
    if !variants.is_empty() {
        variants.sort_by(|a, b| {
            let num_a: u32 = a.label.trim_end_matches('p').parse().unwrap_or(0);
            let num_b: u32 = b.label.trim_end_matches('p').parse().unwrap_or(0);
            num_b.cmp(&num_a)
        });
        variants.dedup_by(|a, b| a.url == b.url);
        return Some((true, variants));
    }

    if body.contains("#EXTINF:") {
        return Some((false, vec![]));
    }

    None
}

fn clean_stream_title(raw_title: &str, referer: &str) -> String {
    let trimmed = raw_title.trim();
    if !trimmed.is_empty()
        && !trimmed.starts_with("DVM_SNIFF:")
        && trimmed != "Sniffer Background"
        && trimmed != "about:blank"
    {
        return trimmed.to_string();
    }

    if let Ok(parsed) = tauri::Url::parse(referer) {
        if let Some(host) = parsed.host_str() {
            return format!("Video - {}", host.trim_start_matches("www."));
        }
    }

    "Stream Web".to_string()
}

#[tauri::command]
pub fn report_sniffed_stream(
    _app: AppHandle,
    _url: String,
    _stream_type: String,
    _referer: String,
    _title: String,
) {
}
#[tauri::command]
pub async fn start_web_sniffer(app: AppHandle, target_url: String) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("sniffer-win") {
        let _ = existing.eval("window.location.replace('about:blank');");
        let _ = existing.destroy();
    }

    let parsed = tauri::Url::parse(&target_url)
        .map_err(|_| "Invalid URL. Please enter a complete address. (ex. https://...)".to_string())?;

    crate::push_log(&app, "INFO", "sniffer", &format!("Web sniffer started on: {}", parsed), true);

    let init_script = r#"
(function() {
  if (window.__dvmSnifferInstalled) return;
  window.__dvmSnifferInstalled = true;
  const seen = new Set();
  const queue = [];

  function findBestTitle() {
    try {
      const docs = [document];
      try {
        if (window.top && window.top.document && window.top.document !== document) {
          docs.unshift(window.top.document);
        }
      } catch {}

      for (const d of docs) {
        const meta = d.querySelector('meta[property="og:title"], meta[name="og:title"], meta[name="twitter:title"], meta[property="twitter:title"]');
        const metaText = meta && meta.getAttribute('content');
        if (metaText && metaText.trim() && !metaText.startsWith('DVM_SNIFF:')) {
          return metaText.trim();
        }
        if (d.title && d.title.trim() && !d.title.startsWith('DVM_SNIFF:') && d.title !== 'Sniffer Background') {
          return d.title.trim();
        }
      }
    } catch {}
    return '';
  }

  function findThumbnail() {
    try {
      const vids = document.querySelectorAll('video');
      for (const v of vids) {
        if (v.poster) return new URL(v.poster, window.location.href).href;
      }
      const docs = [document];
      try { if (window.top && window.top.document && window.top.document !== document) docs.push(window.top.document); } catch {}
      for (const d of docs) {
        const meta = d.querySelector('meta[property="og:image"], meta[name="og:image"], meta[name="twitter:image"], meta[property="twitter:image"], link[rel="image_src"]');
        const content = meta && (meta.getAttribute('content') || meta.getAttribute('href'));
        if (content) return new URL(content, d.location.href).href;
      }
    } catch {}
    return '';
  }

  function classify(u) {
    if (!u || typeof u !== 'string') return null;
    const low = u.toLowerCase();
    if (low.startsWith('blob:') || low.startsWith('data:')) return null;
    const ignore = ['.ts', '.m4s', '.vtt', '.srt', '.jpg', '.png', 'analytics', 'doubleclick', 'ads', 'vast', 'preview', 'thumb', 'ping'];
    if (ignore.some(k => low.includes(k))) return null;
    if (low.includes('.m3u8')) return 'HLS';
    if (low.includes('.mpd')) return 'DASH';
    if (low.includes('.mp4') && !low.includes('.mp4.js')) return 'MP4';
    if (low.includes('.webm')) return 'WebM';
    return null;
  }

  function enqueue(rawUrl) {
    try {
      if (queue.length > 40) return;
      const absUrl = new URL(rawUrl, window.location.href).href;
      if (seen.has(absUrl)) return;
      const kind = classify(absUrl);
      if (!kind) return;
      seen.add(absUrl);

      const pageTitle = findBestTitle();
      const thumb = findThumbnail();
      let ref = window.location.href;
      try { if (window.top && window.top.location.href) ref = window.top.location.href; } catch {}

      queue.push(JSON.stringify({ u: absUrl, k: kind, r: ref, t: pageTitle, img: thumb }));
    } catch {}
  }

  setInterval(() => {
    if (queue.length > 0) {
      const next = queue.shift();
      try {
        if (window.top && window.top.document) window.top.document.title = 'DVM_SNIFF:' + next;
        else document.title = 'DVM_SNIFF:' + next;
      } catch { document.title = 'DVM_SNIFF:' + next; }
    }
  }, 250);

  const origFetch = window.fetch;
  window.fetch = function(...args) {
    try {
      const req = args[0];
      const u = typeof req === 'string' ? req : (req && req.url);
      if (u) enqueue(u);
    } catch {}
    return origFetch.apply(this, args);
  };

  const origOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {
    try { if (url) enqueue(url); } catch {}
    return origOpen.apply(this, arguments);
  };

  try {
    const obs = new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) { if (entry && entry.name) enqueue(entry.name); }
    });
    obs.observe({ entryTypes: ['resource'] });
  } catch {}

  function scan() {
    document.querySelectorAll('video').forEach(v => {
      try {
        v.muted = true;
        if (v.paused) v.play().catch(() => {});
        if (v.src) enqueue(v.src);
        if (v.currentSrc) enqueue(v.currentSrc);
      } catch {}
    });
    document.querySelectorAll('source').forEach(s => { if (s.src) enqueue(s.src); });
  }
  setInterval(scan, 1200);
})();
"#;

    let app_title = app.clone();
    WebviewWindowBuilder::new(&app, "sniffer-win", WebviewUrl::External(parsed))
        .title("Sniffer Background")
        .inner_size(1280.0, 800.0)
        .visible(false)
        .initialization_script_for_all_frames(init_script)
        .on_document_title_changed(move |_win, new_title| {
            if let Some(json_str) = new_title.strip_prefix("DVM_SNIFF:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
                    let url = v["u"].as_str().unwrap_or("").to_string();
                    let stream_type = v["k"].as_str().unwrap_or("Stream").to_string();
                    let referer = v["r"].as_str().unwrap_or("").to_string();
                    let raw_title = v["t"].as_str().unwrap_or("");
                    let title = clean_stream_title(raw_title, &referer);
                    let page_thumb = v["img"].as_str().unwrap_or("").to_string();
                    if url.is_empty() { return; }

                    let app_clone = app_title.clone();
                    tauri::async_runtime::spawn(async move {
                        if stream_type == "HLS" {
                            if let Some((is_master, variants)) = inspect_hls(&url, &referer).await {
                                let probe_url = variants.first().map(|v| v.url.as_str()).unwrap_or(&url);
                                let thumb = if !page_thumb.is_empty() { page_thumb } else { extract_frame_ffmpeg(&app_clone, probe_url, &referer).await.unwrap_or_default() };
                                let final_type = if is_master { "HLS Master" } else { "Single HLS" };
                                crate::push_log(&app_clone, "INFO", "sniffer", &format!("Captured {} ({} variants): {}", final_type, variants.len(), url), true);
                                let _ = app_clone.emit("sniffed-stream", SniffedStreamPayload { url, stream_type: final_type.into(), referer, title, thumbnail: thumb, is_master, variants });
                            }
                        } else {
                            let thumb = if !page_thumb.is_empty() { page_thumb } else { extract_frame_ffmpeg(&app_clone, &url, &referer).await.unwrap_or_default() };
                            crate::push_log(&app_clone, "INFO", "sniffer", &format!("Captured {}: {}", stream_type, url), true);
                            let _ = app_clone.emit("sniffed-stream", SniffedStreamPayload { url, stream_type, referer, title, thumbnail: thumb, is_master: false, variants: vec![] });
                        }
                    });
                }
            }
        })
        .build()
        .map_err(|e| {
            crate::push_log(&app, "ERROR", "sniffer", &format!("Sniffer startup error: {}", e), true);
            format!("Sniffer startup error: {}", e)
        })?;

    Ok(())
}

#[tauri::command]
pub fn stop_web_sniffer(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("sniffer-win") {
        let _ = win.eval("window.location.replace('about:blank');");
        let _ = win.destroy();
        crate::push_log(&app, "INFO", "sniffer", "Web sniffer stopped", true);
    }
    Ok(())
}
