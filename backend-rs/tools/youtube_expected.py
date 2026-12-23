"""Print what the Python service gets from YouTube, for the Rust test ``live_answers_match``.

    ../backend/.venv/bin/python tools/youtube_expected.py > expected.json
    YOUTUBE_EXPECTED=$PWD/expected.json cargo test -p cyberdyne-adapters --test clients -- \\
        --ignored live_answers_match

YouTube changes without notice and refuses many data centres, so this is run by hand.
"""

from __future__ import annotations

import asyncio
import json
from dataclasses import asdict

from cyberdyne_backend.adapters.outbound.youtube.client import YouTubeContentClient

TRANSCRIPTS = {"dQw4w9WgXcQ": "en", "aircAruvnKk": "pt"}
PLAYLISTS = ("PLZHQObOWTQDNU6R1_67000Dx_ZCJB-3pi", "PLFgquLnL59alCl_2TQvOiD5Vgm1hCaGSI")


async def main() -> None:
    client = YouTubeContentClient()
    expected = {}
    for video, language in TRANSCRIPTS.items():
        expected[video] = asdict(await client.fetch_transcript(video, language))
    for playlist in PLAYLISTS:
        expected[playlist] = asdict(await client.fetch_playlist(playlist))
    print(json.dumps(expected, ensure_ascii=False))


if __name__ == "__main__":
    asyncio.run(main())
