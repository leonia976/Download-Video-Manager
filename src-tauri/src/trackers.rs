use std::fs;
use std::sync::OnceLock;

const DEFAULT_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.demonoid.ch:6969/announce",
    "udp://https://demonii.com",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://tracker2.dler.org:80/announce",
    "udp://tracker1.myporn.club:9337/announce",
    "udp://https://srv00.com",
    "udp://tracker.qu.ax:6969/announce",
    "udp://tracker.bittor.pw:1337/announce",
    "udp://https://0x7c0.com",
    "udp://tracker-udp.gbitt.info:80/announce",
    "udp://t.overflow.biz:6969/announce",
    "udp://run.publictracker.xyz:6969/announce",
    "udp://retracker01-msk-virt.corbina.net:80/announce",
    "udp://https://arenabg.com",
    "udp://opentracker.io:6969/announce",
    "udp://open.dstud.io:6969/announce",
    "udp://wepzone.net:6969/announce",
    "udp://public.popcorn-tracker.org:6969/announce",
    "udp://tracker.dler.org:6969/announce",
    concat!("udp://exodus.", "desync", ".com:6969/announce"),
];

/// Restituisce la lista completa con prefisso `udp://`
pub fn get_trackers() -> &'static [&'static str] {
    static CACHE: OnceLock<&'static [&'static str]> = OnceLock::new();

    CACHE.get_or_init(|| {
        let path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("trackers.txt")))
            .filter(|p| p.exists())
            .unwrap_or_else(|| "trackers.txt".into());

        if let Ok(content) = fs::read_to_string(path) {
            let list: Vec<&'static str> = content
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| {
                    // Garantisce che inizi sempre con udp:// anche se nel txt manca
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

        DEFAULT_TRACKERS
    })
}
