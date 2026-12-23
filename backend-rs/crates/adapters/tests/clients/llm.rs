use std::sync::Arc;

use async_trait::async_trait;
use cyberdyne_adapters::llm::offline::{OfflineChat, OfflineEmbeddings, OfflineVision};
use cyberdyne_adapters::llm::{OpenAi, supports_reasoning_effort};
use cyberdyne_adapters::settings::Secret;
use cyberdyne_application::course_finder::CatalogIndex;
use cyberdyne_domain::ai_chat::ChatMessage;
use cyberdyne_domain::ai_chat::llm::{
    ChatModel, EmbeddingModel, LlmChunk, LlmRequest, LlmResponse, ProviderError, ToolCall,
    ToolSchema, VisionModel,
};
use cyberdyne_domain::course_finder::{CatalogEntry, CatalogTexts, cosine};
use cyberdyne_domain::storage::StorageError;
use futures_util::StreamExt;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::upstream::{Asked, NOWHERE, Upstream, answer, http};

const OFFLINE_DIMENSIONS: [usize; 3] = [58, 217, 231];

const NOTHING: LlmRequest<'static> = LlmRequest {
    system_prompt: "sys",
    messages: &[],
    tools: &[],
};

fn openai(base_url: &str) -> OpenAi {
    OpenAi::new(http(), base_url, Secret::new("sk-test"))
}

fn events(chunks: &[Value]) -> String {
    let lines = chunks.iter().map(|chunk| format!("data: {chunk}\n\n"));
    lines.chain(["data: [DONE]\n\n".to_owned()]).collect()
}

async fn streamed(model: &dyn ChatModel) -> (Vec<String>, Result<LlmResponse, ProviderError>) {
    let mut deltas = Vec::new();
    let mut chunks = model.stream(NOTHING);
    while let Some(chunk) = chunks.next().await {
        match chunk {
            Ok(LlmChunk::Delta(text)) => deltas.push(text),
            Ok(LlmChunk::Complete(answer)) => return (deltas, Ok(answer)),
            Err(error) => return (deltas, Err(error)),
        }
    }
    panic!("the stream ended without an answer");
}

fn failure(text: &str) -> ProviderError {
    ProviderError::Failed(text.to_owned())
}

#[tokio::test]
async fn streams_deltas_then_the_whole_answer() {
    let upstream = Upstream::answering(
        200,
        events(&[
            json!({"model": "gpt-4o-mini-1", "choices": [{"delta": {"content": "Hel"}}]}),
            json!({"choices": [{"delta": {"content": "lo"}}]}),
            json!({"choices": [{"delta": {}, "finish_reason": "stop"}]}),
            json!({"choices": [], "usage": {"prompt_tokens": 11, "completion_tokens": 2}}),
        ]),
    )
    .await;
    let model = openai(&upstream.url).chat("gpt-4o-mini", "minimal");
    let (deltas, answer) = streamed(&model).await;
    assert_eq!(deltas, ["Hel", "lo"]);
    let expected = LlmResponse {
        content: "Hello".to_owned(),
        tool_calls: vec![],
        tokens_in: 11,
        tokens_out: 2,
        model: "gpt-4o-mini-1".to_owned(),
    };
    assert_eq!(answer, Ok(expected));
    let asked = upstream.only();
    assert_eq!(asked.path_and_query(), "/chat/completions");
    assert_eq!(asked.header("authorization"), "Bearer sk-test");
    assert_eq!(
        asked.json(),
        json!({
            "model": "gpt-4o-mini",
            "messages": [{"role": "system", "content": "sys"}],
            "stream": true,
            "stream_options": {"include_usage": true},
        })
    );
}

#[tokio::test]
async fn fragmented_tool_calls_are_joined() {
    let fragment = |call: Value| json!({"choices": [{"delta": {"tool_calls": [call]}}]});
    let upstream = Upstream::answering(
        200,
        events(&[
            fragment(json!({"index": 1, "id": "call_2", "function": {"name": "list_meetings"}})),
            fragment(json!({"index": 0, "id": "call_1", "function": {"name": "get_meeting"}})),
            fragment(json!({"index": 0, "function": {"arguments": "{\"meeting_id\":"}})),
            fragment(json!({"index": 0, "function": {"arguments": "\"rec-1\"}"}})),
        ]),
    )
    .await;
    let model = openai(&upstream.url).chat("gpt-4o-mini", "");
    let (deltas, answer) = streamed(&model).await;
    assert!(deltas.is_empty());
    let call = |id: &str, name: &str, arguments: &str| ToolCall {
        id: id.to_owned(),
        name: name.to_owned(),
        arguments_json: arguments.to_owned(),
    };
    assert_eq!(
        answer.unwrap().tool_calls,
        [
            call("call_1", "get_meeting", r#"{"meeting_id":"rec-1"}"#),
            call("call_2", "list_meetings", "{}"),
        ]
    );
}

#[tokio::test]
async fn refusals_and_failures_are_provider_errors() {
    let upstream = Upstream::answering(429, r#"{"error": "bad"}"#).await;
    let model = openai(&upstream.url).chat("gpt-4o-mini", "");
    let refused = failure(r#"openai error 429: {"error": "bad"}"#);
    assert_eq!(streamed(&model).await.1, Err(refused.clone()));
    assert_eq!(model.complete(NOTHING).await, Err(refused));

    let model = openai(NOWHERE).chat("gpt-4o-mini", "");
    let lost = "openai transport error: ConnectError('All connection attempts failed')";
    assert_eq!(streamed(&model).await.1, Err(failure(lost)));
    assert_eq!(model.complete(NOTHING).await, Err(failure(lost)));

    let garbled = Upstream::answering(200, "<html>").await;
    let answer = openai(&garbled.url).chat("m", "").complete(NOTHING).await;
    assert!(matches!(answer, Err(ProviderError::Unreadable(_))));
}

#[tokio::test]
async fn conversations_are_translated() {
    let upstream = Upstream::answering(
        200,
        json!({
            "choices": [{"message": {"content": null, "tool_calls": [
                {"id": "c2", "function": {"name": "again", "arguments": "{}"}},
            ]}}],
            "usage": {"prompt_tokens": 3, "completion_tokens": 4},
        }),
    )
    .await;
    let session = Uuid::new_v4();
    let call = ToolCall {
        id: "c1".to_owned(),
        name: "list_paths".to_owned(),
        arguments_json: "{}".to_owned(),
    };
    let asked_for_tool = LlmResponse {
        tool_calls: vec![call],
        ..LlmResponse::default()
    };
    let messages = [
        ChatMessage::user(session, "hi", vec![]),
        ChatMessage::assistant(session, asked_for_tool),
        ChatMessage::tool(session, "c1", "[]".to_owned()),
    ];
    let tools = [ToolSchema {
        name: "list_paths".to_owned(),
        description: "Lists.".to_owned(),
        parameters: json!({"type": "object"}),
    }];
    let request = LlmRequest {
        system_prompt: "sys",
        messages: &messages,
        tools: &tools,
    };
    let model = openai(&upstream.url).chat("gpt-5-mini", "minimal");
    let answer = model.complete(request).await.unwrap();
    assert_eq!((answer.tokens_in, answer.tokens_out), (3, 4));
    assert_eq!(
        (answer.content.as_str(), answer.model.as_str()),
        ("", "gpt-5-mini")
    );
    assert_eq!(answer.tool_calls[0].name, "again");
    assert_eq!(
        upstream.only().json(),
        json!({
            "model": "gpt-5-mini",
            "messages": [
                {"role": "system", "content": "sys"},
                {"role": "user", "content": "hi"},
                {"role": "assistant", "content": "", "tool_calls": [{
                    "id": "c1",
                    "type": "function",
                    "function": {"name": "list_paths", "arguments": "{}"},
                }]},
                {"role": "tool", "content": "[]", "tool_call_id": "c1"},
            ],
            "reasoning_effort": "minimal",
            "tools": [{"type": "function", "function": {
                "name": "list_paths",
                "description": "Lists.",
                "parameters": {"type": "object"},
            }}],
        })
    );
}

#[test]
fn only_reasoning_models_take_an_effort() {
    for model in ["gpt-5-mini", "gpt-5", "gpt-5.4-nano", "o3-mini"] {
        assert!(supports_reasoning_effort(model), "{model}");
    }
    for model in ["gpt-4o-mini", "gpt-5-chat-latest"] {
        assert!(!supports_reasoning_effort(model), "{model}");
    }
}

#[tokio::test]
async fn the_effort_is_sent_only_where_it_is_understood() {
    let upstream = Upstream::answering(200, json!({"choices": []})).await;
    let api = openai(&upstream.url);
    for (model, effort, sent) in [
        ("gpt-5-mini", "minimal", json!("minimal")),
        ("gpt-4o-mini", "minimal", Value::Null),
        ("gpt-5-mini", "", Value::Null),
    ] {
        api.chat(model, effort).complete(NOTHING).await.unwrap();
        let body = upstream.asked().last().unwrap().json();
        assert_eq!(body["reasoning_effort"], sent, "{model} {effort}");
    }
}

#[tokio::test]
async fn images_are_sent_inline() {
    let described = json!({"choices": [{"message": {"content": "a cat"}}]});
    let upstream = Upstream::answering(200, described).await;
    let vision = openai(&upstream.url).vision("gpt-4o-mini", "minimal");
    let text = vision.describe_image(b"abc", "image/png", "What?").await;
    assert_eq!(text.as_deref(), Ok("a cat"));
    assert_eq!(
        upstream.only().json(),
        json!({"model": "gpt-4o-mini", "messages": [{"role": "user", "content": [
            {"type": "text", "text": "What?"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,YWJj"}},
        ]}]})
    );
    let broken = Upstream::answering(500, "down").await;
    let vision = openai(&broken.url).vision("gpt-4o-mini", "");
    let text = vision.describe_image(b"", "image/png", "").await;
    assert_eq!(text, Err(failure("openai vision error 500: down")));
}

/// Answers `t12` with `[12.0]`, in reverse order.
async fn embedding_upstream() -> Upstream {
    Upstream::start(|asked: &Asked| {
        let body = asked.json();
        let texts = body["input"].as_array().unwrap();
        let vectors: Vec<Value> = texts
            .iter()
            .enumerate()
            .map(|(index, text)| {
                let number: f64 = text.as_str().unwrap()[1..].parse().unwrap();
                json!({"index": index, "embedding": [number]})
            })
            .rev()
            .collect();
        answer(200, json!({ "data": vectors }))
    })
    .await
}

fn batch_sizes(upstream: &Upstream) -> Vec<usize> {
    let size = |asked: &Asked| asked.json()["input"].as_array().unwrap().len();
    upstream.asked().iter().map(size).collect()
}

fn numbered(count: usize) -> Vec<String> {
    (0..count).map(|number| format!("t{number}")).collect()
}

#[tokio::test]
async fn large_inputs_are_embedded_in_batches() {
    let upstream = embedding_upstream().await;
    let embedder = openai(&upstream.url).embeddings("text-embedding-3-small");
    let vectors = embedder.embed(&numbered(2500)).await.unwrap();
    assert_eq!(batch_sizes(&upstream), [1000, 1000, 500]);
    let expected: Vec<Vec<f64>> = (0..2500).map(|number| vec![f64::from(number)]).collect();
    assert_eq!(vectors, expected);
}

#[tokio::test]
async fn small_inputs_take_one_request_and_empty_ones_none() {
    let upstream = embedding_upstream().await;
    let embedder = openai(&upstream.url).embeddings("text-embedding-3-small");
    assert!(embedder.embed(&[]).await.unwrap().is_empty());
    assert!(upstream.asked().is_empty());
    assert_eq!(embedder.embed(&numbered(3)).await.unwrap().len(), 3);
    assert_eq!(batch_sizes(&upstream), [3]);
}

#[tokio::test]
async fn embedding_refusals_are_provider_errors() {
    let upstream = Upstream::answering(400, "boom").await;
    let embedder = openai(&upstream.url).embeddings("m");
    assert_eq!(
        embedder.embed(&numbered(1)).await,
        Err(failure("openai embeddings error 400: boom"))
    );
}

struct BigCatalog;

#[async_trait]
impl CatalogTexts for BigCatalog {
    async fn entries(&self) -> Result<Vec<CatalogEntry>, StorageError> {
        let entry = |text: String| CatalogEntry {
            course_slug: format!("course-{text}"),
            lesson_id: None,
            text,
        };
        Ok(numbered(2500).into_iter().map(entry).collect())
    }
}

#[tokio::test]
async fn a_catalog_over_the_request_limit_is_indexed() {
    let upstream = embedding_upstream().await;
    let embedder = Arc::new(openai(&upstream.url).embeddings("m"));
    let index = CatalogIndex::new(Arc::new(BigCatalog), embedder);
    index.search("t7").await.unwrap();
    index.search("t8").await.unwrap();
    assert_eq!(batch_sizes(&upstream), [1000, 1000, 500, 1, 1]);
}

#[tokio::test]
async fn offline_models_still_answer() {
    let whole = OfflineChat.complete(NOTHING).await.unwrap();
    let (deltas, streamed) = streamed(&OfflineChat).await;
    assert!(deltas.len() > 1);
    assert_eq!(deltas.concat(), whole.content);
    assert_eq!(streamed, Ok(whole));
    let text = OfflineVision.describe_image(b"", "image/png", "").await;
    assert!(text.unwrap().contains("unavailable"));
}

async fn offline_vector(text: &str) -> Vec<f64> {
    OfflineEmbeddings
        .embed(&[text.to_owned()])
        .await
        .unwrap()
        .remove(0)
}

#[tokio::test]
async fn offline_vectors_are_stable_and_normalized() {
    let vector = offline_vector("Linear Algebra and matrices").await;
    assert_eq!(vector, offline_vector("matrices, linear ALGEBRA").await);
    let norm: f64 = vector.iter().map(|value| value * value).sum();
    assert!((norm - 1.0).abs() < 1e-9);
    // Computed by the Python service.
    let set: Vec<usize> = (0..vector.len()).filter(|i| vector[*i] > 0.0).collect();
    assert_eq!(set, OFFLINE_DIMENSIONS);
}

#[tokio::test]
async fn offline_similarity_follows_shared_words() {
    let query = offline_vector("fourier transform of a signal").await;
    let close = offline_vector("Signals and the Fourier transform").await;
    let far = offline_vector("Cooking pasta at home").await;
    assert!(cosine(&query, &close) > cosine(&query, &far));
}

#[tokio::test]
async fn an_empty_text_has_a_null_vector() {
    assert!(
        offline_vector("the of")
            .await
            .iter()
            .all(|value| *value == 0.0)
    );
}
