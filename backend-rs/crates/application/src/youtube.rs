//! Transcripts and playlists, by any link or id a person may paste.

use cyberdyne_domain::youtube::{
    Playlist, VideoTranscript, YouTubeContent, YouTubeError, parse_playlist_id, parse_video_id,
};

const DEFAULT_LANGUAGE: &str = "en";

pub async fn transcript(
    content: &dyn YouTubeContent,
    reference: &str,
    language: &str,
) -> Result<VideoTranscript, YouTubeError> {
    let video_id = parse_video_id(reference)?;
    let language = match language.trim() {
        "" => DEFAULT_LANGUAGE,
        language => language,
    };
    content.fetch_transcript(&video_id, language).await
}

pub async fn playlist(
    content: &dyn YouTubeContent,
    reference: &str,
) -> Result<Playlist, YouTubeError> {
    content.fetch_playlist(&parse_playlist_id(reference)?).await
}
