use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cyberdyne_testkit::{Client, Reply, with_state};
use serde_json::json;
use uuid::Uuid;

use crate::fakes::{Sees, used};

/// A published course about eigenvalues, and a draft nobody should be sent to.
pub const COURSE: &str = "
INSERT INTO courses (id, slug, title, description, level, status, created_at)
VALUES ('00000000-0000-0000-0000-0000000000c1', 'linear-algebra', 'Linear Algebra',
        'Vectors, matrices, eigenvalues and eigenvectors.', 'Beginner', 'published', now()),
       ('00000000-0000-0000-0000-0000000000c2', 'draft', 'Eigenvalues of a matrix',
        'Find the eigenvalues of matrix A', 'Beginner', 'draft', now());
INSERT INTO lessons (id, course_id, title, lesson_type, created_at)
VALUES ('00000000-0000-0000-0000-0000000000d1', '00000000-0000-0000-0000-0000000000c1',
        'Eigenvalues and eigenvectors', 'text', now());";

async fn scan(client: &Client, content_type: &str, size: usize) -> Reply {
    let head = format!(
        "--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"q.png\"\r\n\
         Content-Type: {content_type}\r\n\r\n"
    );
    let mut body = head.into_bytes();
    body.resize(body.len() + size, b'x');
    body.extend_from_slice(b"\r\n--b--\r\n");
    let request = Request::post("/api/v1/learning/scan")
        .header("content-type", "multipart/form-data; boundary=b")
        .body(Body::from(body))
        .unwrap();
    client.send(request).await
}

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(4)))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_covered_question_finds_its_course_and_lesson() {
    let seen = r#"{"question": "Find the eigenvalues of matrix A", "subject": "Math"}"#;
    with_state(
        |state| {
            state.vision_model = Arc::new(Sees(seen));
            Arc::make_mut(&mut state.settings).quota_scans_free_limit = Some(5);
        },
        |client, pool| async move {
            sqlx::raw_sql(COURSE).execute(&pool).await.unwrap();
            let client = learner(&client);
            let reply = scan(&client, "image/png", 64).await;
            assert_eq!(reply.status, StatusCode::OK);
            assert_eq!(reply.headers["x-quota-meter"], "scans");
            let body = reply.json();
            assert_eq!(body["noMatch"], false);
            assert_eq!(
                body["query"]["question"],
                "Find the eigenvalues of matrix A"
            );
            let matches = body["matches"].as_array().unwrap();
            assert!(matches.iter().all(|m| m["courseSlug"] == "linear-algebra"));
            assert!(matches.iter().any(|m| !m["lessonId"].is_null()));

            // Files that are refused are not counted.
            for (content_type, size, status, detail) in [
                (
                    "application/pdf",
                    9,
                    415,
                    "scan requires an image, got application/pdf",
                ),
                ("text/x-odd", 9, 415, "unsupported media type: text/x-odd"),
                (
                    "image/png",
                    10 * 1024 * 1024 + 1,
                    413,
                    "image exceeds maximum size",
                ),
            ] {
                let refused = scan(&client, content_type, size).await;
                assert_eq!(refused.status.as_u16(), status);
                assert_eq!(refused.json(), json!({ "detail": detail }));
            }
            for _ in 0..4 {
                let again = scan(&client, "image/png", 64).await;
                assert_eq!(again.status, StatusCode::OK);
            }
            assert_eq!(used(&pool).await, 5);
            let blocked = scan(&client, "image/png", 64).await;
            assert_eq!(blocked.status, StatusCode::PAYMENT_REQUIRED);
            assert_eq!(blocked.json()["detail"]["code"], "quota_exceeded");
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_uncovered_question_is_returned_as_read() {
    let seen = r#"{"question": "Explain Roman siege warfare tactics", "subject": "History",
                   "keywords": ["legion"]}"#;
    with_state(
        |state| state.vision_model = Arc::new(Sees(seen)),
        |client, pool| async move {
            sqlx::raw_sql(COURSE).execute(&pool).await.unwrap();
            let anonymous = scan(&client, "image/png", 64).await;
            assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
            // A service may scan too.
            let reply = scan(&client.with_token("service:bot"), "image/png", 64).await;
            assert_eq!(
                reply.json(),
                json!({
                    "query": {
                        "question": "Explain Roman siege warfare tactics",
                        "subject": "History",
                        "keywords": ["legion"],
                    },
                    "matches": [],
                    "noMatch": true,
                })
            );
        },
    )
    .await;
}
