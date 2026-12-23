"""The Python service, with the addresses it hard-codes pointed at the harness's stub.

``differential.py`` serves this instead of ``cyberdyne_backend.main``. The Rust service reads the
same variables itself.
"""

import os

import yt_dlp
from youtube_transcript_api import _transcripts
from yt_dlp.networking.common import Request

from cyberdyne_backend.adapters.outbound.llm.embedding_client import OpenAIEmbeddingClient
from cyberdyne_backend.adapters.outbound.llm.openai_client import OpenAIChatClient
from cyberdyne_backend.adapters.outbound.llm.vision_client import OpenAIVisionClient
from cyberdyne_backend.adapters.outbound.websearch import SerpApiClient

for client in (OpenAIChatClient, OpenAIVisionClient, OpenAIEmbeddingClient):
    client.__init__.__kwdefaults__["base_url"] = os.environ["OPENAI_BASE_URL"]
SerpApiClient.__init__.__kwdefaults__["base_url"] = os.environ["SERPAPI_BASE_URL"]
_youtube = os.environ["YOUTUBE_BASE_URL"]
_transcripts.WATCH_URL = _youtube + "/watch?v={video_id}"
_transcripts.INNERTUBE_API_URL = _youtube + "/youtubei/v1/player?key={api_key}"

_urlopen = yt_dlp.YoutubeDL.urlopen


def _urlopen_stub(self: yt_dlp.YoutubeDL, request: Request | str) -> object:
    request = Request(request) if isinstance(request, str) else request
    request.url = request.url.replace("https://www.youtube.com", _youtube)
    return _urlopen(self, request)


yt_dlp.YoutubeDL.urlopen = _urlopen_stub

from cyberdyne_backend.main import app  # noqa: E402

__all__ = ["app"]
