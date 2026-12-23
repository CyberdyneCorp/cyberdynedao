//! Public YouTube content over the endpoints its own pages and applications use. There is no
//! official API for transcripts, and the official one for playlists needs a key.
//!
//! YouTube changes these answers now and then, and refuses data centers at times: whatever is
//! not understood is reported as YouTube being unavailable, never as missing content.

mod playlist;
mod transcript;

use async_trait::async_trait;
use cyberdyne_domain::python_json::to_str;
use cyberdyne_domain::youtube::{Playlist, VideoTranscript, YouTubeContent, YouTubeError};
use reqwest::{Client, RequestBuilder};
use serde_json::{Value, json};

use crate::web::{self, Answer};
use playlist::Listing;
use transcript::Problem;

const IP_BLOCKED: &str = "YouTube is blocking requests from this IP";

pub struct YouTubeClient {
    http: Client,
    base_url: String,
}

impl YouTubeClient {
    pub fn new(http: Client, base_url: &str) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
        }
    }

    async fn watch_page(
        &self,
        video_id: &str,
        consent: Option<&str>,
    ) -> Result<String, YouTubeError> {
        let mut request = self
            .http
            .get(format!("{}/watch", self.base_url))
            .query(&[("v", video_id)])
            .header("accept-language", "en-US");
        if let Some(consent) = consent {
            request = request.header("cookie", format!("CONSENT=YES+{consent}"));
        }
        Ok(fetch(request).await?.text)
    }

    /// The key of the page's own API calls. In some regions the page first asks for consent.
    async fn api_key(&self, video_id: &str) -> Result<String, YouTubeError> {
        let mut page = self.watch_page(video_id, None).await?;
        if transcript::asks_consent(&page) {
            let token = transcript::consent_token(&page)
                .ok_or_else(|| unavailable("the consent form is not readable"))?;
            page = self.watch_page(video_id, Some(&token)).await?;
        }
        transcript::api_key(&page).ok_or_else(|| {
            unavailable(if page.contains(r#"class="g-recaptcha""#) {
                IP_BLOCKED
            } else {
                "the video page is not readable"
            })
        })
    }

    /// Data as the Android application gets it, whose caption links need no proof of origin.
    async fn player(&self, video_id: &str) -> Result<Value, YouTubeError> {
        let key = self.api_key(video_id).await?;
        let body = json!({
            "context": {"client": {"clientName": "ANDROID", "clientVersion": "20.10.38"}},
            "videoId": video_id,
        });
        let request = self
            .http
            .post(format!("{}/youtubei/v1/player", self.base_url))
            .query(&[("key", key)])
            .header("accept-language", "en-US")
            .json(&body);
        read_json(&fetch(request).await?)
    }

    async fn browse(
        &self,
        query: (&str, &str),
        params: Option<&str>,
    ) -> Result<Value, YouTubeError> {
        let mut body = json!({
            "context": {
                "client": {"clientName": "WEB", "clientVersion": "2.20260114.08.00", "hl": "en"},
            },
        });
        body[query.0] = json!(query.1);
        if let Some(params) = params {
            body["params"] = json!(params);
        }
        let request = self
            .http
            .post(format!("{}/youtubei/v1/browse", self.base_url))
            .query(&[("prettyPrint", "false")])
            .json(&body);
        read_json(&fetch(request).await?)
    }
}

fn unavailable(reason: &str) -> YouTubeError {
    YouTubeError::Unavailable(format!("could not reach YouTube: {reason}"))
}

async fn fetch(request: RequestBuilder) -> Result<Answer, YouTubeError> {
    let answer = web::send(request)
        .await
        .map_err(|error| unavailable(&error.repr()))?;
    match answer.status.as_u16() {
        429 => Err(unavailable(IP_BLOCKED)),
        status if status >= 400 => Err(unavailable(&format!("it answered {status}"))),
        _ => Ok(answer),
    }
}

fn read_json(answer: &Answer) -> Result<Value, YouTubeError> {
    answer
        .json()
        .map_err(|_| unavailable("its answer is not readable"))
}

#[async_trait]
impl YouTubeContent for YouTubeClient {
    async fn fetch_transcript(
        &self,
        video_id: &str,
        language: &str,
    ) -> Result<VideoTranscript, YouTubeError> {
        let mut languages = vec![language];
        if language != "en" {
            languages.push("en");
        }
        let player = self.player(video_id).await?;
        let track =
            transcript::choose_track(&player, &languages).map_err(|problem| match problem {
                Problem::NoCaptions => YouTubeError::TranscriptUnavailable(format!(
                    "no transcript available for video {video_id} in {}",
                    to_str(&json!(languages))
                )),
                Problem::NoVideo => YouTubeError::VideoNotFound(format!(
                    "video {video_id} does not exist or is private"
                )),
                Problem::Refused(reason) => unavailable(&reason),
            })?;
        let captions = self
            .http
            .get(self.reachable(&track.url))
            .header("accept-language", "en-US");
        let captions = fetch(captions).await?;
        let text = transcript::captions_text(&captions.text)
            .ok_or_else(|| unavailable("the captions are not readable"))?;
        Ok(VideoTranscript {
            video_id: video_id.to_owned(),
            language: track.language,
            text,
        })
    }

    async fn fetch_playlist(&self, playlist_id: &str) -> Result<Playlist, YouTubeError> {
        const WITH_UNAVAILABLE_VIDEOS: &str = "wgYCCAA=";
        let browse_id = format!("VL{playlist_id}");
        let first = ("browseId", browse_id.as_str());
        let page = self.browse(first, Some(WITH_UNAVAILABLE_VIDEOS)).await?;
        if let Some(alert) = playlist::error_alert(&page) {
            return Err(playlist::explain(playlist_id, &alert));
        }
        let mut listing = Listing::default();
        listing.read_first(&page);
        while let Some(token) = listing.next_page() {
            let page = self.browse(("continuation", &token), None).await?;
            listing.read_continuation(&page);
        }
        Ok(Playlist {
            playlist_id: playlist_id.to_owned(),
            title: playlist::title(&page).unwrap_or_else(|| playlist_id.to_owned()),
            channel: playlist::channel(&page),
            videos: listing.videos,
        })
    }
}

impl YouTubeClient {
    /// Caption links are absolute; a relative one is on the same host.
    fn reachable(&self, url: &str) -> String {
        if url.starts_with('/') {
            format!("{}{url}", self.base_url)
        } else {
            url.to_owned()
        }
    }
}
