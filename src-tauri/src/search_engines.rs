use crate::extractor::{MediaItem, VideoFormatOption};
use serde_json::Value;
use std::time::Duration;

const TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://tracker.bittor.pw:1337/announce",
    "udp://public.popcorn-tracker.org:6969/announce",
    "udp://tracker.dler.org:6969/announce",
    concat!("udp://exodus.", "desync", ".com:6969/announce"),
    concat!("udp://open.", "demonii", ".com:1337/announce"),
];

// Icona SVG integrata per risultati P2P senza copertina (evita "No preview")
const P2P_BADGE_SVG: &str = "data:image/svg+xml;utf8,<svg xmlns='http://w3.org' width='320' height='180' viewBox='0 0 320 180'><rect width='320' height='180' fill='%23161b22'/><circle cx='160' cy='76' r='28' fill='%2300aeec' fill-opacity='0.18'/><text x='160' y='83' font-family='sans-serif' font-size='20' font-weight='bold' fill='%2300aeec' text-anchor='middle'>P2P</text><text x='160' y='132' font-family='sans-serif' font-size='13' fill='%238b949e' text-anchor='middle'>MAGNET TORRENT</text></svg>";

fn build_magnet(info_hash: &str, name: &str) -> String {
    let encoded_name = urlencoding_simple(name);
    let mut magnet = format!("magnet:?xt=urn:btih:{}&dn={}", info_hash, encoded_name);
    for tr in TRACKERS {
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

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("DVM-Media-Downloader/1.0")
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))
}

pub async fn search_internet_archive(query: &str, limit: usize) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;
    let encoded_q = urlencoding_simple(query);
    let rows = limit.clamp(1, 50);
    let url = format!(
        concat!(
            "https://archive.org",
            "/advancedsearch.php?q={}",
            "&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=mediatype&fl[]=item_size",
            "&rows={}&page=1&output=json"
        ),
        encoded_q, rows
    );

    let resp = client
        .get(&url)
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
            concat!("https://archive.org", "/download/{}/{}_archive.torrent"),
            identifier, identifier
        );
        let page_url = format!(
            concat!("https://archive.org", "/details/{}"),
            identifier
        );
        let thumb_url = format!(
            concat!("https://archive.org", "/services/img/{}"),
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

async fn search_apibay(client: &reqwest::Client, query: &str) -> Vec<MediaItem> {
    let encoded = urlencoding_simple(query);
    let url = format!(
        concat!("https://apibay.org", "/q.php?q={}"),
        encoded
    );
    let mut items = Vec::new();

    let Ok(resp) = client.get(&url).send().await else {
        return items;
    };
    let Ok(json) = resp.json::<Value>().await else {
        return items;
    };
    let Some(arr) = json.as_array() else {
        return items;
    };

    for entry in arr.iter().take(20) {
        let id = entry["id"].as_str().unwrap_or("0");
        let name = entry["name"].as_str().unwrap_or("").trim();
        let info_hash = entry["info_hash"].as_str().unwrap_or("").trim();

        if id == "0" || name.is_empty() || info_hash.len() < 32 || name == "No results returned" {
            continue;
        }

        let seeders: u64 = entry["seeders"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let leechers: u64 = entry["leechers"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let size_bytes: u64 = entry["size"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let (size_str, size_mb) = format_bytes_label(size_bytes);
        let magnet = build_magnet(info_hash, name);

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

        items.push(MediaItem {
            id: info_hash.to_string(),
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
        });
    }
    items
}
async fn search_yts(client: &reqwest::Client, query: &str) -> Vec<MediaItem> {
    let encoded = urlencoding_simple(query);
    let url = format!(
        concat!("https://yts.mx", "/api/v2/list_movies.json?query_term={}&limit=15"),
        encoded
    );
    let mut items = Vec::new();

    let Ok(resp) = client.get(&url).send().await else {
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
        let cover = m["medium_cover_image"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let summary = m["summary"].as_str().map(|s| s.chars().take(1000).collect());

        let Some(torrents) = m["torrents"].as_array() else {
            continue;
        };

        let mut formats = Vec::new();
        let mut first_magnet = String::new();

        for (idx, t) in torrents.iter().enumerate() {
            let hash = t["hash"].as_str().unwrap_or("");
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

            let magnet = build_magnet(hash, &format!("{} [{}]", title_long, quality));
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
            items.push(MediaItem {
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
            });
        }
    }
    items
}

pub async fn search_torrents(query: &str) -> Result<Vec<MediaItem>, String> {
    let client = build_http_client()?;

    let (apibay_res, yts_res) = tokio::join!(
        search_apibay(&client, query),
        search_yts(&client, query)
    );

    let mut combined = Vec::new();
    combined.extend(yts_res);
    combined.extend(apibay_res);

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

            // Usa /releases?per_page=1 per trovare sia le release stabili sia le pre-release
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
    let encoded_q = urlencoding_simple(query);
    let url = format!(
        concat!("https://", "itunes.", "apple.com", "/search?term={}&entity=podcastEpisode&limit=60"),
        encoded_q
    );

    let resp = client
        .get(&url)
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

