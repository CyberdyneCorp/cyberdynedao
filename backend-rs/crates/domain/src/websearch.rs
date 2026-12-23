//! Open-web search.

use async_trait::async_trait;

pub const DEFAULT_RESULTS: i64 = 10;
const MIN_RESULTS: i64 = 1;
const MAX_RESULTS: i64 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub position: i64,
    pub title: String,
    pub url: String,
    pub snippet: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResponse {
    pub query: String,
    pub results: Vec<SearchResult>,
    /// The engine's direct answer, when it has one.
    pub answer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SearchError {
    #[error("query cannot be empty")]
    EmptyQuery,
    #[error("web search is not configured (SERPAPI_KEY not set)")]
    Unconfigured,
    #[error("{0}")]
    Provider(String),
}

#[async_trait]
pub trait WebSearch: Send + Sync {
    async fn search(&self, query: &str, num_results: i64) -> Result<SearchResponse, SearchError>;
}

pub fn clamp_num_results(num: i64) -> i64 {
    num.clamp(MIN_RESULTS, MAX_RESULTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_counts_are_clamped() {
        for (given, expected) in [(-5, 1), (0, 1), (1, 1), (10, 10), (20, 20), (999, 20)] {
            assert_eq!(clamp_num_results(given), expected);
        }
    }
}
