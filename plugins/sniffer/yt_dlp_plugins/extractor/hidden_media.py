# apps/desktop/plugins/yt_dlp_plugins/extractor/hidden_media.py
import base64
import hashlib
import os
import re
from urllib.parse import unquote, urljoin
from yt_dlp.extractor import gen_extractor_classes
from yt_dlp.extractor.common import InfoExtractor


class HiddenMediaIE(InfoExtractor):
    IE_NAME = 'hidden_media'
    _VALID_URL = r'https?://[^/]+/.+'

    _NATIVE_EXTRACTORS = None

    _AD_KEYWORDS = ('google', 'facebook', 'doubleclick', 'ads', 'analytics', 'tracker')

    _DIRECT_MEDIA_RE = re.compile(r'\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?|$)', re.I)
    _STATIC_ASSET_RE = re.compile(r'\.(?:js|css|png|jpg|jpeg|gif|svg|woff2?|ico|json|xml)(?:\?|$)', re.I)
    _B64_RE = re.compile(r'["\']([A-Za-z0-9+/=_-]{24,})["\']')
    _IFRAME_RE = re.compile(r'<iframe[^>]+src=["\']([^"\']+)["\']', re.I)

    _MEDIA_PATTERNS = [
        re.compile(r'["\'](https?://[^"\'\s<>\\]+\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?[^"\'\s<>\\]*)?)["\']', re.I),
        re.compile(r'["\'](/[^"\'\s<>\\]+\.(?:m3u8|mpd|mp4|webm|mkv)(?:\?[^"\'\s<>\\]*)?)["\']', re.I),
        re.compile(r'(?:file|source|src|hls|stream|video_url)\s*[:=]\s*["\'](https?://[^"\'\s<>\\]+)["\']', re.I),
    ]

    @classmethod
    def _get_env_mode(cls):
        return os.environ.get('YTDLP_HIDDEN_MEDIA', 'auto').strip().lower()

    @classmethod
    def _is_natively_supported(cls, url):
        if cls._NATIVE_EXTRACTORS is None:
            cls._NATIVE_EXTRACTORS = [
                ie for ie in gen_extractor_classes()
                if ie.IE_NAME not in ('generic', cls.IE_NAME)
            ]
        return any(ie.suitable(url) for ie in cls._NATIVE_EXTRACTORS)

    @classmethod
    def suitable(cls, url):
        mode = cls._get_env_mode()

        if mode in ('0', 'false', 'no', 'off'):
            return False

        if not super().suitable(url):
            return False

        if mode in ('force', '2'):
            return True

        if cls._is_natively_supported(url):
            return False

        return True

    def _decode_variants(self, webpage):
        variants = [
            webpage,
            webpage.replace(r'\/', '/'),
            unquote(webpage),
        ]

        try:
            variants.append(webpage.encode('utf-8').decode('unicode_escape'))
        except Exception:
            pass

        for b64 in self._B64_RE.findall(webpage):
            try:
                padded = b64 + '=' * (-len(b64) % 4)
                raw = base64.urlsafe_b64decode(padded).decode('utf-8', errors='ignore')
                if any(k in raw for k in ('http', '.m3u8', '.mp4', '.mpd')):
                    variants.append(raw.replace(r'\/', '/'))
            except Exception:
                continue

        return variants

    def _real_extract(self, url):
        arg_enabled = self._configuration_arg('enabled', ['1'])[0].lower()
        if arg_enabled in ('0', 'false', 'no', 'off') or self._get_env_mode() in ('0', 'false', 'no', 'off'):
            return self.url_result(url, ie='Generic')

        if self._DIRECT_MEDIA_RE.search(url):
            return self.url_result(url, ie='Generic')

        self.to_screen(f'Scansione link nascosti su: {url}')

        webpage = self._download_webpage(
            url,
            'hidden_scan',
            headers={'Referer': url},
        )

        # Estrae il <title> reale della pagina per dare al file scaricato un nome pulito
        page_title = self._html_search_regex(
            r'<title[^>]*>([^<]+)</title>', webpage, 'title', default=None
        )

        decoded_sources = self._decode_variants(webpage)
        found_urls = set()

        for text in decoded_sources:
            for pattern in self._MEDIA_PATTERNS:
                for match in pattern.findall(text):
                    full_url = urljoin(url, match)
                    if not self._STATIC_ASSET_RE.search(full_url):
                        found_urls.add(full_url)

        iframe_urls = set()
        if not any(self._DIRECT_MEDIA_RE.search(u) for u in found_urls):
            for iframe_src in self._IFRAME_RE.findall(webpage):
                iframe_url = urljoin(url, iframe_src)
                if iframe_url != url and not any(ad in iframe_url.lower() for ad in self._AD_KEYWORDS):
                    iframe_urls.add(iframe_url)
                    found_urls.add(iframe_url)

        if not found_urls:
            return self.url_result(url, ie='Generic')

        self.to_screen(f'Trovati {len(found_urls)} potenziali link/flussi')

        def sort_key(u):
            has_ext = bool(self._DIRECT_MEDIA_RE.search(u))
            return (0 if has_ext else 1, u)

        entries = []
        for idx, media_url in enumerate(sorted(found_urls, key=sort_key), 1):
            is_iframe = media_url in iframe_urls
            url_hash = hashlib.md5(media_url.encode('utf-8')).hexdigest()[:8]

            # Titolo pulito: usa il titolo della pagina se disponibile
            clean_title = page_title if (page_title and len(found_urls) == 1) else (
                f'{page_title} ({idx})' if page_title else None
            )

            entries.append(
                self.url_result(
                    media_url,
                    ie=None if is_iframe else 'Generic',
                    video_id=url_hash,
                    video_title=clean_title,
                    # Mantiene 'hidden_media' come nome estrattore per la UI senza sporcare i metadati
                    url_transparent=True,
                )
            )

        return self.playlist_result(
            entries,
            playlist_id='hidden_media',
            playlist_title=page_title or 'Media trovati',
        )
