//! Client of Cyberflies, which records and transcribes meetings.

use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_domain::meetings::{MeetingDetail, MeetingSummary, Meetings, MeetingsError};
use reqwest::{Method, Response, StatusCode, Url};
use serde_json::{Value, json};

/// Asking runs an agent over the transcripts, which is slow.
const TIMEOUT: Duration = Duration::from_secs(60);
const MAX_ERROR_CHARS: usize = 240;

pub struct CyberfliesClient {
    http: reqwest::Client,
    base_url: String,
}

fn failure(error: impl std::fmt::Display) -> MeetingsError {
    MeetingsError(error.to_string())
}

/// The first of these fields that has a value.
fn text(value: &Value, fields: &[&str]) -> String {
    fields
        .iter()
        .map(|field| match &value[*field] {
            Value::Null => String::new(),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        })
        .find(|text| !text.is_empty())
        .unwrap_or_default()
}

impl CyberfliesClient {
    pub fn new(http: reqwest::Client, base_url: &str) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
        }
    }

    fn url(&self, path: &str) -> Result<Url, MeetingsError> {
        Url::parse(&format!("{}{path}", self.base_url)).map_err(failure)
    }

    async fn send(
        &self,
        method: Method,
        url: Url,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> Result<Response, MeetingsError> {
        let mut request = self
            .http
            .request(method, url)
            .header("accept", "application/json")
            .header("content-type", "application/json")
            .timeout(TIMEOUT);
        if let Some(bearer) = bearer.filter(|bearer| !bearer.is_empty()) {
            request = request.bearer_auth(bearer);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }
        request.send().await.map_err(failure)
    }

    async fn read(&self, response: Response) -> Result<Value, MeetingsError> {
        let status = response.status();
        if status.is_client_error() || status.is_server_error() {
            let url = response.url().to_string();
            let path = url.strip_prefix(&self.base_url).unwrap_or(&url);
            let body = response.text().await.unwrap_or_default();
            let start: String = body.chars().take(MAX_ERROR_CHARS).collect();
            let status = status.as_u16();
            return Err(MeetingsError(format!(
                "cyberflies {path} {status}: {start}"
            )));
        }
        response.json().await.map_err(failure)
    }
}

fn summary(recording: &Value) -> MeetingSummary {
    let id = text(recording, &["id"]);
    let headline = match text(&recording["summary"], &["headline"]) {
        none if none.is_empty() => {
            format!("Recording {}", id.chars().take(8).collect::<String>())
        }
        headline => headline,
    };
    MeetingSummary {
        headline,
        status: text(recording, &["status"]),
        created_at: text(recording, &["captured_at", "created_at"]),
        id,
    }
}

fn detail(recording: &Value) -> MeetingDetail {
    let (summary, transcription) = (&recording["summary"], &recording["transcription"]);
    let bullets = summary["bullets"].as_array().into_iter().flatten();
    MeetingDetail {
        id: text(recording, &["id"]),
        headline: text(summary, &["headline"]),
        r#abstract: text(summary, &["abstract"]),
        bullets: bullets
            .map(|bullet| {
                bullet
                    .as_str()
                    .map_or_else(|| bullet.to_string(), str::to_owned)
            })
            .collect(),
        transcript: text(transcription, &["text"]),
        status: text(recording, &["status"]),
        created_at: text(recording, &["captured_at", "created_at"]),
        word_count: transcription["word_count"].as_i64().unwrap_or_default(),
        duration_seconds: transcription["duration_seconds"].as_f64(),
    }
}

#[async_trait]
impl Meetings for CyberfliesClient {
    async fn ask(&self, question: &str, bearer: Option<&str>) -> Result<String, MeetingsError> {
        let url = self.url("/api/v1/chat")?;
        let body = json!({ "messages": [{ "role": "user", "content": question }] });
        let answer = self.send(Method::POST, url, bearer, Some(body)).await?;
        let answer = self.read(answer).await?;
        Ok(text(&answer, &["reply"]))
    }

    async fn list(&self, bearer: Option<&str>) -> Result<Vec<MeetingSummary>, MeetingsError> {
        let url = self.url("/api/v1/recordings?limit=50")?;
        let page = self.send(Method::GET, url, bearer, None).await?;
        let page = self.read(page).await?;
        let recordings = page["items"].as_array().into_iter().flatten();
        Ok(recordings
            .filter(|recording| recording.is_object())
            .map(summary)
            .collect())
    }

    async fn get(
        &self,
        id: &str,
        bearer: Option<&str>,
    ) -> Result<Option<MeetingDetail>, MeetingsError> {
        let mut url = self.url("/api/v1/recordings")?;
        // Escapes the id, which a language model chose, so that it cannot name another path.
        url.path_segments_mut()
            .map_err(|()| failure("cyberflies has an unusable URL"))?
            .push(id);
        let response = self.send(Method::GET, url, bearer, None).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Ok(Some(detail(&self.read(response).await?)))
    }
}
