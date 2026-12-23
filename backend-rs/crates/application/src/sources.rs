//! Tools both assistants have for the world outside: web search and YouTube.

use std::sync::{Arc, LazyLock};

use cyberdyne_domain::ai_chat::llm::ToolSchema;
use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::text::head;
use cyberdyne_domain::websearch::{DEFAULT_RESULTS, SearchError, WebSearch};
use cyberdyne_domain::youtube::{YouTubeContent, YouTubeError, playlist_url, video_url};
use serde_json::{Value, json};

use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal, tool_schemas};
use crate::{websearch, youtube};

// Results are fed back to the model, so they must stay small.
const MAX_TRANSCRIPT_CHARS: usize = 8000;
const MAX_PLAYLIST_VIDEOS: usize = 100;
const MAX_SEARCH_RESULTS: usize = 10;

pub static SOURCE_TOOLS: LazyLock<Vec<ToolSchema>> =
    LazyLock::new(|| tool_schemas(include_str!("sources/tools.json")));

#[derive(Clone)]
pub struct Sources {
    /// `None` when no search engine is configured.
    pub web_search: Option<Arc<dyn WebSearch>>,
    pub youtube: Arc<dyn YouTubeContent>,
}

impl Sources {
    /// `None` when the tool is not one of these.
    pub async fn run(&self, tool: &str, arguments: &Arguments) -> Option<ToolOutcome> {
        Some(match tool {
            "web_search" => self.web_search(arguments).await,
            "youtube_transcript" => self.transcript(arguments).await,
            "youtube_playlist" => self.playlist(arguments).await,
            _ => return None,
        })
    }

    async fn web_search(&self, arguments: &Arguments) -> ToolOutcome {
        let query = arguments.loose_text("query")?;
        let count = result_count(arguments.get("num_results")?);
        let found = websearch::search(self.web_search.as_deref(), &query, count).await;
        let found = match found {
            Ok(found) => found,
            Err(SearchError::EmptyQuery) => return refusal("empty query"),
            Err(SearchError::Unconfigured) => return refusal("web search is not configured"),
            Err(SearchError::Provider(reason)) => {
                return refusal(&format!("search engine error: {reason}"));
            }
        };
        let results: Vec<Value> = found
            .results
            .iter()
            .take(MAX_SEARCH_RESULTS)
            .map(|r| json!({"title": r.title, "url": r.url, "snippet": r.snippet}))
            .collect();
        Ok(json!({"query": found.query, "answer": found.answer, "results": results}))
    }

    async fn transcript(&self, arguments: &Arguments) -> ToolOutcome {
        let video = arguments.loose_text("video")?;
        let language = arguments.loose_text("lang")?;
        let found = match youtube::transcript(self.youtube.as_ref(), &video, &language).await {
            Ok(found) => found,
            Err(error) => return explain(&error, "not a valid YouTube video URL or id"),
        };
        let text = head(&found.text, MAX_TRANSCRIPT_CHARS);
        Ok(json!({
            "videoId": found.video_id,
            "url": video_url(&found.video_id),
            "language": found.language,
            "text": text,
            "truncated": text.len() < found.text.len(),
        }))
    }

    async fn playlist(&self, arguments: &Arguments) -> ToolOutcome {
        let playlist = arguments.loose_text("playlist")?;
        let found = match youtube::playlist(self.youtube.as_ref(), &playlist).await {
            Ok(found) => found,
            Err(error) => return explain(&error, "not a valid YouTube playlist URL or id"),
        };
        let videos: Vec<Value> = found
            .videos
            .iter()
            .take(MAX_PLAYLIST_VIDEOS)
            .map(|video| json!({"title": video.title, "url": video_url(&video.video_id)}))
            .collect();
        Ok(json!({
            "playlistId": found.playlist_id,
            "url": playlist_url(&found.playlist_id),
            "title": found.title,
            "channel": found.channel,
            "videoCount": found.videos.len(),
            "videos": videos,
        }))
    }
}

fn explain(error: &YouTubeError, invalid: &str) -> Result<Value, ToolFailure> {
    refusal(match error {
        YouTubeError::InvalidReference(_) => invalid,
        YouTubeError::VideoNotFound(_) | YouTubeError::TranscriptUnavailable(_) => {
            "no transcript available for that video"
        }
        YouTubeError::PlaylistNotFound(_) => "playlist not found or private",
        YouTubeError::Unavailable(_) => "could not reach YouTube (try again later)",
    })
}

/// Models send numbers as text too. Anything but plain digits is the default.
fn result_count(asked: Option<&Value>) -> i64 {
    match asked {
        Some(Value::Number(number)) => number.as_i64().filter(|count| *count >= 0),
        Some(Value::String(text)) if text.bytes().all(|b| b.is_ascii_digit()) => text.parse().ok(),
        _ => None,
    }
    .unwrap_or(DEFAULT_RESULTS)
}
