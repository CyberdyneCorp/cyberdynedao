use cyberdyne_adapters::settings::Secret;
use cyberdyne_adapters::websearch::SerpApi;
use cyberdyne_domain::websearch::{SearchError, SearchResponse, WebSearch};
use serde_json::json;

use crate::upstream::{NOWHERE, Upstream, http};

async fn searched(url: &str) -> Result<SearchResponse, SearchError> {
    let client = SerpApi::new(http(), url, Secret::new("key"));
    client.search("capital of france", 5).await
}

fn failure(reason: &str) -> Result<SearchResponse, SearchError> {
    Err(SearchError::Provider(reason.to_owned()))
}

#[tokio::test]
async fn results_and_the_direct_answer_are_read() {
    let upstream = Upstream::answering(
        200,
        json!({
            "answer_box": {"answer": " ", "snippet": "Paris"},
            "organic_results": [
                {
                    "position": 1, "title": "France", "link": "https://a.example",
                    "snippet": "About France", "source": "a.example",
                },
                {"title": "no link dropped"},
                {"title": "Second", "link": "https://b.example", "displayed_link": "b.example"},
            ],
        }),
    )
    .await;
    let found = searched(&upstream.url).await.unwrap();
    assert_eq!(found.answer.as_deref(), Some("Paris"));
    let results: Vec<_> = found
        .results
        .iter()
        .map(|r| {
            (
                r.position,
                r.url.as_str(),
                r.source.as_str(),
                r.snippet.as_str(),
            )
        })
        .collect();
    assert_eq!(
        results,
        [
            (1, "https://a.example", "a.example", "About France"),
            (3, "https://b.example", "b.example", ""),
        ]
    );
    assert_eq!(
        upstream.only().path_and_query(),
        "/search.json?engine=google&q=capital+of+france&num=5&api_key=key&hl=en"
    );
}

#[tokio::test]
async fn an_answer_is_optional() {
    let upstream = Upstream::answering(200, json!({"organic_results": []})).await;
    let found = searched(&upstream.url).await.unwrap();
    assert!(found.answer.is_none() && found.results.is_empty());
}

#[tokio::test]
async fn refusals_are_explained() {
    for (status, body, reason) in [
        (
            401,
            r#"{"error": "Invalid API key."}"#,
            "SERPAPI error 401: Invalid API key.",
        ),
        (500, "oops", "SERPAPI error 500: oops"),
        (
            200,
            r#"{"error": "No searches left."}"#,
            "SERPAPI error: No searches left.",
        ),
    ] {
        let upstream = Upstream::answering(status, body).await;
        assert_eq!(searched(&upstream.url).await, failure(reason));
    }
}

#[tokio::test]
async fn an_unreachable_engine_is_a_provider_error() {
    let reason = "could not reach SERPAPI: All connection attempts failed";
    assert_eq!(searched(NOWHERE).await, failure(reason));
}
