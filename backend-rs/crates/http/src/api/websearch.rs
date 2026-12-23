//! Open-web search. Callers must be authenticated, so that this is no anonymous proxy.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_application::websearch as use_cases;
use cyberdyne_domain::websearch::{DEFAULT_RESULTS, SearchError};
use serde::{Deserialize, Serialize};

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/search", get(search))
}

#[derive(Deserialize)]
struct Search {
    q: String,
    num: Option<i64>,
}

#[derive(Serialize)]
struct ResultView {
    position: i64,
    title: String,
    url: String,
    snippet: String,
    source: String,
}

#[derive(Serialize)]
struct SearchView {
    query: String,
    answer: Option<String>,
    results: Vec<ResultView>,
}

impl From<SearchError> for ApiError {
    fn from(error: SearchError) -> Self {
        let detail = error.to_string();
        match error {
            SearchError::EmptyQuery => Self::unprocessable(detail),
            SearchError::Unconfigured | SearchError::Provider(_) => {
                Self::new(StatusCode::SERVICE_UNAVAILABLE, detail)
            }
        }
    }
}

async fn search(
    State(state): State<AppState>,
    Authenticated(_): Authenticated,
    input: Input<Nothing, Search>,
) -> Result<Json<SearchView>, ApiError> {
    let Search { q, num } = input.query;
    let provider = state.web_search.as_deref();
    let found = use_cases::search(provider, &q, num.unwrap_or(DEFAULT_RESULTS)).await?;
    let results = found.results.into_iter().map(|result| ResultView {
        position: result.position,
        title: result.title,
        url: result.url,
        snippet: result.snippet,
        source: result.source,
    });
    Ok(Json(SearchView {
        query: found.query,
        answer: found.answer,
        results: results.collect(),
    }))
}
