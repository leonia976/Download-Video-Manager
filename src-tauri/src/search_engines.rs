use crate::extractor::{MediaItem, VideoFormatOption};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::UdpSocket;
use tokio::sync::OnceCell;
use tokio::time::timeout;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, RwLock};
use std::io::{BufRead, BufReader};

const DEFAULT_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.demonoid.ch:6969/announce",
    "udp://open.demonii.com:1337/announce",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://tracker2.dler.org:80/announce",
    "udp://tracker1.myporn.club:9337/announce",
    "udp://tracker.srv00.com:6969/announce",
    "udp://tracker.qu.ax:6969/announce",
    "udp://tracker.bittor.pw:1337/announce",
    "udp://tracker.0x7c0.com:6969/announce",
    "udp://tracker-udp.gbitt.info:80/announce",
    "udp://t.overflow.biz:6969/announce",
    "udp://run.publictracker.xyz:6969/announce",
    "udp://retracker01-msk-virt.corbina.net:80/announce",
    "udp://p4p.arenabg.com:1337/announce",
    "udp://opentracker.io:6969/announce",
    "udp://open.dstud.io:6969/announce",
    "udp://wepzone.net:6969/announce",
    "udp://public.popcorn-tracker.org:6969/announce",
    "udp://tracker.dler.org:6969/announce",
    concat!("udp://exodus.", "desync", ".com:6969/announce"),
];

pub fn get_trackers() -> &'static [&'static str] {
    static TRACKERS_CACHE: OnceLock<&'static [&'static str]> = OnceLock::new();

    TRACKERS_CACHE.get_or_init(|| {
        // 1. Cerca trackers.txt accanto all'eseguibile (.exe)
        // 2. In dev (cargo / tauri dev), cerca in src-tauri/trackers.txt o nella root
        let candidates = [
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("trackers.txt"))),
            Some("trackers.txt".into()),
            Some("../trackers.txt".into()),
        ];

        for candidate in candidates.into_iter().flatten() {
            if let Ok(content) = fs::read_to_string(candidate) {
                let list: Vec<&'static str> = content
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .map(|l| {
                        let full = if l.contains("://") {
                            l.to_string()
                        } else {
                            format!("udp://{l}")
                        };
                        Box::leak(full.into_boxed_str()) as &'static str
                    })
                    .collect();

                if !list.is_empty() {
                    return Box::leak(list.into_boxed_slice());
                }
            }
        }

        DEFAULT_TRACKERS
    })
}

static ACTIVE_TRACKERS: OnceCell<Vec<&'static str>> = OnceCell::const_new();


const P2P_BADGE_SVG: &str = concat!(
    "data:image/svg+xml;utf8,<svg xmlns='http://",
    "www.w3.org",
    "/2000/svg' width='320' height='180' viewBox='0 0 320 180'>",
    "<rect width='320' height='180' fill='%23161b22'/>",
    "<circle cx='160' cy='76' r='28' fill='%2300aeec' fill-opacity='0.18'/>",
    "<text x='160' y='83' font-family='sans-serif' font-size='20' font-weight='bold' fill='%2300aeec' text-anchor='middle'>P2P</text>",
    "<text x='160' y='132' font-family='sans-serif' font-size='13' fill='%238b949e' text-anchor='middle'>MAGNET TORRENT</text>",
    "</svg>"
);

fn extract_addr(url: &str) -> Option<&str> {
    url.strip_prefix("udp://")?.split('/').next()
}

async fn check_tracker(url: &str, timeout_duration: Duration) -> bool {
    let Some(addr) = extract_addr(url) else {
        return false;
    };

    timeout(timeout_duration, async {
        let socket = UdpSocket::bind("0.0.0.0:0").await.ok()?;
        socket.connect(addr).await.ok()?;

        let tx_id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0x12345678);

        let mut req = [0u8; 16];
        req[0..8].copy_from_slice(&0x41727101980u64.to_be_bytes());
        req[8..12].copy_from_slice(&0u32.to_be_bytes());
        req[12..16].copy_from_slice(&tx_id.to_be_bytes());

        socket.send(&req).await.ok()?;

        let mut buf = [0u8; 16];
        let len = socket.recv(&mut buf).await.ok()?;

        if len >= 16 && buf[0..4] == 0u32.to_be_bytes() && buf[4..8] == req[12..16] {
            Some(())
        } else {
            None
        }
    })
    .await
    .ok()
    .flatten()
    .is_some()
}

async fn get_active_trackers() -> &'static [&'static str] {
    ACTIVE_TRACKERS
        .get_or_init(|| async {
            let trackers = get_trackers();
            let wait_time = Duration::from_secs(2);
            let mut set = tokio::task::JoinSet::new();

            for &tr in trackers {
                set.spawn(async move { (tr, check_tracker(tr, wait_time).await) });
            }

            let mut online = Vec::new();
            while let Some(res) = set.join_next().await {
                if let Ok((tr, true)) = res {
                    online.push(tr);
                }
            }

            if online.is_empty() {
                trackers.to_vec()
            } else {
                online
            }
        })
        .await
}


async fn build_magnet(info_hash: &str, name: &str) -> String {
    let encoded_name = urlencoding_simple(name);
    let mut magnet = format!("magnet:?xt=urn:btih:{}&dn={}", info_hash, encoded_name);
    for tr in get_active_trackers().await {
        magnet.push_str("&tr=");
        magnet.push_str(&urlencoding_simple(tr));

    }
    magnet
}

fn urlencoding_simple(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn format_bytes_label(bytes: u64) -> (String, Option<f64>) {
    let mb = (bytes as f64 / 1_048_576.0 * 10.0).round() / 10.0;
    if bytes >= 1_073_741_824 {
        let gb = bytes as f64 / 1_073_741_824.0;
        (format!("{:.2} GB", gb), Some(mb))
    } else {
        (format!("{:.1} MB", mb), Some(mb))
    }
}



pub async fn search_internet_archive(query: &str, limit: usize) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;
    let rows = limit.clamp(1, 50).to_string();
    let base_url = concat!("https://", "archive.org", "/advancedsearch.php");

    let resp = client
        .get(base_url)
        .query(&[
            ("q", query),
            ("fl[]", "identifier"),
            ("fl[]", "title"),
            ("fl[]", "creator"),
            ("fl[]", "mediatype"),
            ("fl[]", "item_size"),
            ("rows", rows.as_str()),
            ("page", "1"),
            ("output", "json"),
        ])
        .send()
        .await
        .map_err(|e| format!("Archive.org request failed: {}", e))?;

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid Archive.org JSON: {}", e))?;

    let docs = json["response"]["docs"]
        .as_array()
        .ok_or("No results found on Internet Archive.")?;

    let mut results = Vec::new();

    for doc in docs {
        let identifier = doc["identifier"].as_str().unwrap_or("").trim();
        if identifier.is_empty() {
            continue;
        }
        let title = doc["title"].as_str().unwrap_or(identifier).to_string();
        let creator = doc["creator"]
            .as_str()
            .or_else(|| doc["creator"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()))
            .unwrap_or("Internet Archive")
            .to_string();
        let mediatype = doc["mediatype"].as_str().unwrap_or("data").to_uppercase();
        let item_size = doc["item_size"].as_u64().unwrap_or(0);
        let (size_str, size_mb) = if item_size > 0 {
            format_bytes_label(item_size)
        } else {
            ("Archive".into(), None)
        };
        let torrent_url = format!(
            concat!("https://", "archive.org", "/download/{}/{}_archive.torrent"),
            identifier, identifier
        );
        let page_url = format!(
            concat!("https://", "archive.org", "/details/{}"),
            identifier
        );
        let thumb_url = format!(
            concat!("https://", "archive.org", "/services/img/{}"),
            identifier
        );
        let formats = vec![
            VideoFormatOption {
                format_id: torrent_url.clone(),
                label: format!("Torrent Pack ({}) • {}", size_str, mediatype),
                ext: "torrent".into(),
                filesize_mb: size_mb,
                resolution: Some("TORRENT".into()),
                fps: None,
                vcodec: Some("P2P".into()),
                is_hdr: false,
                is_best: true,
                has_audio: true,
            },
            VideoFormatOption {
                format_id: page_url,
                label: format!("Web / Direct Stream ({})", mediatype),
                ext: "mp4".into(),
                filesize_mb: size_mb,
                resolution: Some(mediatype.clone()),
                fps: None,
                vcodec: None,
                is_hdr: false,
                is_best: false,
                has_audio: true,
            },
        ];

        results.push(MediaItem {
            id: identifier.to_string(),
            title,
            uploader: creator,
            duration_str: size_str,
            thumbnail: thumb_url,
            webpage_url: torrent_url,
            extractor: "Internet Archive".into(),
            description: Some(format!("Archive.org Item ID: {} • Media: {}", identifier, mediatype)),
            formats,
            audio_tracks: Vec::new(),
            subtitles: Vec::new(),
        });
    }

    if results.is_empty() {
        Err("No items found on Internet Archive.".into())
    } else {
        Ok(results)
    }
}

async fn search_apibay(client: &reqwest::Client, query: &str) -> Vec<(u64, MediaItem)> {
    let base_url = concat!("https://", "apibay.org", "/q.php");
    let mut items = Vec::new();

    let Ok(resp) = client.get(base_url).query(&[("q", query)]).send().await else {
        return items;
    };
    let Ok(json) = resp.json::<Value>().await else {
        return items;
    };
    let Some(arr) = json.as_array() else {
        return items;
    };

    for entry in arr.iter().take(100) {
        let id = entry["id"].as_str().unwrap_or("0");
        let name = entry["name"].as_str().unwrap_or("").trim();
        let info_hash = entry["info_hash"].as_str().unwrap_or("").trim().to_lowercase();

        if id == "0" || name.is_empty() || info_hash.len() < 32 || name == "No results returned" {
            continue;
        }

        let seeders: u64 = entry["seeders"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
        let leechers: u64 = entry["leechers"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
        let size_bytes: u64 = entry["size"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);

        let (size_str, size_mb) = format_bytes_label(size_bytes);
        let magnet = build_magnet(&info_hash, name).await;

        let formats = vec![VideoFormatOption {
            format_id: magnet.clone(),
            label: format!("Magnet • {} • S:{} / L:{}", size_str, seeders, leechers),
            ext: "magnet".into(),
            filesize_mb: size_mb,
            resolution: Some(format!("S:{}", seeders)),
            fps: None,
            vcodec: Some("P2P".into()),
            is_hdr: false,
            is_best: true,
            has_audio: true,
        }];

        items.push((
            seeders,
            MediaItem {
                id: info_hash.clone(),
                title: name.to_string(),
                uploader: format!("ApiBay • Seeders: {} | Leechers: {}", seeders, leechers),
                duration_str: size_str.clone(),
                thumbnail: P2P_BADGE_SVG.to_string(),
                webpage_url: magnet,
                extractor: "Torrent (ApiBay)".into(),
                description: Some(format!(
                    "InfoHash: {} | Size: {} | Seeders: {} | Leechers: {}",
                    info_hash, size_str, seeders, leechers
                )),
                formats,
                audio_tracks: Vec::new(),
                subtitles: Vec::new(),
            },
        ));
    }
    items
}

async fn search_knaben(client: &reqwest::Client, query: &str) -> Vec<(u64, MediaItem)> {
    let base_url = concat!("https://", "api.", "knaben.org", "/v1");
    let mut items = Vec::new();

    let payload = serde_json::json!({
        "query": query,
        "size": 60,
        "order_by": "seeders",
        "order_direction": "desc",
        "hide_unsafe": true,
        "hide_xxx": true
    });

    let Ok(resp) = client.post(base_url).json(&payload).send().await else {
        return items;
    };
    let Ok(json) = resp.json::<Value>().await else {
        return items;
    };
    let Some(hits) = json["hits"].as_array() else {
        return items;
    };

    for hit in hits {
        let title = hit["title"].as_str().unwrap_or("").trim();
        let info_hash = hit["hash"].as_str().unwrap_or("").trim().to_lowercase();
        let seeders = hit["seeders"].as_u64().unwrap_or(0);
        let leechers = hit["peers"].as_u64().unwrap_or(0);
        let size_bytes = hit["bytes"].as_u64().unwrap_or(0);
        let tracker_src = hit["tracker"].as_str().unwrap_or("Knaben");

        if title.is_empty() || info_hash.len() < 32 || seeders == 0 {
            continue;
        }

        let (size_str, size_mb) = format_bytes_label(size_bytes);
        let magnet = build_magnet(&info_hash, title).await;

        let formats = vec![VideoFormatOption {
            format_id: magnet.clone(),
            label: format!("Magnet • {} • S:{} / L:{}", size_str, seeders, leechers),
            ext: "magnet".into(),
            filesize_mb: size_mb,
            resolution: Some(format!("S:{}", seeders)),
            fps: None,
            vcodec: Some("P2P".into()),
            is_hdr: false,
            is_best: true,
            has_audio: true,
        }];

        items.push((
            seeders,
            MediaItem {
                id: info_hash.clone(),
                title: title.to_string(),
                uploader: format!("{} • Seeders: {} | Leechers: {}", tracker_src, seeders, leechers),
                duration_str: size_str.clone(),
                thumbnail: P2P_BADGE_SVG.to_string(),
                webpage_url: magnet,
                extractor: format!("Torrent ({})", tracker_src),
                description: Some(format!(
                    "Source: {} | InfoHash: {} | Size: {} | Seeders: {} | Leechers: {}",
                    tracker_src, info_hash, size_str, seeders, leechers
                )),
                formats,
                audio_tracks: Vec::new(),
                subtitles: Vec::new(),
            },
        ));
    }
    items
}
async fn search_yts(client: &reqwest::Client, query: &str) -> Vec<(u64, MediaItem)> {
    let base_url = concat!("https://", "yts.mx", "/api/v2/list_movies.json");
    let mut items = Vec::new();

    let Ok(resp) = client
        .get(base_url)
        .query(&[("query_term", query), ("limit", "50")])
        .send()
        .await
    else {
        return items;
    };
    let Ok(json) = resp.json::<Value>().await else {
        return items;
    };
    let Some(movies) = json["data"]["movies"].as_array() else {
        return items;
    };

    for m in movies {
        let title_long = m["title_long"]
            .as_str()
            .or_else(|| m["title"].as_str())
            .unwrap_or("Movie")
            .to_string();
        let cover = m["medium_cover_image"].as_str().unwrap_or("").to_string();
        let summary = m["summary"].as_str().map(|s| s.chars().take(1000).collect());

        let Some(torrents) = m["torrents"].as_array() else {
            continue;
        };
        let mut formats = Vec::new();
        let mut first_magnet = String::new();
        let mut max_seeds: u64 = 0;

        for (idx, t) in torrents.iter().enumerate() {
            let hash = t["hash"].as_str().unwrap_or("").trim().to_lowercase();
            if hash.is_empty() {
                continue;
            }
            let quality = t["quality"].as_str().unwrap_or("HD");
            let t_type = t["type"].as_str().unwrap_or("web");
            let size = t["size"].as_str().unwrap_or("");
            let seeds = t["seeds"].as_u64().unwrap_or(0);
            let peers = t["peers"].as_u64().unwrap_or(0);
            let size_bytes = t["size_bytes"].as_u64().unwrap_or(0);
            let (_, size_mb) = format_bytes_label(size_bytes);

            if seeds > max_seeds {
                max_seeds = seeds;
            }

            let magnet = build_magnet(&hash, &format!("{} [{}]", title_long, quality)).await;
            if first_magnet.is_empty() {
                first_magnet = magnet.clone();
            }

            formats.push(VideoFormatOption {
                format_id: magnet,
                label: format!("{} ({}) • {} • S:{} / L:{}", quality, t_type, size, seeds, peers),
                ext: "magnet".into(),
                filesize_mb: size_mb,
                resolution: Some(quality.to_uppercase()),
                fps: None,
                vcodec: Some("P2P".into()),
                is_hdr: false,
                is_best: idx == 0,
                has_audio: true,
            });
        }

        if !formats.is_empty() {
            let id = m["id"].as_u64().unwrap_or(0).to_string();
            items.push((
                max_seeds,
                MediaItem {
                    id,
                    title: title_long,
                    uploader: "YTS Movies".into(),
                    duration_str: "MOVIE".into(),
                    thumbnail: cover,
                    webpage_url: first_magnet,
                    extractor: "Torrent (YTS)".into(),
                    description: summary,
                    formats,
                    audio_tracks: Vec::new(),
                    subtitles: Vec::new(),
                },
            ));
        }
    }
    items
}

pub async fn search_torrents(query: &str) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;

    let (apibay_res, yts_res, knaben_res, csv_res) = tokio::join!(
        search_apibay(client, query),
        search_yts(client, query),
        search_knaben(client, query),
        search_local_csv(query)
    );

    let mut ranked = Vec::new();
    let mut seen_hashes = HashSet::new();

    for (seeds, item) in yts_res
        .into_iter()
        .chain(knaben_res)
        .chain(apibay_res)
        .chain(csv_res)
    {
        let key = item.id.to_lowercase();
        if seen_hashes.insert(key) {
            ranked.push((seeds, item));
        }
    }

    ranked.sort_by(|a, b| b.0.cmp(&a.0));

    let combined: Vec<MediaItem> = ranked.into_iter().map(|(_, item)| item).collect();

    if combined.is_empty() {
        Err("No torrents found for this query.".into())
    } else {
        Ok(combined)
    }
}


pub async fn search_github_releases(query: &str) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;
    let search_url = concat!("https://", "api.", "github.com", "/search/repositories");

    let resp = client
        .get(search_url)
        .query(&[("q", query), ("sort", "stars"), ("per_page", "15")])
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("GitHub search failed: {}", e))?;

    if resp.status().as_u16() == 403 || resp.status().as_u16() == 429 {
        return Err("GitHub API rate limit reached (max 60 req/hour without token). Retry in a few minutes.".into());
    }

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub JSON: {}", e))?;

    let repos = json["items"]
        .as_array()
        .ok_or("No repositories found on GitHub.")?
        .clone();

    let mut set = tokio::task::JoinSet::new();

    for (idx, repo) in repos.into_iter().enumerate() {
        let client_c = client.clone();
        set.spawn(async move {
            let full_name = repo["full_name"].as_str().unwrap_or("").to_string();
            if full_name.is_empty() {
                return None;
            }
            let desc = repo["description"].as_str().unwrap_or("").to_string();
            let stars = repo["stargazers_count"].as_u64().unwrap_or(0);
            let avatar = repo["owner"]["avatar_url"]
                .as_str()
                .unwrap_or("")
                .to_string();

            let rel_url = format!(
                concat!("https://", "api.", "github.com", "/repos/{}/releases"),
                full_name
            );

            let rel_resp = client_c
                .get(&rel_url)
                .query(&[("per_page", "1")])
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
                .ok()?;

            if !rel_resp.status().is_success() {
                return None;
            }

            let rel_list = rel_resp.json::<Value>().await.ok()?;
            let rel_json = rel_list.as_array()?.first()?;
            let tag = rel_json["tag_name"].as_str().unwrap_or("latest");
            let assets = rel_json["assets"].as_array()?;
            let mut ranked_assets: Vec<(u8, VideoFormatOption)> = Vec::new();

            for asset in assets {
                let name = asset["name"].as_str().unwrap_or("");
                let dl_url = asset["browser_download_url"].as_str().unwrap_or("");
                let size_bytes = asset["size"].as_u64().unwrap_or(0);
                let dl_count = asset["download_count"].as_u64().unwrap_or(0);

                if name.is_empty() || dl_url.is_empty() {
                    continue;
                }
                let lower = name.to_lowercase();
                if lower.ends_with(".sha256")
                    || lower.ends_with(".sig")
                    || lower.ends_with(".blockmap")
                    || lower.ends_with(".yml")
                    || lower.ends_with(".yaml")
                    || lower.ends_with(".asc")
                {
                    continue;
                }

                let priority = if lower.ends_with(".exe") || lower.ends_with(".msi") {
                    0
                } else if lower.ends_with(".zip") || lower.ends_with(".7z") {
                    1
                } else {
                    2
                };

                let ext = if name.contains('.') {
                    name.rsplit('.').next().unwrap_or("bin").to_lowercase()
                } else {
                    "bin".to_string()
                };
                let (size_str, size_mb) = format_bytes_label(size_bytes);

                ranked_assets.push((
                    priority,
                    VideoFormatOption {
                        format_id: dl_url.to_string(),
                        label: format!("{} ({}) • {} downloads", name, size_str, dl_count),
                        ext,
                        filesize_mb: size_mb,
                        resolution: Some(tag.to_string()),
                        fps: None,
                        vcodec: Some("RELEASE".into()),
                        is_hdr: false,
                        is_best: priority == 0,
                        has_audio: true,
                    },
                ));
            }

            ranked_assets.sort_by_key(|(prio, _)| *prio);
            let formats: Vec<VideoFormatOption> =
                ranked_assets.into_iter().map(|(_, fmt)| fmt).collect();

            if formats.is_empty() {
                return None;
            }
            let first_dl = formats[0].format_id.clone();

            Some((
                idx,
                MediaItem {
                    id: format!("gh-{}", full_name),
                    title: format!("{} ({})", full_name, tag),
                    uploader: format!("GitHub • ★ {} stars", stars),
                    duration_str: tag.to_string(),
                    thumbnail: avatar,
                    webpage_url: first_dl,
                    extractor: "GitHub Releases".into(),
                    description: if desc.is_empty() { None } else { Some(desc) },
                    formats,
                    audio_tracks: Vec::new(),
                    subtitles: Vec::new(),
                },
            ))
        });
    }

    let mut collected = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(Some(pair)) = res {
            collected.push(pair);
        }
    }
    collected.sort_by_key(|(idx, _)| *idx);
    let results: Vec<MediaItem> = collected.into_iter().map(|(_, item)| item).collect();

    if results.is_empty() {
        Err("No downloadable releases found on GitHub for this query.".into())
    } else {
        Ok(results)
    }
}

pub async fn search_podcasts_mp3(query: &str) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;
    let base_url = concat!("https://", "itunes.", "apple.com", "/search");

    let resp = client
        .get(base_url)
        .query(&[("term", query), ("entity", "podcastEpisode"), ("limit", "40")])
        .send()
        .await
        .map_err(|e| format!("Podcast search failed: {}", e))?;

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid Podcast JSON: {}", e))?;

    let episodes = json["results"]
        .as_array()
        .ok_or("No podcast episodes found.")?;

    let mut results = Vec::new();

    for ep in episodes {
        let ep_url = ep["episodeUrl"].as_str().unwrap_or("").trim();
        if ep_url.is_empty() {
            continue;
        }
        let title = ep["trackName"].as_str().unwrap_or("Podcast Episode").to_string();
        let show_name = ep["collectionName"].as_str().unwrap_or("Podcast").to_string();
        let thumb = ep["artworkUrl600"]
            .as_str()
            .or_else(|| ep["artworkUrl160"].as_str())
            .unwrap_or("")
            .to_string();
        let desc = ep["description"].as_str().map(|s| s.chars().take(1200).collect());

        let dur_ms = ep["trackTimeMillis"].as_u64().unwrap_or(0);
        let total_secs = dur_ms / 1000;
        let duration_str = if total_secs > 0 {
            format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
        } else {
            "MP3".into()
        };

        let formats = vec![VideoFormatOption {
            format_id: ep_url.to_string(),
            label: format!("MP3 Direct Episode • {}", show_name),
            ext: "mp3".into(),
            filesize_mb: None,
            resolution: Some("MP3".into()),
            fps: None,
            vcodec: Some("AUDIO".into()),
            is_hdr: false,
            is_best: true,
            has_audio: true,
        }];

        let track_id = ep["trackId"].as_u64().unwrap_or(0);
        results.push(MediaItem {
            id: format!("pod-{}", track_id),
            title,
            uploader: show_name,
            duration_str,
            thumbnail: thumb,
            webpage_url: ep_url.to_string(),
            extractor: "Podcast MP3".into(),
            description: desc,
            formats,
            audio_tracks: Vec::new(),
            subtitles: Vec::new(),
        });
    }

    if results.is_empty() {
        Err("No MP3 podcast episodes found.".into())
    } else {
        Ok(results)
    }
}


#[derive(Clone, Default)]
struct DohResolver {
    cache: Arc<RwLock<HashMap<String, Vec<IpAddr>>>>,
}

impl DohResolver {
    async fn lookup_doh(domain: &str) -> Result<Vec<IpAddr>, Box<dyn std::error::Error + Send + Sync>> {
        let doh_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(4))
            .build()?;

        let endpoints = [
            format!(
                concat!("https://", "1.1.1.1", "/dns-query?name={}&type=A"),
                domain
            ),
            format!(
                concat!("https://", "8.8.8.8", "/resolve?name={}&type=A"),
                domain
            ),
        ];

        for url in endpoints {
            let res = doh_client
                .get(&url)
                .header("Accept", "application/dns-json")
                .send()
                .await;

            if let Ok(resp) = res {
                if let Ok(json) = resp.json::<Value>().await {
                    if let Some(answers) = json["Answer"].as_array() {
                        let ips: Vec<IpAddr> = answers
                            .iter()
                            .filter(|a| a["type"].as_u64() == Some(1)) // Record tipo A (IPv4)
                            .filter_map(|a| a["data"].as_str())
                            .filter_map(|ip_str| ip_str.parse::<IpAddr>().ok())
                            .collect();

                        if !ips.is_empty() {
                            return Ok(ips);
                        }
                    }
                }
            }
        }

        Err(format!("Impossibile risolvere {domain} via DoH").into())
    }
}

impl Resolve for DohResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let domain = name.as_str().to_string();
        let cache = self.cache.clone();

        Box::pin(async move {
            // 1. Controlla la cache in memoria
            if let Ok(read_guard) = cache.read() {
                if let Some(ips) = read_guard.get(&domain) {
                    let addrs: Vec<SocketAddr> = ips.iter().map(|&ip| SocketAddr::new(ip, 0)).collect();
                    return Ok(Box::new(addrs.into_iter()) as Addrs);
                }
            }

            // 2. Query DoH su Cloudflare (1.1.1.1) con fallback su Google (8.8.8.8)
            match Self::lookup_doh(&domain).await {
                Ok(ips) => {
                    if let Ok(mut write_guard) = cache.write() {
                        write_guard.insert(domain, ips.clone());
                    }
                    let addrs: Vec<SocketAddr> = ips.iter().map(|&ip| SocketAddr::new(ip, 0)).collect();
                    Ok(Box::new(addrs.into_iter()) as Addrs)
                }
                Err(e) => Err(e),
            }
        })
    }
}

fn build_http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .user_agent("DVM-Media-Downloader/1.0")
                .dns_resolver(Arc::new(DohResolver::default()))
                .build()
                .map_err(|e| format!("HTTP client error: {}", e))
        })
        .as_ref()
        .map_err(|e| e.clone())
}


async fn search_local_csv(query: &str) -> Vec<(u64, MediaItem)> {
    let query_lower = query.to_lowercase();
    let terms: Vec<String> = query_lower
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if terms.is_empty() {
        return Vec::new();
    }

    // Cerca torrents.csv accanto all'eseguibile o nella cartella del progetto
    let candidates = [
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("torrents.csv"))),
        Some("torrents.csv".into()),
        Some("../torrents.csv".into()),
    ];

    let Some(csv_path) = candidates.into_iter().flatten().find(|p| p.exists()) else {
        return Vec::new();
    };

    // Legge il CSV su un thread separato per non bloccare l'interfaccia
    let raw_matches = tokio::task::spawn_blocking(move || {
        let Ok(file) = fs::File::open(csv_path) else {
            return Vec::new();
        };
        let reader = BufReader::new(file);
        let mut matches = Vec::new();

        for line in reader.lines().map_while(Result::ok) {
            let cols: Vec<&str> = line.split(';').collect();
            if cols.len() < 6 {
                continue;
            }

            let info_hash = cols[0].trim().to_lowercase();
            let name = cols[1].trim();

            if info_hash.len() < 32 || name.is_empty() || info_hash == "infohash" {
                continue;
            }

            let name_lower = name.to_lowercase();
            if !terms.iter().all(|t| name_lower.contains(t)) {
                continue;
            }

            let size_bytes: u64 = cols[2].trim().parse().unwrap_or(0);
            let seeders: u64 = cols[4].trim().parse().unwrap_or(0);
            let leechers: u64 = cols[5].trim().parse().unwrap_or(0);

            matches.push((info_hash, name.to_string(), size_bytes, seeders, leechers));

            if matches.len() >= 100 {
                break;
            }
        }

        matches
    })
    .await
    .unwrap_or_default();

    let mut items = Vec::new();

    for (info_hash, name, size_bytes, seeders, leechers) in raw_matches {
        let (size_str, size_mb) = format_bytes_label(size_bytes);
        let magnet = build_magnet(&info_hash, &name).await;

        let formats = vec![VideoFormatOption {
            format_id: magnet.clone(),
            label: format!("Magnet • {} • S:{} / L:{}", size_str, seeders, leechers),
            ext: "magnet".into(),
            filesize_mb: size_mb,
            resolution: Some(format!("S:{}", seeders)),
            fps: None,
            vcodec: Some("P2P".into()),
            is_hdr: false,
            is_best: true,
            has_audio: true,
        }];

        items.push((
            seeders,
            MediaItem {
                id: info_hash.clone(),
                title: name,
                uploader: format!("CSV Locale • Seeders: {} | Leechers: {}", seeders, leechers),
                duration_str: size_str.clone(),
                thumbnail: P2P_BADGE_SVG.to_string(),
                webpage_url: magnet,
                extractor: "Torrent (CSV)".into(),
                description: Some(format!(
                    "InfoHash: {} | Size: {} | Seeders: {} | Leechers: {}",
                    info_hash, size_str, seeders, leechers
                )),
                formats,
                audio_tracks: Vec::new(),
                subtitles: Vec::new(),
            },
        ));
    }

    items
}
