#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_testkit::{Client, with_service, with_state};
use futures_core::stream::BoxStream;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const NOTES: &str = "/api/v1/notebook/notes";
const CARDS: &str = r#"[{"question": "What is V=IR?", "answer": "Ohm's law"},
                        {"question": "Unit of R?", "answer": "Ohm"}]"#;

/// Takes a moment to answer, in which `meanwhile` runs against the database.
#[derive(Default)]
struct Model {
    reply: Option<&'static str>,
    meanwhile: Option<(PgPool, &'static str)>,
    calls: AtomicUsize,
}

#[async_trait]
impl ChatModel for Model {
    async fn complete(&self, _: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some((pool, sql)) = &self.meanwhile {
            sqlx::query(sql).execute(pool).await.unwrap();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        let failure = || ProviderError::Failed("openai error 500: secret".to_owned());
        Ok(LlmResponse {
            content: self.reply.ok_or_else(failure)?.to_owned(),
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unimplemented!("not used")
    }
}

fn learner(client: &Client) -> Client {
    client.with_token("user:c3c3c3c3-c3c3-c3c3-c3c3-c3c3c3c3c3c3")
}

fn replying(reply: &'static str) -> Model {
    Model {
        reply: Some(reply),
        ..Model::default()
    }
}

/// Runs `test` with the path of a new note, while `model` serves.
async fn with_model<F: Future<Output = ()>>(
    model: &Arc<Model>,
    test: impl FnOnce(Client, String) -> F,
) {
    let model = model.clone();
    let serving = |state: &mut cyberdyne_http::AppState| state.chat_model = model;
    with_state(serving, |client, _| with_note(client, test)).await;
}

async fn with_note<F: Future<Output = ()>>(client: Client, test: impl FnOnce(Client, String) -> F) {
    let me = learner(&client);
    let note = json!({ "title": "Ohm's Law", "type": "theory", "body": "V = I*R" });
    let id = me.post(NOTES, note).await.json()["id"].clone();
    test(client, format!("{NOTES}/{}", id.as_str().unwrap())).await;
}

fn questions(cards: &Value) -> Vec<Value> {
    let question = |card: &Value| card["question"].clone();
    cards.as_array().unwrap().iter().map(question).collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn generated_flashcards_join_the_others() {
    with_model(&Arc::new(replying(CARDS)), |client, path| async move {
        let me = learner(&client);
        let cards = format!("{path}/flashcards");
        me.post(&cards, json!({ "question": "By hand", "answer": "a" }))
            .await;
        let generated = me.post(&format!("{cards}/generate"), Value::Null).await;
        assert_eq!(generated.status, StatusCode::CREATED);
        let generated = generated.json();
        assert_eq!(questions(&generated), ["What is V=IR?", "Unit of R?"]);
        let listed = me.get(&cards).await.json();
        assert_eq!(
            questions(&listed),
            ["By hand", "What is V=IR?", "Unit of R?"]
        );
        assert_eq!(listed[1], generated[0]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn offline_no_cards_are_made() {
    with_service(|client, _| {
        with_note(client, |client, path| async move {
            let me = learner(&client);
            let generated = me
                .post(&format!("{path}/flashcards/generate"), Value::Null)
                .await;
            assert_eq!(
                (generated.status, generated.json()),
                (StatusCode::CREATED, json!([]))
            );
            let summary = me
                .post(&format!("{path}/summary"), Value::Null)
                .await
                .json();
            let summary = summary["aiSummary"].as_str().unwrap().to_owned();
            assert!(summary.starts_with("I'm running in offline mode"));
        })
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_summary_is_kept_until_the_next() {
    let model = Arc::new(replying(" Ohm's law links V, I and R. "));
    with_model(&model, |client, path| async move {
        let me = learner(&client);
        let before = me.get(&path).await.json();
        let summarized = me.post(&format!("{path}/summary"), Value::Null).await;
        assert_eq!(summarized.status, StatusCode::OK);
        let mut expected = before;
        expected["aiSummary"] = json!("Ohm's law links V, I and R.");
        assert_eq!(summarized.json(), expected);
        assert_eq!(me.get(&path).await.json(), expected);
        // Rewriting the note does not remove it.
        let rewritten = me
            .patch(&path, json!({ "title": "t", "type": "lab" }))
            .await;
        assert_eq!(rewritten.json()["aiSummary"], expected["aiSummary"]);
        assert_eq!(me.get(&path).await.json(), rewritten.json());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_model_never_sees_missing_or_foreign_notes() {
    let model = Arc::new(replying(CARDS));
    with_model(&model, |client, path| async move {
        let other = client.with_token("user:b2b2b2b2-b2b2-b2b2-b2b2-b2b2b2b2b2b2");
        let missing = Uuid::from_u128(9);
        let id = path.rsplit('/').next().unwrap();
        for (caller, id, status) in [
            (learner(&client), missing.to_string(), StatusCode::NOT_FOUND),
            (other, id.to_owned(), StatusCode::NOT_FOUND),
            (client.clone(), id.to_owned(), StatusCode::UNAUTHORIZED),
            (
                client.with_token("service:bot"),
                id.to_owned(),
                StatusCode::FORBIDDEN,
            ),
        ] {
            for action in ["flashcards/generate", "summary"] {
                let path = format!("{NOTES}/{id}/{action}");
                let refused = caller.post(&path, Value::Null).await;
                assert_eq!(refused.status, status);
                if status == StatusCode::NOT_FOUND {
                    let detail = format!("note {id} not found");
                    assert_eq!(refused.json(), json!({ "detail": detail }));
                }
            }
        }
        let me = learner(&client);
        assert_eq!(me.get(&path).await.json()["aiSummary"], Value::Null);
        assert_eq!(
            me.get(&format!("{path}/flashcards")).await.json(),
            json!([])
        );
    })
    .await;
    assert_eq!(model.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_failing_model_changes_nothing() {
    with_model(&Arc::default(), |client, path| async move {
        let me = learner(&client);
        for action in ["flashcards/generate", "summary"] {
            let failed = me.post(&format!("{path}/{action}"), Value::Null).await;
            assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(failed.bytes, b"Internal Server Error");
        }
        assert_eq!(me.get(&path).await.json()["aiSummary"], Value::Null);
        assert_eq!(
            me.get(&format!("{path}/flashcards")).await.json(),
            json!([])
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn changes_made_while_the_model_thinks_survive() {
    for (sql, status) in [
        ("UPDATE notebook_notes SET title = 'Edited'", StatusCode::OK),
        ("DELETE FROM notebook_notes", StatusCode::NOT_FOUND),
    ] {
        let serving = |state: &mut cyberdyne_http::AppState| {
            state.chat_model = Arc::new(Model {
                meanwhile: Some((state.pool.clone(), sql)),
                ..replying(CARDS)
            });
        };
        let test = |client, path: String| async move {
            let me = learner(&client);
            let summarized = me.post(&format!("{path}/summary"), Value::Null).await;
            assert_eq!(summarized.status, status);
            if status == StatusCode::OK {
                assert_eq!(summarized.json()["title"], "Edited");
                assert_eq!(me.get(&path).await.json(), summarized.json());
            }
        };
        with_state(serving, |client, _| with_note(client, test)).await;
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_summary_is_stored_even_if_the_caller_hangs_up() {
    with_model(&Arc::new(replying("Kept.")), |client, path| async move {
        let me = learner(&client);
        let url = format!("{path}/summary");
        let request = me.post(&url, Value::Null);
        let hung_up = tokio::time::timeout(Duration::from_millis(30), request).await;
        assert!(hung_up.is_err());
        for _ in 0..100 {
            tokio::time::sleep(Duration::from_millis(20)).await;
            if me.get(&path).await.json()["aiSummary"] == "Kept." {
                return;
            }
        }
        panic!("the summary was lost");
    })
    .await;
}
