//! Open-web search for the assistants and signed-in clients.

use cyberdyne_domain::websearch::{SearchError, SearchResponse, WebSearch, clamp_num_results};

/// `provider` is `None` when no search engine is configured.
pub async fn search(
    provider: Option<&dyn WebSearch>,
    query: &str,
    num_results: i64,
) -> Result<SearchResponse, SearchError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(SearchError::EmptyQuery);
    }
    provider
        .ok_or(SearchError::Unconfigured)?
        .search(query, clamp_num_results(num_results))
        .await
}
