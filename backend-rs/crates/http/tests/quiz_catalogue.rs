#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(0x44);

/// Published courses "alpha", in a category, and "beta", and a draft: each with a quiz of two
/// questions. The learner took alpha's twice, and beta's later.
const SEED: &str = "
    INSERT INTO courses (id, slug, title, description, level, status, mandatory, sort_order,
                         category_id, created_at)
    SELECT gen_random_uuid(), slug, upper(slug), 'd', 'Beginner', status, false, 1,
           (SELECT id FROM categories WHERE slug = 'programming' AND courses.slug = 'alpha'), now()
    FROM (VALUES ('beta', 'published'), ('alpha', 'published'), ('draft-course', 'draft'))
         AS courses (slug, status);
    INSERT INTO lessons (id, course_id, title, lesson_type, sort_order, created_at)
    SELECT gen_random_uuid(), id, slug || ' lesson', 'text', 1, now() FROM courses;
    INSERT INTO quizzes (id, lesson_id, passing_score, created_at)
    SELECT gen_random_uuid(), id, 70, now() FROM lessons;
    INSERT INTO quiz_questions (id, quiz_id, prompt, explanation, sort_order)
    SELECT gen_random_uuid(), id, 'q', '', n FROM quizzes, generate_series(0, 1) n;
    INSERT INTO quiz_attempts (id, user_id, quiz_id, lesson_id, score, passed, attempt_number,
                               answers, submitted_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000044', q.id, q.lesson_id, score,
           score >= 70, number, '{}', submitted::timestamptz
    FROM (VALUES ('alpha', 50, 1, '2026-01-01Z'), ('alpha', 90, 2, '2026-01-01Z'),
                 ('beta', 80, 1, '2026-02-01Z')) AS taken (slug, score, number, submitted)
    JOIN courses c ON c.slug = taken.slug
    JOIN lessons l ON l.course_id = c.id
    JOIN quizzes q ON q.lesson_id = l.id;";

async fn seeded(client: &Client, pool: &PgPool) -> Client {
    sqlx::raw_sql(SEED).execute(pool).await.unwrap();
    client.with_token(format!("user:{LEARNER}"))
}

async fn browse(client: &Client, query: &str) -> Value {
    let reply = client.get(&format!("/api/v1/quizzes{query}")).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

fn courses(page: &Value) -> Vec<&str> {
    let items = page["items"].as_array().unwrap().iter();
    items
        .map(|item| item["courseSlug"].as_str().unwrap())
        .collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn published_quizzes_are_listed_by_course() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        let page = browse(&learner, "").await;
        assert_eq!((courses(&page), &page["nextCursor"]), (vec!["alpha", "beta"], &Value::Null));
        let alpha = &page["items"][0];
        assert_eq!(alpha["lessonTitle"], "alpha lesson");
        assert_eq!((&alpha["questionCount"], &alpha["passingScore"]), (&json!(2), &json!(70)));
        assert_eq!(alpha["categorySlug"], "programming");
        assert_eq!(page["items"][1]["categorySlug"], Value::Null);
        assert_eq!(
            alpha["lastAttempt"],
            json!({ "score": 90, "passed": true, "attemptNumber": 2, "submittedAt": "2026-01-01T00:00:00Z" })
        );

        let other = client.with_token(format!("user:{}", Uuid::from_u128(1)));
        let page = browse(&other, "").await;
        assert_eq!(page["items"][0]["lastAttempt"], Value::Null);
        assert!(courses(&browse(&other, "?attempted=true").await).is_empty());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn attempted_quizzes_are_listed_latest_first() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        let page = browse(&learner, "?attempted=true").await;
        assert_eq!(
            (courses(&page), &page["nextCursor"]),
            (vec!["beta", "alpha"], &Value::Null)
        );
        assert_eq!(page["items"][1]["lastAttempt"]["score"], 90);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn quizzes_are_filtered() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        for (query, expected) in [
            ("?courseSlug=beta", &["beta"][..]),
            ("?domain=programming", &["alpha"]),
            ("?attempted=true&courseSlug=alpha", &["alpha"]),
            ("?attempted=true&domain=ghost", &[]),
        ] {
            assert_eq!(courses(&browse(&learner, query).await), expected, "{query}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn cursors_continue_after_the_last_item() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        for (view, order) in [
            ("", ["alpha", "beta"]),
            ("&attempted=true", ["beta", "alpha"]),
        ] {
            let first = browse(&learner, &format!("?limit=1{view}")).await;
            assert_eq!(courses(&first), order[..1]);
            let cursor = first["nextCursor"].as_str().unwrap();
            let second = browse(&learner, &format!("?limit=1&cursor={cursor}{view}")).await;
            assert_eq!(
                (courses(&second), &second["nextCursor"]),
                (order[1..].to_vec(), &Value::Null)
            );
            let restarted = browse(&learner, &format!("?cursor=not-a-cursor{view}")).await;
            assert_eq!(courses(&restarted), order);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn quizzes_submitted_at_the_same_instant_are_paged_once_each() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        let update = "UPDATE quiz_attempts SET submitted_at = '2026-01-01 00:00:00.000123Z'";
        sqlx::query(update).execute(&pool).await.unwrap();
        let first = browse(&learner, "?attempted=true&limit=1").await;
        let cursor = first["nextCursor"].as_str().unwrap();
        let second = browse(
            &learner,
            &format!("?attempted=true&limit=1&cursor={cursor}"),
        )
        .await;
        let mut seen = [courses(&first), courses(&second)].concat();
        seen.sort_unstable();
        assert_eq!(seen, ["alpha", "beta"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn page_sizes_are_bounded_and_callers_known() {
    with_service(|client, _| async move {
        let learner = client.with_token(format!("user:{LEARNER}"));
        for limit in ["0", "101"] {
            let reply = learner.get(&format!("/api/v1/quizzes?limit={limit}")).await;
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
        assert_eq!(
            client.get("/api/v1/quizzes").await.status,
            StatusCode::UNAUTHORIZED
        );
        let service = client.with_token("service:bot");
        assert_eq!(
            service.get("/api/v1/quizzes").await.status,
            StatusCode::FORBIDDEN
        );
    })
    .await;
}
