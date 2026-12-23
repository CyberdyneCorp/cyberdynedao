//! Queueing translations of a course and following how far they got.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;

use axum::http::StatusCode;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_http::AppState;
use cyberdyne_testkit::{Client, with_service, with_state};
use serde_json::{Value, json};
use sqlx::PgPool;

const PATH: &str = "/api/v1/admin/courses/logic/translations";

fn with_key(state: &mut AppState) {
    let key = ("OPENAI_API_KEY".to_owned(), "unused".to_owned());
    state.settings = Arc::new(Settings::from_vars([key]).unwrap());
}

/// A course with one text lesson.
async fn create(client: &Client) -> (Value, Value) {
    let editor = client.editor();
    let course = json!({ "title": "Logic", "description": "d", "level": "Beginner" });
    let course = editor.post("/api/v1/admin/courses", course).await.json();
    let lesson = json!({ "title": "Intro", "lessonType": "text", "textBody": "hi" });
    let lesson = editor.post("/api/v1/admin/courses/logic/lessons", lesson);
    let lesson = lesson.await.json();
    (course["id"].clone(), lesson["id"].clone())
}

async fn available(client: &Client) -> Value {
    client.editor().get(PATH).await.json()["available"].clone()
}

async fn run(pool: &PgPool, sql: &str, id: &Value) {
    sqlx::query(sql)
        .bind(id.as_str())
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_language_is_available_once_every_lesson_has_it() {
    with_service(|client, pool| async move {
        let (course, lesson) = create(&client).await;
        assert_eq!(available(&client).await, json!(["en"]));
        for language in ["pt-BR", "es"] {
            let sql = format!(
                "INSERT INTO course_translations (id, course_id, language, title, description, \
                 source_hash) VALUES (gen_random_uuid(), $1::uuid, '{language}', 'T', 'd', 'h')"
            );
            run(&pool, &sql, &course).await;
        }
        assert_eq!(available(&client).await, json!(["en"]));
        let sql = "INSERT INTO lesson_translations (id, lesson_id, language, title, text_body, \
                   source_hash) VALUES (gen_random_uuid(), $1::uuid, 'pt-BR', 'T', 'b', 'h')";
        run(&pool, sql, &lesson).await;
        assert_eq!(available(&client).await, json!(["en", "pt-BR"]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn translations_are_queued_once_and_failures_shown() {
    with_state(with_key, |client, pool| async move {
        create(&client).await;
        let editor = client.editor();
        let before = editor.get(PATH).await.json();
        assert_eq!(before["canTranslate"], true);
        assert_eq!(before["supported"], json!(["en", "pt-BR", "es", "fr"]));
        assert_eq!(before["jobs"], json!([]));

        let start = || editor.post("/api/v1/admin/courses/logic/translations/pt-BR", json!({}));
        for _ in 0..2 {
            let started = start().await;
            assert_eq!(started.status, StatusCode::ACCEPTED);
            let expected = json!({ "slug": "logic", "language": "pt-BR", "status": "started" });
            assert_eq!(started.json(), expected);
        }
        let failed = "UPDATE translation_jobs SET status = 'failed', attempts = 3, \
                      error = 'lesson \"Intro\"' WHERE course_slug = $1";
        run(&pool, failed, &json!("logic")).await;
        let jobs = editor.get(PATH).await.json()["jobs"].clone();
        assert_eq!(jobs.as_array().unwrap().len(), 1);
        assert_eq!(
            (&jobs[0]["status"], &jobs[0]["attempts"]),
            (&json!("failed"), &json!(3))
        );
        assert_eq!(jobs[0]["error"], "lesson \"Intro\"");
        assert!(jobs[0]["updatedAt"].is_string());

        start().await;
        let retried = editor.get(PATH).await.json()["jobs"][0].clone();
        assert_eq!(
            (&retried["status"], &retried["attempts"]),
            (&json!("pending"), &json!(0))
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn refused_translations() {
    with_state(with_key, |client, _| async move {
        create(&client).await;
        for (path, status) in [
            ("logic/translations/de", StatusCode::UNPROCESSABLE_ENTITY),
            ("logic/translations/en", StatusCode::UNPROCESSABLE_ENTITY),
            ("ghost/translations/es", StatusCode::NOT_FOUND),
        ] {
            let path = format!("/api/v1/admin/courses/{path}");
            assert_eq!(client.editor().post(&path, json!({})).await.status, status);
        }
        let unknown = "/api/v1/admin/courses/ghost/translations";
        assert_eq!(
            client.editor().get(unknown).await.status,
            StatusCode::NOT_FOUND
        );
    })
    .await;
    with_service(|client, _| async move {
        create(&client).await;
        let refused = client.editor().post(&format!("{PATH}/es"), json!({})).await;
        assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            client.editor().get(PATH).await.json()["canTranslate"],
            false
        );
    })
    .await;
}
