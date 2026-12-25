use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, ProviderError};
use cyberdyne_testkit::{Client, with_state};
use futures_core::stream::BoxStream;
use futures_util::StreamExt;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::fakes::{Profiles, Reply, Scripted, calls, holding, says, used};

const CHAT: &str = "/api/v1/chat/sessions";

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(4)))
}

async fn start(client: &Client) -> String {
    let started = client.post(CHAT, json!({})).await;
    assert_eq!(started.status, StatusCode::CREATED);
    let session = started.json()["sessionId"].as_str().unwrap().to_owned();
    format!("{CHAT}/{session}")
}

async fn roles(client: &Client, session: &str) -> Vec<String> {
    let history = client.get(session).await.json();
    let messages = history["messages"].as_array().unwrap();
    let role = |message: &Value| message["role"].as_str().unwrap().to_owned();
    messages.iter().map(role).collect()
}

fn events(bytes: &[u8]) -> Vec<Value> {
    let body = std::str::from_utf8(bytes).unwrap();
    assert!(body.ends_with("\n\n"));
    let event = |chunk: &str| serde_json::from_str(chunk.strip_prefix("data: ").unwrap()).unwrap();
    body.trim_end().split("\n\n").map(event).collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn attachments_ground_the_answer_and_are_echoed() {
    let model = Scripted::new([says("grounded answer")]);
    let asked = model.clone();
    with_state(
        |state| {
            state.chat_model = model;
            state.storage = holding("document/a.csv", "week,topic\n1,limits\n");
        },
        |client, pool| async move {
            let upload = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO uploads (id, original_filename, stored_filename, category,
                     content_type, size_bytes, relative_path, url, created_at)
                 VALUES ($1, 'plan.csv', 'a.csv', 'document', 'text/csv', 20, 'document/a.csv',
                     '/media/document/a.csv', now())",
            )
            .bind(upload)
            .execute(&pool)
            .await
            .unwrap();
            let session = start(&client).await;
            let gone = Uuid::new_v4();
            let body = json!({"content": "summarize", "attachments": [upload, gone]});
            let sent = client.post(&format!("{session}/messages"), body).await;
            assert_eq!(sent.status, StatusCode::OK);
            assert_eq!(sent.json()["content"], "grounded answer");
            assert!(asked.prompts.lock().unwrap()[0].contains("limits"));

            let history = client.get(&session).await.json();
            assert_eq!(
                history["messages"][0]["attachments"],
                json!([{"id": upload, "filename": "plan.csv", "contentType": "text/csv"}])
            );
            assert_eq!(history["messages"][1]["attachments"], json!([]));
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_address_may_send_twenty_messages_a_minute() {
    with_state(
        |_| {},
        |client, _| async move {
            let path = format!("{CHAT}/{}/messages", Uuid::nil());
            let send = async |path: &str, address: &str| {
                let mut request = Request::post(path)
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"content": "hi"}"#))
                    .unwrap();
                let address: SocketAddr = address.parse().unwrap();
                request.extensions_mut().insert(ConnectInfo(address));
                client.send(request).await
            };
            for _ in 0..20 {
                let reply = send(&path, "10.0.0.1:5").await;
                assert_eq!(reply.status, StatusCode::NOT_FOUND);
            }
            // Streaming shares the limit.
            for path in [path.clone(), format!("{path}/stream")] {
                let refused = send(&path, "10.0.0.1:6").await;
                assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
                let detail = json!({"detail": "too many chat messages; slow down"});
                assert_eq!(refused.json(), detail);
            }
            let other = send(&path, "10.0.0.2:5").await;
            assert_eq!(other.status, StatusCode::NOT_FOUND);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_streamed_turn_tells_status_text_and_message() {
    let model = Scripted::new([calls("list_projects", json!({})), says("We build é.")]);
    with_state(
        |state| state.chat_model = model,
        |client, _| async move {
            let session = start(&client).await;
            let path = format!("{session}/messages/stream");
            let reply = client.post(&path, json!({"content": "what?"})).await;
            assert_eq!(reply.status, StatusCode::OK);
            for (name, value) in [
                ("content-type", "text/event-stream; charset=utf-8"),
                ("cache-control", "no-cache"),
                ("x-accel-buffering", "no"),
            ] {
                assert_eq!(reply.headers[name], value);
            }
            let start = "data: {\"type\": \"status\", \"tool\": \"list_projects\"}\n\n\
                         data: {\"type\": \"delta\", \"text\": \"We \"}\n\n\
                         data: {\"type\": \"delta\", \"text\": \"build \"}\n\n\
                         data: {\"type\": \"delta\", \"text\": \"\\u00e9.\"}\n\n\
                         data: {\"type\": \"done\", \"message\": {\"id\": \"";
            let body = String::from_utf8_lossy(&reply.bytes).into_owned();
            assert!(body.starts_with(start), "{body}");
            let done = events(&reply.bytes).pop().unwrap()["message"].clone();
            assert_eq!(done["content"], "We build é.");
            assert_eq!(done["role"], "assistant");
            assert_eq!(done["toolCalls"], json!([]));
            let history = client.get(&session).await.json();
            assert_eq!(history["messages"][3], done);
            assert_eq!(
                roles(&client, &session).await,
                ["user", "assistant", "tool", "assistant"]
            );
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn failures_of_a_stream_are_events() {
    let failed = Err(ProviderError::Failed("provider down".to_owned()));
    let garbled = Err(ProviderError::Unreadable("secret".to_owned()));
    with_state(
        |state| state.chat_model = Scripted::new([failed, garbled]),
        |client, _| async move {
            let session = start(&client).await;
            let stream = async |path: &str| {
                let reply = client.post(path, json!({"content": "hi"})).await;
                assert_eq!(reply.status, StatusCode::OK);
                events(&reply.bytes)
            };
            let error = |detail: &str| vec![json!({"type": "error", "detail": detail})];
            let path = format!("{session}/messages/stream");
            assert_eq!(stream(&path).await, error(UNAVAILABLE));
            assert_eq!(stream(&path).await, error("internal error"));
            // What the user said is kept, unlike when the answer is not streamed.
            assert_eq!(roles(&client, &session).await, ["user", "user"]);

            let nowhere = format!("{CHAT}/{}/messages/stream", Uuid::nil());
            let missing = "no chat session with id=00000000-0000-0000-0000-000000000000";
            assert_eq!(stream(&nowhere).await, error(missing));
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_failed_turn_leaves_no_trace_and_is_not_counted() {
    let failed: Reply = Err(ProviderError::Failed("down".to_owned()));
    let garbled = Err(ProviderError::Unreadable("secret".to_owned()));
    with_state(
        |state| {
            Arc::make_mut(&mut state.settings).quota_tutor_messages_free_limit = Some(1);
            state.chat_model = Scripted::new([failed, garbled, says("ok")]);
        },
        |client, pool| async move {
            let client = learner(&client);
            let session = start(&client).await;
            let path = format!("{session}/messages");
            let hi = json!({"content": "hi"});
            let reply = client.post(&path, hi.clone()).await;
            assert_eq!(reply.status, StatusCode::BAD_GATEWAY);
            assert_eq!(reply.json(), json!({ "detail": UNAVAILABLE }));
            let reply = client.post(&path, hi.clone()).await;
            assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
            let reply = client.post(&path, json!({"content": ""})).await;
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(used(&pool).await, 0);
            assert!(roles(&client, &session).await.is_empty());

            let reply = client.post(&path, hi.clone()).await;
            assert_eq!(reply.status, StatusCode::OK);
            assert_eq!(reply.headers["x-quota-meter"], "tutor_messages");
            assert_eq!(reply.headers["x-quota-limit"], "1");
            assert_eq!(reply.headers["x-quota-remaining"], "0");
            for path in [path.clone(), format!("{path}/stream")] {
                let reply = client.post(&path, hi.clone()).await;
                assert_eq!(reply.status, StatusCode::PAYMENT_REQUIRED);
                assert_eq!(reply.json()["detail"]["code"], "quota_exceeded");
            }
        },
    )
    .await;
}

/// Visitors were shown the provider's own error.
const UNAVAILABLE: &str = "The assistant is unavailable right now. Please try again later.";

/// Says one word, then thinks for ever.
struct Endless(Arc<AtomicBool>);

struct SetOnDrop(Arc<AtomicBool>);

impl Drop for SetOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl ChatModel for Endless {
    async fn complete(&self, _: LlmRequest<'_>) -> Reply {
        std::future::pending().await
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let connection = SetOnDrop(self.0.clone());
        async_stream::stream! {
            let _connection = connection;
            yield Ok(LlmChunk::Delta("Well".to_owned()));
            std::future::pending::<()>().await;
        }
        .boxed()
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_client_who_hangs_up_stops_the_model() {
    let stopped = Arc::new(AtomicBool::new(false));
    let model = Arc::new(Endless(stopped.clone()));
    with_state(
        |state| state.chat_model = model,
        |client, _| async move {
            let session = start(&client).await;
            let request = Request::post(format!("{session}/messages/stream"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"content": "hi"}"#))
                .unwrap();
            let mut body = client.open(request).await.into_body();
            let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
            assert_eq!(first, "data: {\"type\": \"delta\", \"text\": \"Well\"}\n\n");
            assert!(!stopped.load(Ordering::SeqCst));
            drop(body);
            assert!(stopped.load(Ordering::SeqCst));
            assert_eq!(roles(&client, &session).await, ["user"]);
        },
    )
    .await;
}

async fn answer_of_tool(client: &Client, session: &str) -> Value {
    let reply = client
        .post(&format!("{session}/messages"), json!({"content": "go"}))
        .await;
    assert_eq!(reply.status, StatusCode::OK);
    let history = client.get(session).await.json();
    let messages = history["messages"].as_array().unwrap();
    let results: Vec<&Value> = messages.iter().filter(|m| m["role"] == "tool").collect();
    serde_json::from_str(results.last().unwrap()["content"].as_str().unwrap()).unwrap()
}

async fn count(pool: &PgPool, query: &str) -> i64 {
    sqlx::query_scalar(query).fetch_one(pool).await.unwrap()
}

const LEARNER_DATA: &str = "
INSERT INTO learning_modules (slug, title, category, description, level, duration, icon, topics)
VALUES ('m1', 'One', 'c', 'd', 'Beginner', '1h', 'i', '[]'),
       ('m2', 'Two', 'c', 'd', 'Advanced', '1h', 'i', '[]');
INSERT INTO learning_paths (slug, title, description, module_slugs, estimated_time, icon)
VALUES ('p1', 'Path', 'd', '[\"m2\", \"m1\"]', '2h', 'i');
INSERT INTO notebook_notes (id, user_id, title, type, body, plot_refs, tags, created_at,
                            next_review_at)
VALUES ('00000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-000000000004',
        'Fourier', 'theory', 'sines', '[]', '[\"dsp\"]', now(), now() - interval '1 day'),
       ('00000000-0000-0000-0000-0000000000a2', '00000000-0000-0000-0000-000000000004',
        'Later', 'theory', 'x', '[]', '[]', now(), now() + interval '1 day');
INSERT INTO notebook_flashcards (id, note_id, question, answer, created_at)
VALUES ('00000000-0000-0000-0000-0000000000b1', '00000000-0000-0000-0000-0000000000a1',
        'q', 'a', now());";

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn tools_act_on_the_records_of_the_learner() {
    let done = || says("done");
    let model = Scripted::new([
        calls("enroll_in_path", json!({"path_slug": "p1"})),
        done(),
        calls(
            "set_module_progress",
            json!({"module_slug": "m1", "percent": 100}),
        ),
        done(),
        calls("get_my_learning", json!({})),
        done(),
        calls("get_my_dashboard", json!({})),
        done(),
        calls("get_my_notebook", json!({"due": true, "query": "FOUR"})),
        done(),
        calls(
            "create_ask_for_handoff",
            json!({"body": "Call me", "name": "Ada", "email": "a@b.co"}),
        ),
        done(),
    ]);
    with_state(
        |state| {
            state.chat_model = model;
            state.profiles = Arc::new(Profiles);
        },
        |client, pool| async move {
            sqlx::raw_sql(LEARNER_DATA).execute(&pool).await.unwrap();
            let client = learner(&client);
            let session = start(&client).await;
            let enrolled = answer_of_tool(&client, &session).await;
            assert_eq!(enrolled["status"], "active", "{enrolled}");
            answer_of_tool(&client, &session).await;
            let progress = answer_of_tool(&client, &session).await;
            assert_eq!(progress["enrollments"][0]["path_slug"], "p1", "{progress}");
            assert!(progress.to_string().contains("m1"), "{progress}");
            let dashboard = answer_of_tool(&client, &session).await;
            assert_eq!(dashboard["completed_modules"], 1, "{dashboard}");
            assert_eq!(dashboard["enrolled_paths"], 1, "{dashboard}");
            let notebook = answer_of_tool(&client, &session).await;
            assert_eq!(notebook["notes"].as_array().unwrap().len(), 1, "{notebook}");
            assert_eq!(notebook["notes"][0]["title"], "Fourier");
            let asked = answer_of_tool(&client, &session).await;
            assert_eq!(asked["ok"], true, "{asked}");
            let asks = "SELECT count(*) FROM asks a JOIN ask_events e ON e.ask_id = a.id
                        WHERE a.channel = 'chat_agent_handoff' AND a.status = 'new'
                          AND e.payload ->> 'channel' = 'chat_agent_handoff'";
            assert_eq!(count(&pool, asks).await, 1);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn sessions_belong_to_the_user_who_starts_them() {
    with_state(
        |_| {},
        |client, pool| async move {
            start(&client).await;
            start(&learner(&client)).await;
            start(&client.with_token("service:bot")).await;
            let owned = "SELECT count(*) FROM chat_sessions
                         WHERE user_id = '00000000-0000-0000-0000-000000000004'";
            assert_eq!(count(&pool, owned).await, 1);
            assert_eq!(count(&pool, "SELECT count(*) FROM chat_sessions").await, 3);
            let missing = client.get(&format!("{CHAT}/{}", Uuid::nil())).await;
            assert_eq!(missing.status, StatusCode::NOT_FOUND);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn tool_calls_are_stored_as_the_model_wrote_them() {
    let model = Scripted::new([calls("a\0b", json!({"zz": 1, "a": "\0"})), says("done")]);
    with_state(
        |state| state.chat_model = model,
        |client, pool| async move {
            let session = start(&client).await;
            let path = format!("{session}/messages");
            let reply = client.post(&path, json!({"content": "go"})).await;
            assert_eq!(reply.status, StatusCode::OK);
            let history = client.get(&session).await.json();
            let call = &history["messages"][1]["toolCalls"][0];
            assert_eq!(call["name"], "a\0b");
            assert_eq!(call["argumentsJson"], "{\"zz\":1,\"a\":\"\\u0000\"}");
            let stored = "SELECT count(*) FROM chat_messages
                          WHERE tool_calls::text LIKE '[{\"id\"%\"name\"%\"arguments_json\"%'";
            assert_eq!(count(&pool, stored).await, 1);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn sessions_are_closed_to_other_callers() {
    with_state(
        |_| {},
        |client, pool| async move {
            let other = client.with_token(format!("user:{}", Uuid::from_u128(5)));
            for prefix in ["chat", "agent"] {
                let sessions = format!("/api/v1/{prefix}/sessions");
                let started = learner(&client).post(&sessions, json!({})).await.json();
                let session = format!("{sessions}/{}", started["sessionId"].as_str().unwrap());
                assert_eq!(learner(&client).get(&session).await.status, StatusCode::OK);
                assert_eq!(other.get(&session).await.status, StatusCode::NOT_FOUND);
                let hello = json!({"content": "hi"});
                let sent = other.post(&format!("{session}/messages"), hello).await;
                assert_eq!(sent.status, StatusCode::NOT_FOUND, "{prefix}");
            }
            let stored = sqlx::query_scalar("SELECT count(*) FROM chat_messages");
            let stored: i64 = stored.fetch_one(&pool).await.unwrap();
            assert_eq!(stored, 0);
        },
    )
    .await;
}
