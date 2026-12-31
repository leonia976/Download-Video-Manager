from yt_dlp.extractor.common import SearchInfoExtractor
from yt_dlp.utils import ExtractorError


class InternetArchiveSearchIE(SearchInfoExtractor):
    IE_NAME = 'internetarchive:search'
    IE_DESC = 'Internet Archive Search'
    _SEARCH_KEY = 'iasearch'

    def _search_results(self, query):
        search_api = 'https://' + 'archive.org' + '/advancedsearch.php'
        details_base = 'https://' + 'archive.org' + '/details/'

        response = self._download_json(
            search_api,
            query,
            note=f'Ricerca su Internet Archive per "{query}"',
            query={
                'q': query,
                'fl[]': ['identifier', 'title', 'creator', 'mediatype'],
                'rows': 50,
                'page': 1,
                'output': 'json',
            },
        )

        docs = response.get('response', {}).get('docs', [])
        for doc in docs:
            identifier = (doc.get('identifier') or '').strip()
            if not identifier:
                continue

            yield self.url_result(
                f'{details_base}{identifier}',
                ie='ArchiveOrg',
                video_id=identifier,
                video_title=doc.get('title') or identifier,
            )


class GitHubReleasesSearchIE(SearchInfoExtractor):
    IE_NAME = 'github:releases:search'
    IE_DESC = 'GitHub Releases Search'
    _SEARCH_KEY = 'ghsearch'

    _IGNORED_EXTS = ('.sha256', '.sig', '.blockmap', '.yml', '.yaml', '.asc')

    def _search_results(self, query):
        gh_api_host = 'https://' + 'api.' + 'github.com'
        search_endpoint = f'{gh_api_host}/search/repositories'
        headers = {'Accept': 'application/vnd.github+json'}

        search_data = self._download_json(
            search_endpoint,
            query,
            note=f'Ricerca repository su GitHub per "{query}"',
            headers=headers,
            query={'q': query, 'sort': 'stars', 'per_page': 15},
        )

        for repo in search_data.get('items', []):
            full_name = repo.get('full_name')
            if not full_name:
                continue

            releases_endpoint = f'{gh_api_host}/repos/{full_name}/releases'
            releases = self._download_json(
                releases_endpoint,
                full_name,
                note=f'Controllo release per {full_name}',
                headers=headers,
                query={'per_page': 1},
                fatal=False,
            )
            if not releases or not isinstance(releases, list):
                continue

            latest = releases[0]
            tag = latest.get('tag_name', 'latest')
            formats = []

            for asset in latest.get('assets', []):
                name = asset.get('name', '')
                dl_url = asset.get('browser_download_url', '')
                lower = name.lower()

                if not name or not dl_url or lower.endswith(self._IGNORED_EXTS):
                    continue

                ext = name.rsplit('.', 1)[-1].lower() if '.' in name else 'bin'
                preference = 2 if lower.endswith(('.exe', '.msi')) else (1 if lower.endswith(('.zip', '.7z')) else 0)

                formats.append({
                    'url': dl_url,
                    'format_id': name,
                    'format_note': f"{name} ({asset.get('download_count', 0)} downloads)",
                    'ext': ext,
                    'filesize': asset.get('size'),
                    'preference': preference,
                })

            if not formats:
                continue

            yield {
                'id': f'gh-{full_name}',
                'title': f'{full_name} ({tag})',
                'uploader': repo.get('owner', {}).get('login'),
                'description': repo.get('description'),
                'thumbnail': repo.get('owner', {}).get('avatar_url'),
                'webpage_url': latest.get('html_url') or formats[0]['url'],
                'formats': formats,
            }


class PodcastMP3SearchIE(SearchInfoExtractor):
    IE_NAME = 'podcast:mp3:search'
    IE_DESC = 'Apple/iTunes Podcast Episode Search'
    _SEARCH_KEY = 'podsearch'

    def _search_results(self, query):
        itunes_api = 'https://' + 'itunes.' + 'apple.com' + '/search'

        data = self._download_json(
            itunes_api,
            query,
            note=f'Ricerca episodi podcast per "{query}"',
            query={'term': query, 'entity': 'podcastEpisode', 'limit': 40},
        )

        results = data.get('results', [])
        if not results:
            raise ExtractorError('Nessun episodio podcast trovato.', expected=True)

        for ep in results:
            ep_url = (ep.get('episodeUrl') or '').strip()
            if not ep_url:
                continue

            track_id = ep.get('trackId', 0)
            dur_ms = ep.get('trackTimeMillis') or 0

            yield {
                'id': f'pod-{track_id}',
                'title': ep.get('trackName') or 'Podcast Episode',
                'uploader': ep.get('collectionName') or 'Podcast',
                'duration': int(dur_ms // 1000) if dur_ms else None,
                'thumbnail': ep.get('artworkUrl600') or ep.get('artworkUrl160'),
                'description': ep.get('description'),
                'webpage_url': ep_url,
                'url': ep_url,
                'ext': 'mp3',
                'vcodec': 'none',
            }
