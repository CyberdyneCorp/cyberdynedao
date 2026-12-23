//! Google results through SERPAPI.

use async_trait::async_trait;
use cyberdyne_domain::python_json::to_str;
use cyberdyne_domain::text::head;
use cyberdyne_domain::websearch::{SearchError, SearchResponse, SearchResult, WebSearch};
use reqwest::Client;
use serde_json::Value;

use crate::settings::Secret;
use crate::web::{self, Answer, is_truthy, items, optional_text, text};

pub struct SerpApi {
    http: Client,
    base_url: String,
    api_key: Secret,
}

impl SerpApi {
    pub fn new(http: Client, base_url: &str, api_key: Secret) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key,
        }
    }
}

/// A bad key or an exhausted plan is explained in an `error` field.
fn refusal(answer: &Answer) -> String {
    let explained = answer
        .json()
        .ok()
        .and_then(|body| optional_text(&body, "error"));
    explained.unwrap_or_else(|| head(&answer.text, 200).to_owned())
}

fn result_from((index, entry): (usize, &Value)) -> Option<SearchResult> {
    Some(SearchResult {
        url: optional_text(entry, "link")?,
        position: entry["position"]
            .as_i64()
            .filter(|position| *position != 0)
            .unwrap_or(index as i64 + 1),
        title: text(entry, "title"),
        snippet: text(entry, "snippet"),
        source: optional_text(entry, "source").unwrap_or_else(|| text(entry, "displayed_link")),
    })
}

/// Answer boxes come in several shapes.
fn direct_answer(body: &Value) -> Option<String> {
    ["answer", "snippet", "result"]
        .into_iter()
        .filter_map(|field| body["answer_box"][field].as_str())
        .map(str::trim)
        .find(|answer| !answer.is_empty())
        .map(str::to_owned)
}

#[async_trait]
impl WebSearch for SerpApi {
    async fn search(&self, query: &str, num_results: i64) -> Result<SearchResponse, SearchError> {
        let request = self
            .http
            .get(format!("{}/search.json", self.base_url))
            .query(&[
                ("engine", "google"),
                ("q", query),
                ("num", &num_results.to_string()),
                ("api_key", self.api_key.expose()),
                ("hl", "en"),
            ]);
        let answer = web::send(request)
            .await
            .map_err(|error| SearchError::Provider(format!("could not reach SERPAPI: {error}")))?;
        if answer.failed() {
            return Err(SearchError::Provider(format!(
                "SERPAPI error {}: {}",
                answer.status.as_u16(),
                refusal(&answer)
            )));
        }
        let body = answer
            .json()
            .map_err(|error| SearchError::Provider(format!("SERPAPI error: {error}")))?;
        if is_truthy(&body["error"]) {
            let reason = to_str(&body["error"]);
            return Err(SearchError::Provider(format!("SERPAPI error: {reason}")));
        }
        Ok(SearchResponse {
            query: query.to_owned(),
            results: items(&body["organic_results"])
                .iter()
                .enumerate()
                .filter_map(result_from)
                .collect(),
            answer: direct_answer(&body),
        })
    }
}
