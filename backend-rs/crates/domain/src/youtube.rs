//! Public YouTube content: transcripts and playlist listings.

use std::sync::LazyLock;

use async_trait::async_trait;
use regex::Regex;

use crate::text::quoted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoTranscript {
    pub video_id: String,
    /// The language found, which may not be the one asked for.
    pub language: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistVideo {
    pub video_id: String,
    pub title: String,
    pub duration_s: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub playlist_id: String,
    pub title: String,
    pub channel: Option<String>,
    pub videos: Vec<PlaylistVideo>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum YouTubeError {
    #[error("{0}")]
    InvalidReference(String),
    /// The video exists, without captions in the wanted languages.
    #[error("{0}")]
    TranscriptUnavailable(String),
    #[error("{0}")]
    VideoNotFound(String),
    #[error("{0}")]
    PlaylistNotFound(String),
    /// YouTube is unreachable or throttling: worth retrying.
    #[error("{0}")]
    Unavailable(String),
}

#[async_trait]
pub trait YouTubeContent: Send + Sync {
    async fn fetch_transcript(
        &self,
        video_id: &str,
        language: &str,
    ) -> Result<VideoTranscript, YouTubeError>;
    async fn fetch_playlist(&self, playlist_id: &str) -> Result<Playlist, YouTubeError>;
}

#[allow(clippy::unwrap_used, reason = "the patterns are constants")]
fn pattern(text: &str) -> Regex {
    Regex::new(text).unwrap()
}

static VIDEO_URL: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?:youtube\.com/(?:watch\?(?:.*&)?v=|embed/|shorts/|live/)|youtu\.be/)([A-Za-z0-9_-]{11})",
    )
});
static PLAYLIST_URL: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"[?&]list=([A-Za-z0-9_-]{12,64})"));

fn is_id(text: &str, lengths: std::ops::RangeInclusive<usize>) -> bool {
    lengths.contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Accepts watch, embed, shorts, live and short links, and bare ids.
pub fn parse_video_id(reference: &str) -> Result<String, YouTubeError> {
    parse(reference, "video", &VIDEO_URL, 11..=11)
}

/// Accepts any link carrying `list=`, and bare ids.
pub fn parse_playlist_id(reference: &str) -> Result<String, YouTubeError> {
    parse(reference, "playlist", &PLAYLIST_URL, 12..=64)
}

fn parse(
    reference: &str,
    kind: &str,
    url: &Regex,
    id_lengths: std::ops::RangeInclusive<usize>,
) -> Result<String, YouTubeError> {
    let trimmed = reference.trim();
    if trimmed.is_empty() {
        let detail = format!("empty {kind} reference");
        return Err(YouTubeError::InvalidReference(detail));
    }
    if let Some(id) = url.captures(trimmed).and_then(|found| found.get(1)) {
        return Ok(id.as_str().to_owned());
    }
    if is_id(trimmed, id_lengths) {
        return Ok(trimmed.to_owned());
    }
    Err(YouTubeError::InvalidReference(format!(
        "not a YouTube {kind} URL or id: {}",
        quoted(reference)
    )))
}

pub fn video_url(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={video_id}")
}

pub fn playlist_url(playlist_id: &str) -> String {
    format!("https://www.youtube.com/playlist?list={playlist_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIDEO: &str = "dQw4w9WgXcQ";
    const PLAYLIST: &str = "PLQ-uHSnFig5M9fW16o2l35jrfdsxGknNB";

    #[test]
    fn videos_are_found_in_links() {
        for reference in [
            "dQw4w9WgXcQ",
            "  dQw4w9WgXcQ  ",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/watch?list=PL123&v=dQw4w9WgXcQ&t=42",
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ",
        ] {
            assert_eq!(
                parse_video_id(reference),
                Ok(VIDEO.to_owned()),
                "{reference}"
            );
        }
        for reference in [
            "",
            "  ",
            "short",
            "https://vimeo.com/123456789",
            "dQw4w9WgXcQQ",
        ] {
            assert!(parse_video_id(reference).is_err(), "{reference}");
        }
    }

    #[test]
    fn playlists_are_found_in_links() {
        for reference in [
            PLAYLIST.to_owned(),
            format!("https://www.youtube.com/playlist?list={PLAYLIST}"),
            format!("https://www.youtube.com/watch?v={VIDEO}&list={PLAYLIST}&index=2"),
        ] {
            assert_eq!(
                parse_playlist_id(&reference),
                Ok(PLAYLIST.to_owned()),
                "{reference}"
            );
        }
        for reference in ["", "PL123", "https://www.youtube.com/watch?v=dQw4w9WgXcQ"] {
            assert!(parse_playlist_id(reference).is_err(), "{reference}");
        }
    }

    #[test]
    fn refusals_quote_what_was_sent() {
        let refused = parse_video_id(" it's ").unwrap_err();
        assert_eq!(
            refused.to_string(),
            "not a YouTube video URL or id: \" it's \""
        );
    }
}
