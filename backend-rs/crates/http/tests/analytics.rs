#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const MINE: &str = "/api/v1/analytics/me";
const OVERVIEW: &str = "/api/v1/admin/analytics/overview";
const LEARNER: Uuid = Uuid::from_u128(0x33);

/// The learner finished path p1, is on p2, took quiz 1 twice (60, then 90) and quiz 2 once (40),
/// finished the published course's only lesson, and started the draft's.
const SEED: &str = "
    DELETE FROM learning_paths;
    DELETE FROM learning_modules;
    INSERT INTO enrollments (id, user_id, path_slug, started_at, status)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000033', slug, now(), status
    FROM (VALUES ('p1', 'completed'), ('p2', 'active')) AS enrolled (slug, status);
    INSERT INTO module_progress (id, user_id, module_slug, percent, started_at, completed_at)
    VALUES (gen_random_uuid(), '00000000-0000-0000-0000-000000000033', 'm1', 100, now(), now()),
           (gen_random_uuid(), '00000000-0000-0000-0000-000000000033', 'm2', 50, now(), NULL);
    INSERT INTO certificates (id, user_id, path_slug, issued_at, verification_hash, signed_payload)
    VALUES (gen_random_uuid(), '00000000-0000-0000-0000-000000000033', 'p1', now(), 'h', 's');
    INSERT INTO learning_modules (slug, title, category, description, level, duration, icon,
                                  topics, sort_order, course_slugs)
    SELECT slug, slug, 'c', 'd', 'Beginner', '1h', 'x', '[]', 1, '[]'
    FROM unnest(ARRAY['m1', 'm2']) slug;
    INSERT INTO learning_paths (slug, title, description, module_slugs, estimated_time, icon,
                                sort_order)
    VALUES ('p1', 'P1', 'd', '[]', '4w', 'x', 1);
    INSERT INTO courses (id, slug, title, description, level, status, mandatory, sort_order,
                         created_at)
    SELECT gen_random_uuid(), status, status, 'd', 'Beginner', status, false, 1, now()
    FROM unnest(ARRAY['published', 'draft']) status;
    INSERT INTO lessons (id, course_id, title, lesson_type, sort_order, created_at)
    SELECT gen_random_uuid(), id, slug, 'quiz', 1, now() FROM courses;
    INSERT INTO quizzes (id, lesson_id, passing_score, created_at)
    SELECT gen_random_uuid(), id, 70, now() FROM lessons;
    INSERT INTO quiz_attempts (id, user_id, quiz_id, lesson_id, score, passed, attempt_number,
                               answers, submitted_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000033', q.id, l.id, score,
           score >= 70, number, '{}', now()
    FROM (VALUES ('published', 60, 1), ('published', 90, 2), ('draft', 40, 1))
         AS taken (slug, score, number)
    JOIN lessons l ON l.title = taken.slug
    JOIN quizzes q ON q.lesson_id = l.id;
    INSERT INTO lesson_progress (id, user_id, course_id, lesson_id, percent, started_at,
                                 completed_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000033', course_id, id,
           CASE title WHEN 'draft' THEN 30 ELSE 100 END, now(),
           CASE title WHEN 'draft' THEN NULL ELSE now() END
    FROM lessons;";

async fn seeded(client: &Client, pool: &PgPool) -> Client {
    sqlx::raw_sql(SEED).execute(pool).await.unwrap();
    client.with_token(format!("user:{LEARNER}"))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_learners_dashboard() {
    with_service(|client, pool| async move {
        let learner = seeded(&client, &pool).await;
        assert_eq!(
            learner.get(MINE).await.json(),
            json!({
                "enrolledPaths": 2, "completedPaths": 1, "activePaths": 1,
                "completedModules": 1, "inProgressModules": 1, "avgModulePercent": 75.0,
                "quizzesAttempted": 2, "quizzesPassed": 1, "quizPassRate": 50.0,
                "avgQuizScore": 65.0, "totalQuizAttempts": 3, "certificates": 1,
                "completedCourses": 1, "inProgressCourses": 1,
            })
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_platform_overview() {
    with_service(|client, pool| async move {
        seeded(&client, &pool).await;
        assert_eq!(
            client.editor().get(OVERVIEW).await.json(),
            json!({
                "totalLearners": 1, "totalEnrollments": 2, "completedEnrollments": 1,
                "enrollmentCompletionRate": 50.0, "publishedCourses": 1, "draftCourses": 1,
                "totalModules": 2, "totalPaths": 1, "totalCertificates": 1,
                "totalQuizAttempts": 3, "quizPassRate": 33.3, "avgQuizScore": 63.3,
            })
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_empty_dashboard_is_all_zero() {
    with_service(|client, _| async move {
        let learner = client.with_token(format!("user:{LEARNER}"));
        let dashboard = learner.get(MINE).await.json();
        let mut values = dashboard.as_object().unwrap().values();
        assert!(values.all(|value| value.as_f64() == Some(0.0)));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn dashboards_need_the_right_caller() {
    with_service(|client, _| async move {
        assert_eq!(client.get(MINE).await.status, StatusCode::UNAUTHORIZED);
        assert_eq!(client.get(OVERVIEW).await.status, StatusCode::UNAUTHORIZED);
        let learner = client.with_token(format!("user:{LEARNER}"));
        assert_eq!(learner.get(OVERVIEW).await.status, StatusCode::FORBIDDEN);
        let service = client.with_token("service:bot");
        assert_eq!(service.get(MINE).await.status, StatusCode::FORBIDDEN);
    })
    .await;
}
