use cyberdyne_adapters::youtube::YouTubeClient;
use cyberdyne_domain::youtube::{YouTubeContent, YouTubeError};
use serde_json::{Value, json};

use crate::upstream::{Asked, Upstream, answer, http};

const PAGE: &str = r#"<script>ytcfg.set({"INNERTUBE_API_KEY":"key-1"})</script>"#;

/// A video whose player data is `player`, with captions at `/captions`.
async fn video(player: Value) -> Upstream {
    Upstream::start(move |asked: &Asked| match asked.uri.path() {
        "/watch" => answer(200, PAGE),
        "/youtubei/v1/player" => answer(200, &player),
        "/captions" => answer(
            200,
            r#"<transcript><text start="0">Hello &amp;amp;</text><text start="1"> world </text></transcript>"#,
        ),
        _ => answer(404, ""),
    })
    .await
}

fn captions(language: &str) -> Value {
    json!({
        "playabilityStatus": {"status": "OK"},
        "captions": {"playerCaptionsTracklistRenderer": {"captionTracks": [
            {"baseUrl": "/captions?v=1&fmt=srv3", "languageCode": language},
        ]}},
    })
}

fn client(upstream: &Upstream) -> YouTubeClient {
    YouTubeClient::new(http(), &upstream.url)
}

#[tokio::test]
async fn a_transcript_takes_three_requests() {
    let upstream = video(captions("en")).await;
    let found = client(&upstream)
        .fetch_transcript("dQw4w9WgXcQ", "pt")
        .await;
    let found = found.unwrap();
    assert_eq!(found.video_id, "dQw4w9WgXcQ");
    assert_eq!(
        (found.language.as_str(), found.text.as_str()),
        ("en", "Hello & world")
    );
    let asked = upstream.asked();
    let paths: Vec<String> = asked.iter().map(Asked::path_and_query).collect();
    assert_eq!(
        paths,
        [
            "/watch?v=dQw4w9WgXcQ",
            "/youtubei/v1/player?key=key-1",
            "/captions?v=1"
        ]
    );
    assert_eq!(asked[0].header("accept-language"), "en-US");
    assert_eq!(asked[1].json()["videoId"], "dQw4w9WgXcQ");
}

#[tokio::test]
async fn consent_is_given_when_asked_for() {
    let upstream = Upstream::start(|asked: &Asked| match asked.uri.path() {
        "/watch" if asked.header("cookie") == "CONSENT=YES+cb.1" => answer(200, PAGE),
        "/watch" => answer(
            200,
            r#"<form action="https://consent.youtube.com/s"><input name="v" value="cb.1">"#,
        ),
        "/captions" => answer(200, r#"<transcript><text start="0">ok</text></transcript>"#),
        _ => answer(200, captions("en")),
    })
    .await;
    let found = client(&upstream)
        .fetch_transcript("dQw4w9WgXcQ", "en")
        .await;
    assert_eq!(found.unwrap().text, "ok");
}

#[tokio::test]
async fn transcript_failures_are_told_apart() {
    let status = |status: &str, reason: &str| json!({"playabilityStatus": {"status": status, "reason": reason}});
    for (player, expected) in [
        (
            captions("fr"),
            YouTubeError::TranscriptUnavailable(
                "no transcript available for video dQw4w9WgXcQ in ['pt', 'en']".to_owned(),
            ),
        ),
        (
            status("ERROR", "This video is unavailable"),
            YouTubeError::VideoNotFound(
                "video dQw4w9WgXcQ does not exist or is private".to_owned(),
            ),
        ),
        (
            status("LOGIN_REQUIRED", "Sign in"),
            YouTubeError::Unavailable(
                "could not reach YouTube: the video is unplayable: Sign in".to_owned(),
            ),
        ),
    ] {
        let upstream = video(player).await;
        let failed = client(&upstream)
            .fetch_transcript("dQw4w9WgXcQ", "pt")
            .await;
        assert_eq!(failed, Err(expected));
    }
    for upstream in [
        Upstream::answering(429, "").await,
        Upstream::answering(500, "").await,
        Upstream::answering(200, "<html>").await,
    ] {
        let failed = client(&upstream)
            .fetch_transcript("dQw4w9WgXcQ", "en")
            .await;
        assert!(matches!(failed, Err(YouTubeError::Unavailable(_))));
    }
}

fn listed(id: &str) -> Value {
    json!({"playlistVideoRenderer": {
        "videoId": id, "title": {"runs": [{"text": id}]}, "lengthSeconds": "60",
    }})
}

#[tokio::test]
async fn a_playlist_is_read_to_its_end() {
    let upstream = Upstream::start(|asked: &Asked| {
        if asked.json()["continuation"] == "more" {
            let items = json!({"continuationItems": [listed("b")]});
            let actions = json!([{"appendContinuationItemsAction": items}]);
            return answer(200, json!({"onResponseReceivedActions": actions}));
        }
        let more = json!({"continuationItemRenderer": {
            "continuationEndpoint": {"continuationCommand": {"token": "more"}},
        }});
        let list = json!({"playlistVideoListRenderer": {"contents": [listed("a"), more]}});
        let section = json!({"itemSectionRenderer": {"contents": [list]}});
        let content = json!({"sectionListRenderer": {"contents": [section]}});
        let tab = json!({"tabRenderer": {"selected": true, "content": content}});
        answer(
            200,
            json!({
                "metadata": {"playlistMetadataRenderer": {"title": "Networks"}},
                "contents": {"twoColumnBrowseResultsRenderer": {"tabs": [tab]}},
            }),
        )
    })
    .await;
    let playlist = client(&upstream)
        .fetch_playlist("PL0123456789")
        .await
        .unwrap();
    assert_eq!(
        (playlist.title.as_str(), playlist.channel),
        ("Networks", None)
    );
    let ids: Vec<&str> = playlist
        .videos
        .iter()
        .map(|v| v.video_id.as_str())
        .collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(playlist.videos[0].duration_s, Some(60));
    assert_eq!(upstream.asked()[0].json()["browseId"], "VLPL0123456789");
}

#[tokio::test]
async fn a_missing_playlist_is_told_from_an_outage() {
    let alert = |text: &str| json!({"alerts": [{"alertRenderer": {"type": "ERROR", "text": {"simpleText": text}}}]});
    let upstream = Upstream::answering(200, alert("The playlist does not exist.")).await;
    let missing = client(&upstream).fetch_playlist("PL0123456789").await;
    let reason = "playlist PL0123456789 does not exist or is private";
    assert_eq!(
        missing,
        Err(YouTubeError::PlaylistNotFound(reason.to_owned()))
    );

    let upstream = Upstream::answering(200, alert("Unknown error.")).await;
    let failed = client(&upstream).fetch_playlist("PL0123456789").await;
    assert!(matches!(failed, Err(YouTubeError::Unavailable(_))));
}

/// Compares with what the Python service got for the same videos, saved in the file that
/// `YOUTUBE_EXPECTED` names. `tools/youtube_expected.py` writes it.
#[tokio::test]
#[ignore = "asks the real YouTube"]
async fn live_answers_match() {
    let file = std::env::var("YOUTUBE_EXPECTED").unwrap();
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let client = YouTubeClient::new(http(), "https://www.youtube.com");
    for (id, expected) in expected.as_object().unwrap() {
        if let Some(text) = expected["text"].as_str() {
            let language = expected["language"].as_str().unwrap();
            let found = client.fetch_transcript(id, language).await.unwrap();
            assert_eq!(
                (found.language.as_str(), found.text.as_str()),
                (language, text)
            );
        } else {
            let found = client.fetch_playlist(id).await.unwrap();
            assert_eq!(expected["title"], found.title);
            assert_eq!(expected["channel"], json!(found.channel));
            let videos: Vec<Value> = found
                .videos
                .iter()
                .map(|v| json!({"video_id": v.video_id, "title": v.title, "duration_s": v.duration_s}))
                .collect();
            assert_eq!(expected["videos"], json!(videos));
        }
    }
}
