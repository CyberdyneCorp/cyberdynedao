use std::sync::Arc;

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_state};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::fakes::{Scripted, Sees, calls, holding, says};
use crate::scan::COURSE;

const AGENT: &str = "/api/v1/agent/sessions";

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(4)))
}

async fn start(client: &Client) -> String {
    let started = client.post(AGENT, json!({})).await;
    assert_eq!(started.status, StatusCode::CREATED);
    let session = started.json()["sessionId"].as_str().unwrap().to_owned();
    format!("{AGENT}/{session}")
}

async fn ask(client: &Client, session: &str, content: &str) -> Value {
    let path = format!("{session}/messages");
    let reply = client.post(&path, json!({ "content": content })).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_covered_topic_refers_to_its_courses() {
    let answer = "The eigenvalues are the roots of det(A - lambda I) = 0.";
    let model = Scripted::new([says(answer)]);
    let asked = model.clone();
    with_state(
        |state| {
            state.chat_model = model;
            state.vision_model = Arc::new(Sees("find the eigenvalues of matrix A"));
            state.storage = holding("image/q.png", "png");
        },
        |client, pool| async move {
            sqlx::raw_sql(COURSE).execute(&pool).await.unwrap();
            let upload = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO uploads (id, original_filename, stored_filename, category,
                     content_type, size_bytes, relative_path, url, created_at)
                 VALUES ($1, 'question.png', 'q.png', 'image', 'image/png', 3, 'image/q.png',
                     '/media/image/q.png', now())",
            )
            .bind(upload)
            .execute(&pool)
            .await
            .unwrap();
            let client = learner(&client);
            let session = start(&client).await;
            let body = json!({"content": "Solve the attached question", "attachments": [upload]});
            let reply = client.post(&format!("{session}/messages"), body).await;
            assert_eq!(reply.status, StatusCode::OK);
            assert_eq!(reply.headers["x-quota-meter"], "tutor_messages");
            let body = reply.json();
            assert_eq!(body["message"]["role"], "assistant");
            assert_eq!(body["message"]["content"], answer);
            assert_eq!(body["courseRefs"][0]["courseSlug"], "linear-algebra");
            assert!(
                body["courseRefs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|m| !m["lessonId"].is_null())
            );
            assert_eq!(body["unmatchedTopic"], Value::Null);
            assert!(asked.prompts.lock().unwrap()[0].contains("find the eigenvalues"));
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_uncovered_topic_is_recorded_as_demand() {
    let model = Scripted::new([says("Roman legions used the testudo formation.")]);
    with_state(
        |state| state.chat_model = model,
        |client, pool| async move {
            sqlx::raw_sql(COURSE).execute(&pool).await.unwrap();
            let client = learner(&client);
            let session = start(&client).await;
            let question = "Explain Roman siege warfare tactics!";
            let body = ask(&client, &session, question).await;
            assert_eq!(body["courseRefs"], json!([]));
            assert_eq!(
                body["unmatchedTopic"],
                json!({"topic": question, "subject": null})
            );
            assert_eq!(body["notebookAction"], Value::Null);
            let recorded: (Uuid, String, String, String, String) = sqlx::query_as(
                "SELECT user_id, topic, topic_key, source, source_question_text
                 FROM course_requests",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            let key = "explain roman siege warfare tactics";
            assert_eq!(
                recorded,
                (
                    Uuid::from_u128(4),
                    question.to_owned(),
                    key.to_owned(),
                    "agent".to_owned(),
                    question.to_owned()
                )
            );
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn history_is_whole_or_paged() {
    with_state(
        |state| state.chat_model = Scripted::new([says("ok.")]),
        |client, _| async move {
            let client = learner(&client);
            let session = start(&client).await;
            for question in ["one", "two", "three"] {
                ask(&client, &session, question).await;
            }
            let contents = |page: &Value| -> Vec<String> {
                let messages = page["messages"].as_array().unwrap().iter();
                messages
                    .map(|m| m["content"].as_str().unwrap().to_owned())
                    .collect()
            };
            let whole = client.get(&session).await.json();
            assert_eq!(
                contents(&whole),
                ["one", "ok.", "two", "ok.", "three", "ok."]
            );
            assert_eq!(whole["nextCursor"], Value::Null);

            let (mut cursor, mut pages) = (String::new(), Vec::new());
            for _ in 0..3 {
                let path = format!("{session}?limit=2{cursor}");
                let page = client.get(&path).await.json();
                pages.push(contents(&page));
                let next = page["nextCursor"].as_str().unwrap_or_default();
                cursor = format!("&before={next}");
            }
            assert_eq!(pages, [["three", "ok."], ["two", "ok."], ["one", "ok."]]);
            assert_eq!(cursor, "&before=");
            for limit in [0, 201] {
                let refused = client.get(&format!("{session}?limit={limit}")).await;
                assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            }
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn only_people_may_ask() {
    with_state(
        |_| {},
        |client, _| async move {
            let session = format!("{AGENT}/{}", Uuid::nil());
            let messages = format!("{session}/messages");
            let hi = json!({"content": "hi"});
            assert_eq!(
                client.post(AGENT, json!({})).await.status,
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(client.get(&session).await.status, StatusCode::UNAUTHORIZED);
            assert_eq!(
                client.post(&messages, hi.clone()).await.status,
                StatusCode::UNAUTHORIZED
            );
            let service = client.with_token("service:bot");
            for reply in [
                service.post(AGENT, json!({})).await,
                service.get(&session).await,
                service.post(&messages, hi.clone()).await,
            ] {
                assert_eq!(reply.status, StatusCode::FORBIDDEN);
                assert_eq!(reply.json(), json!({"detail": "user token required"}));
            }
            let missing = learner(&client).post(&messages, hi).await;
            assert_eq!(missing.status, StatusCode::NOT_FOUND);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_notebook_entry_is_only_proposed() {
    let entry = json!({"op": "create", "title": "Mindmap", "type": "theory", "body": "mermaid"});
    let model = Scripted::new([calls("propose_notebook_action", entry), says("Saved.")]);
    with_state(
        |state| state.chat_model = model,
        |client, pool| async move {
            let client = learner(&client);
            let session = start(&client).await;
            let body = ask(&client, &session, "Save a mindmap").await;
            assert_eq!(
                body["notebookAction"],
                json!({
                    "op": "create", "body": "mermaid", "title": "Mindmap", "type": "theory",
                    "targetNoteId": null,
                })
            );
            let notes: i64 = sqlx::query_scalar("SELECT count(*) FROM notebook_notes")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(notes, 0);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn turns_are_metered() {
    with_state(
        |state| {
            state.chat_model = Scripted::new([says("ok")]);
            Arc::make_mut(&mut state.settings).quota_tutor_messages_free_limit = Some(10);
        },
        |client, _| async move {
            let client = learner(&client);
            let session = start(&client).await;
            for _ in 0..10 {
                ask(&client, &session, "hi").await;
            }
            let path = format!("{session}/messages");
            let blocked = client.post(&path, json!({"content": "more"})).await;
            assert_eq!(blocked.status, StatusCode::PAYMENT_REQUIRED);
            assert_eq!(blocked.json()["detail"]["code"], "quota_exceeded");
        },
    )
    .await;
}
