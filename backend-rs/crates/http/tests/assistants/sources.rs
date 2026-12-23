//! Web search and YouTube.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::http::StatusCode;
use cyberdyne_domain::websearch::{SearchError, SearchResponse, SearchResult, WebSearch};
use cyberdyne_domain::youtube::{
    Playlist, PlaylistVideo, VideoTranscript, YouTubeContent, YouTubeError,
};
use cyberdyne_http::AppState;
use cyberdyne_testkit::{Client, with_state};
use serde_json::json;

const VIDEO: &str = "dQw4w9WgXcQ";
const PLAYLIST: &str = "PLQ-uHSnFig5M9fW16o2l35jrfdsxGknNB";

#[derive(Default)]
struct Search {
    asked: Mutex<Vec<(String, i64)>>,
    fails: bool,
}

#[async_trait]
impl WebSearch for Search {
    async fn search(&self, query: &str, count: i64) -> Result<SearchResponse, SearchError> {
        self.asked.lock().unwrap().push((query.to_owned(), count));
        if self.fails {
            return Err(SearchError::Provider("quota exhausted".to_owned()));
        }
        Ok(SearchResponse {
            query: query.to_owned(),
            answer: Some("a direct answer".to_owned()),
            results: vec![SearchResult {
                position: 1,
                title: "Result One".to_owned(),
                url: "https://one.example".to_owned(),
                snippet: "snippet one".to_owned(),
                source: "one.example".to_owned(),
            }],
        })
    }
}

/// Answers everything, or fails with this error.
struct YouTube(Option<YouTubeError>);

#[async_trait]
impl YouTubeContent for YouTube {
    async fn fetch_transcript(
        &self,
        video_id: &str,
        language: &str,
    ) -> Result<VideoTranscript, YouTubeError> {
        self.0.clone().map_or(Ok(()), Err)?;
        Ok(VideoTranscript {
            video_id: video_id.to_owned(),
            language: language.to_owned(),
            text: "hello world".to_owned(),
        })
    }

    async fn fetch_playlist(&self, playlist_id: &str) -> Result<Playlist, YouTubeError> {
        self.0.clone().map_or(Ok(()), Err)?;
        Ok(Playlist {
            playlist_id: playlist_id.to_owned(),
            title: "Startup School".to_owned(),
            channel: Some("Y Combinator".to_owned()),
            videos: vec![PlaylistVideo {
                video_id: VIDEO.to_owned(),
                title: "Talk".to_owned(),
                duration_s: Some(1099),
            }],
        })
    }
}

/// Statuses of these paths, for a signed-in caller.
async fn statuses(client: &Client, paths: &[&str]) -> Vec<u16> {
    let client = client.with_token("service:bot");
    let mut found = Vec::new();
    for path in paths {
        found.push(client.get(path).await.status.as_u16());
    }
    found
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn searches_the_web() {
    let engine = Arc::new(Search::default());
    let asked = engine.clone();
    with_state(
        |state| state.web_search = Some(engine),
        |client, _| async move {
            let anonymous = client.get("/api/v1/search?q=hi").await;
            assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
            let refused = [
                "/api/v1/search",
                "/api/v1/search?q=x&num=99",
                "/api/v1/search?q=%20",
            ];
            assert_eq!(statuses(&client, &refused).await, [422, 422, 422]);
            let caller = client.with_token("service:bot");
            let found = caller.get("/api/v1/search?q=%20cyberdyne&num=5").await;
            assert_eq!(
                found.json(),
                json!({
                    "query": "cyberdyne", "answer": "a direct answer",
                    "results": [{
                        "position": 1, "title": "Result One", "url": "https://one.example",
                        "snippet": "snippet one", "source": "one.example",
                    }],
                })
            );
            assert_eq!(*asked.asked.lock().unwrap(), [("cyberdyne".to_owned(), 5)]);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn search_is_unavailable_without_an_engine_or_when_it_fails() {
    with_state(
        |_| {},
        |client, _| async move {
            assert_eq!(statuses(&client, &["/api/v1/search?q=x"]).await, [503]);
        },
    )
    .await;
    let failing = Search {
        fails: true,
        ..Search::default()
    };
    with_state(
        |state| state.web_search = Some(Arc::new(failing)),
        |client, _| async move {
            assert_eq!(statuses(&client, &["/api/v1/search?q=x"]).await, [503]);
        },
    )
    .await;
}

fn youtube(error: Option<YouTubeError>) -> impl FnOnce(&mut AppState) {
    move |state| state.youtube = Arc::new(YouTube(error))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn reads_transcripts_and_playlists() {
    with_state(youtube(None), |client, _| async move {
        let video = "/api/v1/youtube/transcript?video=";
        let list = "/api/v1/youtube/playlist?playlist=";
        for path in [format!("{video}{VIDEO}"), format!("{list}{PLAYLIST}")] {
            assert_eq!(client.get(&path).await.status, StatusCode::UNAUTHORIZED);
        }
        let refused = [
            "/api/v1/youtube/transcript?video=https://vimeo.com/12345",
            "/api/v1/youtube/transcript?video=dQw4w9WgXcQ&lang=123456789",
            "/api/v1/youtube/playlist?playlist=nope",
        ];
        assert_eq!(statuses(&client, &refused).await, [422, 422, 422]);

        let caller = client.with_token("service:bot");
        let watch = format!("https://www.youtube.com/watch?v={VIDEO}");
        let path = format!("{video}https://youtu.be/{VIDEO}&lang=pt-BR");
        assert_eq!(
            caller.get(&path).await.json(),
            json!({
                "videoId": VIDEO, "url": watch, "language": "pt-BR", "text": "hello world",
            })
        );
        let link = format!("https://www.youtube.com/playlist?list={PLAYLIST}");
        assert_eq!(
            caller.get(&format!("{list}{link}")).await.json(),
            json!({
                "playlistId": PLAYLIST, "url": link, "title": "Startup School",
                "channel": "Y Combinator",
                "videos": [{"videoId": VIDEO, "url": watch, "title": "Talk", "durationS": 1099}],
            })
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn youtube_failures_have_their_own_statuses() {
    let transcript = "/api/v1/youtube/transcript?video=dQw4w9WgXcQ";
    let playlist = "/api/v1/youtube/playlist?playlist=PLQ-uHSnFig5M9fW16o2l35jrfdsxGknNB";
    let reason = || "gone".to_owned();
    for (error, path, status) in [
        (
            YouTubeError::TranscriptUnavailable(reason()),
            transcript,
            404,
        ),
        (YouTubeError::VideoNotFound(reason()), transcript, 404),
        (YouTubeError::Unavailable(reason()), transcript, 503),
        (YouTubeError::PlaylistNotFound(reason()), playlist, 404),
        (YouTubeError::Unavailable(reason()), playlist, 503),
    ] {
        with_state(youtube(Some(error)), |client, _| async move {
            assert_eq!(statuses(&client, &[path]).await, [status]);
        })
        .await;
    }
}
