#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const PATH: &str = "/api/v1/achievements/me";
const LEARNER: Uuid = Uuid::from_u128(0x88);

/// One course certificate, a finished module, and two passed quizzes, one of them perfect.
const SEED: &str = "
    INSERT INTO course_certificates (id, user_id, course_slug, issued_at, verification_hash,
                                     signed_payload)
    VALUES (gen_random_uuid(), '00000000-0000-0000-0000-000000000088', 'c1', now(), 'h', 'p');
    INSERT INTO module_progress (id, user_id, module_slug, percent, started_at)
    VALUES (gen_random_uuid(), '00000000-0000-0000-0000-000000000088', 'm1', 100, now());
    INSERT INTO courses (id, slug, title, description, level, status, mandatory, sort_order,
                         created_at)
    VALUES (gen_random_uuid(), 'c1', 'C1', 'd', 'Beginner', 'published', false, 0, now());
    INSERT INTO lessons (id, course_id, title, lesson_type, sort_order, created_at)
    SELECT gen_random_uuid(), id, 'l', 'quiz', n, now() FROM courses, generate_series(1, 2) n;
    INSERT INTO quizzes (id, lesson_id, passing_score, created_at)
    SELECT gen_random_uuid(), id, 70, now() FROM lessons;
    INSERT INTO quiz_attempts (id, user_id, quiz_id, lesson_id, score, passed, attempt_number,
                               answers, submitted_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000088', q.id, l.id,
           CASE l.sort_order WHEN 1 THEN 85 ELSE 100 END, true, attempt, '{}', now()
    FROM quizzes q JOIN lessons l ON l.id = q.lesson_id, generate_series(1, 2) attempt;";

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{LEARNER}"))
}

fn achievement<'a>(all: &'a Value, key: &str) -> &'a Value {
    let mut all = all.as_array().unwrap().iter();
    all.find(|achievement| achievement["key"] == key).unwrap()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_new_learner_has_nothing_yet() {
    with_service(|client, pool| async move {
        let all = learner(&client).get(PATH).await.json();
        let all = all.as_array().unwrap();
        assert_eq!(all.len(), 9);
        let is_ahead = |a: &Value| a["earnedAt"].is_null() && a["progress"]["current"] == 0;
        assert!(all.iter().all(is_ahead));
        let recorded: i64 = sqlx::query_scalar("SELECT count(*) FROM user_achievements")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(recorded, 0);
        assert_eq!(client.get(PATH).await.status, StatusCode::UNAUTHORIZED);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn achievements_are_awarded_once_and_keep_their_date() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
        let first = learner(&client).get(PATH).await.json();
        for key in ["first_course", "first_quiz", "first_certificate"] {
            assert!(achievement(&first, key)["earnedAt"].is_string(), "{key}");
            assert_eq!(achievement(&first, key)["id"], key);
        }
        for (key, current, target) in [
            ("five_courses", 1, 5),
            ("quiz_master", 2, 10),
            ("perfectionist", 1, 5),
            ("module_explorer", 1, 5),
        ] {
            let achievement = achievement(&first, key);
            assert_eq!(achievement["earnedAt"], Value::Null);
            assert_eq!(
                achievement["progress"],
                json!({ "current": current, "target": target })
            );
        }
        assert_eq!(learner(&client).get(PATH).await.json(), first);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn simultaneous_first_reads_award_once() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
        let reads = (0..6).map(|_| {
            let learner = learner(&client);
            tokio::spawn(async move { learner.get(PATH).await.status })
        });
        for read in reads.collect::<Vec<_>>() {
            assert_eq!(read.await.unwrap(), StatusCode::OK);
        }
        let recorded: i64 = sqlx::query_scalar("SELECT count(*) FROM user_achievements")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(recorded, 3);
    })
    .await;
}
