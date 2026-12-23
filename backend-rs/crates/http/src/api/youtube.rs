//! Transcripts and playlists. Callers must be authenticated, so that this is no anonymous proxy.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_application::youtube as use_cases;
use cyberdyne_domain::youtube::{YouTubeError, playlist_url, video_url};
use serde::{Deserialize, Serialize};

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/youtube/transcript", get(transcript))
        .route("/api/v1/youtube/playlist", get(playlist))
}

#[derive(Deserialize)]
struct ByVideo {
    video: String,
    lang: Option<String>,
}

#[derive(Deserialize)]
struct ByPlaylist {
    playlist: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TranscriptResponse {
    video_id: String,
    url: String,
    language: String,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VideoView {
    video_id: String,
    url: String,
    title: String,
    duration_s: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaylistResponse {
    playlist_id: String,
    url: String,
    title: String,
    channel: Option<String>,
    videos: Vec<VideoView>,
}

impl From<YouTubeError> for ApiError {
    fn from(error: YouTubeError) -> Self {
        let detail = error.to_string();
        match error {
            YouTubeError::InvalidReference(_) => Self::unprocessable(detail),
            YouTubeError::VideoNotFound(_)
            | YouTubeError::TranscriptUnavailable(_)
            | YouTubeError::PlaylistNotFound(_) => Self::not_found(detail),
            YouTubeError::Unavailable(_) => Self::new(StatusCode::SERVICE_UNAVAILABLE, detail),
        }
    }
}

async fn transcript(
    State(state): State<AppState>,
    Authenticated(_): Authenticated,
    input: Input<Nothing, ByVideo>,
) -> Result<Json<TranscriptResponse>, ApiError> {
    let ByVideo { video, lang } = input.query;
    let content = state.youtube.as_ref();
    let found = use_cases::transcript(content, &video, lang.as_deref().unwrap_or("en")).await?;
    Ok(Json(TranscriptResponse {
        url: video_url(&found.video_id),
        video_id: found.video_id,
        language: found.language,
        text: found.text,
    }))
}

async fn playlist(
    State(state): State<AppState>,
    Authenticated(_): Authenticated,
    input: Input<Nothing, ByPlaylist>,
) -> Result<Json<PlaylistResponse>, ApiError> {
    let found = use_cases::playlist(state.youtube.as_ref(), &input.query.playlist).await?;
    let videos = found.videos.into_iter().map(|video| VideoView {
        url: video_url(&video.video_id),
        video_id: video.video_id,
        title: video.title,
        duration_s: video.duration_s,
    });
    Ok(Json(PlaylistResponse {
        url: playlist_url(&found.playlist_id),
        playlist_id: found.playlist_id,
        title: found.title,
        channel: found.channel,
        videos: videos.collect(),
    }))
}
