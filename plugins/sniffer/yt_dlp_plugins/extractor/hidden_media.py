# apps/desktop/plugins/yt_dlp_plugins/extractor/hidden_media.py
import base64
import os
import re
from urllib.parse import unquote, urljoin
from yt_dlp.extractor.common import InfoExtractor


class HiddenMediaIE(InfoExtractor):
    IE_NAME = 'hidden_media'
    _VALID_URL = r'https?://(?!(?:www\.)?(?:youtube\.com|youtu\.be|twitch\.tv|vimeo\.com|tiktok\.com|instagram\.com|facebook\.com|x\.com|twitter\.com))[^/]+/.+'

    @classmethod
    def suitable(cls, url):
        # 1. INTERRUTTORE RAPIDO TRAMITE FILE:
        # Se crei un file vuoto chiamato "hidden_off.txt" nella stessa cartella di questo script
        # (oppure sul Desktop), il plugin si disattiva istantaneamente su tutti i siti.
        plugin_dir = os.path.dirname(os.path.abspath(__file__))
        desktop_dir = os.path.join(os.path.expanduser('~'), 'Desktop')

        if os.path.exists(os.path.join(plugin_dir, 'hidden_off.txt')) or \
           os.path.exists(os.path.join(desktop_dir, 'hidden_off.txt')):
            return False

        return super().suitable(url)

    def _real_extract(self, url):
        # 2. INTERRUTTORE DA IMPOSTAZIONI YTDLPD:
        # Puoi anche spegnerlo dalle impostazioni di ytdlpd aggiungendo:
        # --extractor-args "hidden_media:enabled=0"
        enabled = self._configuration_arg('enabled', ['1'])[0].lower()
        if enabled in ('0', 'false', 'no', 'off'):
            return self.url_result(url, ie='Generic')

        # Evita loop infiniti se l'URL è già un flusso diretto
        if re.search(r'\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?|$)', url, re.I):
            return self.url_result(url, ie='Generic')

        self.to_screen(f'Scansione link nascosti su: {url}')

        webpage = self._download_webpage(
            url,
            'hidden_scan',
            headers={
                'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
                'Referer': url,
            },
        )

        # Decodifica eventuali URL escapati (\/ -> /) o URL-encoded (%3A%2F%2F)
        decoded_sources = [
            webpage,
            webpage.replace(r'\/', '/'),
            unquote(webpage),
        ]

        # Cerca anche stringhe Base64 nell'HTML che contengono http o .m3u8/.mp4
        for b64 in re.findall(r'["\']([A-Za-z0-9+/=]{24,})["\']', webpage):
            try:
                raw = base64.b64decode(b64).decode('utf-8', errors='ignore')
                if 'http' in raw or '.m3u8' in raw or '.mp4' in raw:
                    decoded_sources.append(raw.replace(r'\/', '/'))
            except Exception:
                pass

        found_urls = set()
        iframe_urls = set()

        media_patterns = [
            r'["\'](https?://[^"\'\s<>\\]+\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?[^"\'\s<>\\]*)?)["\']',
            r'["\'](/[^"\'\s<>\\]+\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?[^"\'\s<>\\]*)?)["\']',
            # Cerca anche src/file/source nei player JS senza estensione esplicita o con token
            r'(?:file|source|src|hls|stream|video_url)\s*[:=]\s*["\'](https?://[^"\'\s<>\\]+)["\']',
        ]

        for text in decoded_sources:
            for pattern in media_patterns:
                for match in re.findall(pattern, text, re.IGNORECASE):
                    full_url = urljoin(url, match)
                    # Filtra asset statici non video (js, css, immagini)
                    if not re.search(r'\.(?:js|css|png|jpg|jpeg|gif|svg|woff2?|ico)(?:\?|$)', full_url, re.I):
                        found_urls.add(full_url)

        # Cerca anche <iframe> nascosti che potrebbero contenere il vero player video
        iframes = re.findall(r'<iframe[^>]+src=["\']([^"\']+)["\']', webpage, re.IGNORECASE)
        for iframe_src in iframes:
            iframe_url = urljoin(url, iframe_src)
            if iframe_url != url and not any(x in iframe_url for x in ('google', 'facebook', 'doubleclick', 'ads')):
                iframe_urls.add(iframe_url)
                found_urls.add(iframe_url)

        self.to_screen(f'Trovati {len(found_urls)} potenziali link/flussi: {list(found_urls)}')

        if not found_urls:
            return self.url_result(url, ie='Generic')

        # Ordina mettendo prima i flussi video diretti (.m3u8/.mp4) e poi eventuali iframe
        def sort_key(u):
            has_ext = bool(re.search(r'\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?|$)', u, re.I))
            return (0 if has_ext else 1, u)

        entries = []
        for idx, media_url in enumerate(sorted(found_urls, key=sort_key), 1):
            ext_match = re.search(r'\.(m3u8|mpd|mp4|webm|mkv)(?:\?|$)', media_url, re.I)
            if ext_match:
                tag = ext_match.group(1).upper()
            elif media_url in iframe_urls:
                tag = 'IFRAME'
            else:
                tag = 'STREAM'

            entries.append(
                self.url_result(
                    media_url,
                    video_id=f'hidden_{idx}',
                    video_title=f'[{tag}] {media_url}',
                )
            )

        return self.playlist_result(
            entries,
            playlist_id='hidden_media',
            playlist_title=f'Media Nascosti ({len(entries)} trovati)',
        )
