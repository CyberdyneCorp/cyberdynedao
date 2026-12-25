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
use futures_util::stream::BoxStream;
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

fn events(events: &[Value]) -> String {
    let lines = events.iter().map(|event| format!("data: {event}\n\n"));
    lines.collect()
}

fn delta(text: &str) -> Value {
    json!({"type": "response.output_text.delta", "delta": text})
}

fn said(text: &str) -> Value {
    let part = json!({"type": "output_text", "text": text});
    json!({"type": "message", "role": "assistant", "content": [part]})
}

fn called(id: &str, name: &str, arguments: &str) -> Value {
    json!({"type": "function_call", "call_id": id, "name": name, "arguments": arguments})
}

async fn streamed(model: &dyn ChatModel) -> (Vec<String>, Result<LlmResponse, ProviderError>) {
    collected(model.stream(NOTHING)).await
}

async fn collected(
    mut chunks: BoxStream<'_, Result<LlmChunk, ProviderError>>,
) -> (Vec<String>, Result<LlmResponse, ProviderError>) {
    let mut deltas = Vec::new();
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
    let whole = json!({
        "status": "completed",
        "model": "gpt-6.1-terra-1",
        "output": [said("Hello")],
        "usage": {"input_tokens": 11, "output_tokens": 2},
    });
    let upstream = Upstream::answering(
        200,
        events(&[
            json!({"type": "response.created", "response": {"output": []}}),
            delta("Hel"),
            delta("lo"),
            json!({"type": "response.output_text.done", "text": "Hello"}),
            json!({"type": "response.completed", "response": whole}),
        ]),
    )
    .await;
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "low");
    let (deltas, answer) = streamed(&model).await;
    assert_eq!(deltas, ["Hel", "lo"]);
    let expected = LlmResponse {
        content: "Hello".to_owned(),
        tool_calls: vec![],
        tokens_in: 11,
        tokens_out: 2,
        model: "gpt-6.1-terra-1".to_owned(),
        provider_output: vec![said("Hello")],
    };
    assert_eq!(answer, Ok(expected));
    let asked = upstream.only();
    assert_eq!(asked.path_and_query(), "/responses");
    assert_eq!(asked.header("authorization"), "Bearer sk-test");
    assert_eq!(
        asked.json(),
        json!({
            "model": "gpt-6.1-terra",
            "instructions": "sys",
            "input": [],
            "reasoning": {"effort": "low"},
            "store": false,
            "stream": true,
        })
    );
}

#[tokio::test]
async fn streamed_tool_calls_come_with_the_last_event() {
    let output = [
        called("call_1", "get_meeting", r#"{"meeting_id":"rec-1"}"#),
        called("call_2", "list_meetings", ""),
    ];
    let upstream = Upstream::answering(
        200,
        events(&[
            json!({"type": "response.function_call_arguments.delta", "delta": "{\"meeting"}),
            json!({"type": "response.completed", "response": {"output": output}}),
        ]),
    )
    .await;
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "");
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
async fn answers_the_provider_gives_up_on_are_failures() {
    let given_up = json!({"status": "failed", "error": {"message": "overloaded"}});
    let endings = [
        (vec![], "openai cut the answer short"),
        (
            vec![json!({"type": "error", "message": "overloaded"})],
            "openai gave up: overloaded",
        ),
        (
            vec![json!({"type": "response.failed", "response": given_up})],
            "openai gave up: overloaded",
        ),
    ];
    for (ending, reason) in endings {
        let sent: Vec<Value> = std::iter::once(delta("Half")).chain(ending).collect();
        let upstream = Upstream::answering(200, events(&sent)).await;
        let model = openai(&upstream.url).chat("gpt-6.1-terra", "");
        let (deltas, answer) = streamed(&model).await;
        assert_eq!(deltas, ["Half"]);
        assert_eq!(answer, Err(failure(reason)));
    }
    let upstream = Upstream::answering(200, given_up).await;
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "");
    let refused = Err(failure("openai gave up: overloaded"));
    assert_eq!(model.complete(NOTHING).await, refused);
}

#[tokio::test]
async fn refusals_of_the_model_are_answers() {
    let part = json!({"type": "refusal", "refusal": "No."});
    let whole = json!({"status": "incomplete", "output": [{"type": "message", "content": [part]}]});
    let upstream = Upstream::answering(
        200,
        events(&[
            json!({"type": "response.refusal.delta", "delta": "No."}),
            json!({"type": "response.incomplete", "response": whole}),
        ]),
    )
    .await;
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "");
    let (deltas, answer) = streamed(&model).await;
    assert_eq!(deltas, ["No."]);
    assert_eq!(answer.unwrap().content, "No.");
}

#[tokio::test]
async fn refusals_and_failures_are_provider_errors() {
    let upstream = Upstream::answering(429, r#"{"error": "bad"}"#).await;
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "");
    let refused = failure(r#"openai error 429: {"error": "bad"}"#);
    assert_eq!(streamed(&model).await.1, Err(refused.clone()));
    assert_eq!(model.complete(NOTHING).await, Err(refused));

    let model = openai(NOWHERE).chat("gpt-6.1-terra", "");
    let lost = "openai transport error: ConnectError('All connection attempts failed')";
    assert_eq!(streamed(&model).await.1, Err(failure(lost)));
    assert_eq!(model.complete(NOTHING).await, Err(failure(lost)));

    let garbled = Upstream::answering(200, "<html>").await;
    let answer = openai(&garbled.url).chat("m", "").complete(NOTHING).await;
    assert!(matches!(answer, Err(ProviderError::Unreadable(_))));
}

#[tokio::test]
async fn conversations_are_translated() {
    let answer = json!({
        "output": [called("c3", "again", "{}")],
        "usage": {"input_tokens": 3, "output_tokens": 4},
    });
    let upstream = Upstream::answering(200, answer).await;
    let session = Uuid::new_v4();
    let calling = |id: &str, provider_output: Vec<Value>| {
        let call = ToolCall {
            id: id.to_owned(),
            name: "list_paths".to_owned(),
            arguments_json: "{}".to_owned(),
        };
        let response = LlmResponse {
            tool_calls: vec![call],
            provider_output,
            ..LlmResponse::default()
        };
        ChatMessage::assistant(session, response)
    };
    // The model must get its own reasoning back while the turn lasts.
    let thought = json!({"type": "reasoning", "encrypted_content": "x", "summary": []});
    let messages = [
        ChatMessage::user(session, "hi", vec![]),
        calling("c1", vec![]),
        ChatMessage::tool(session, "c1", "[]".to_owned()),
        calling(
            "c2",
            vec![thought.clone(), called("c2", "list_paths", "{}")],
        ),
        ChatMessage::tool(session, "c2", "[1]".to_owned()),
    ];
    let optional = json!({"type": "object", "properties": {"level": {"type": "string"}}});
    let tools = [ToolSchema {
        name: "list_paths".to_owned(),
        description: "Lists.".to_owned(),
        parameters: optional.clone(),
    }];
    let request = LlmRequest {
        system_prompt: "sys",
        messages: &messages,
        tools: &tools,
    };
    let model = openai(&upstream.url).chat("gpt-6.1-terra", "low");
    let answer = model.complete(request).await.unwrap();
    assert_eq!((answer.tokens_in, answer.tokens_out), (3, 4));
    assert_eq!(
        (answer.content.as_str(), answer.model.as_str()),
        ("", "gpt-6.1-terra")
    );
    assert_eq!(answer.tool_calls[0].name, "again");
    let result = |id: &str, output: &str| json!({"type": "function_call_output", "call_id": id, "output": output});
    assert_eq!(
        upstream.only().json(),
        json!({
            "model": "gpt-6.1-terra",
            "instructions": "sys",
            "input": [
                {"role": "user", "content": "hi"},
                called("c1", "list_paths", "{}"),
                result("c1", "[]"),
                thought,
                called("c2", "list_paths", "{}"),
                result("c2", "[1]"),
            ],
            "reasoning": {"effort": "low"},
            "store": false,
            // Unless told otherwise, the provider makes every argument required.
            "tools": [{
                "type": "function",
                "name": "list_paths",
                "description": "Lists.",
                "parameters": optional,
                "strict": false,
            }],
        })
    );
}

#[test]
fn only_reasoning_models_take_an_effort() {
    for model in ["gpt-6.1-terra", "gpt-6-luna", "gpt-5.4-nano", "o3-mini"] {
        assert!(supports_reasoning_effort(model), "{model}");
    }
    for model in ["gpt-4o-mini", "gpt-4.1-mini", "gpt-5-chat-latest"] {
        assert!(!supports_reasoning_effort(model), "{model}");
    }
}

#[tokio::test]
async fn the_effort_is_sent_only_where_it_is_understood() {
    let upstream = Upstream::answering(200, json!({"output": []})).await;
    let api = openai(&upstream.url);
    for (model, effort, sent) in [
        ("gpt-6.1-terra", "low", json!({"effort": "low"})),
        ("gpt-4o-mini", "low", Value::Null),
        ("gpt-6.1-terra", "", Value::Null),
    ] {
        api.chat(model, effort).complete(NOTHING).await.unwrap();
        let body = upstream.asked().last().unwrap().json();
        assert_eq!(body["reasoning"], sent, "{model} {effort}");
    }
}

#[tokio::test]
async fn images_are_sent_inline() {
    let described = json!({"output": [said("a cat")]});
    let upstream = Upstream::answering(200, described).await;
    let vision = openai(&upstream.url).vision("gpt-6.1-terra", "low");
    let text = vision.describe_image(b"abc", "image/png", "What?").await;
    assert_eq!(text.as_deref(), Ok("a cat"));
    assert_eq!(
        upstream.only().json(),
        json!({
            "model": "gpt-6.1-terra",
            "input": [{"role": "user", "content": [
                {"type": "input_text", "text": "What?"},
                {"type": "input_image", "image_url": "data:image/png;base64,YWJj"},
            ]}],
            "reasoning": {"effort": "low"},
            "store": false,
        })
    );
    let broken = Upstream::answering(500, "down").await;
    let vision = openai(&broken.url).vision("gpt-6.1-terra", "");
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

fn about<'a>(messages: &'a [ChatMessage], tools: &'a [ToolSchema]) -> LlmRequest<'a> {
    LlmRequest {
        system_prompt: "Answer from the tools.",
        messages,
        tools,
    }
}

/// Calls OpenAI: `OPENAI_API_KEY=… cargo test -p cyberdyne-adapters live_openai -- --ignored`.
#[tokio::test]
#[ignore = "calls OpenAI"]
async fn live_openai_uses_a_tool_then_answers() {
    let key = std::env::var("OPENAI_API_KEY").unwrap();
    let api = OpenAi::new(http(), "https://api.openai.com/v1", Secret::new(&key));
    let model = api.chat("gpt-6.1-terra", "low");
    let session = Uuid::new_v4();
    let level = json!({"type": "string", "description": "Only paths of this level."});
    let tools = [ToolSchema {
        name: "list_paths".to_owned(),
        description: "Lists the learning paths.".to_owned(),
        parameters: json!({"type": "object", "properties": {"level": level}, "required": []}),
    }];
    let question = "Which learning paths are there? Look them up.";
    let mut messages = vec![ChatMessage::user(session, question, vec![])];
    let (_, asked) = collected(model.stream(about(&messages, &tools))).await;
    let asked = asked.unwrap();
    assert_eq!(asked.tool_calls[0].name, "list_paths");
    assert_eq!(asked.tool_calls[0].arguments_json, "{}");
    let call = asked.tool_calls[0].id.clone();
    messages.push(ChatMessage::assistant(session, asked));
    messages.push(ChatMessage::tool(
        session,
        &call,
        r#"["Orbital Basketry"]"#.to_owned(),
    ));
    let (deltas, answer) = collected(model.stream(about(&messages, &tools))).await;
    let answer = answer.unwrap();
    assert!(answer.content.contains("Orbital Basketry"), "{answer:?}");
    assert_eq!(deltas.concat(), answer.content);

    // A later turn has only what was stored.
    for message in &mut messages {
        message.provider_output.clear();
    }
    messages.push(ChatMessage::assistant(session, answer));
    messages.push(ChatMessage::user(session, "Repeat its name.", vec![]));
    let answer = model.complete(about(&messages, &tools)).await.unwrap();
    assert!(answer.content.contains("Orbital Basketry"), "{answer:?}");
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
