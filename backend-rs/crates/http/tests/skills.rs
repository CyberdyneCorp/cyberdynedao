#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::with_service;
use serde_json::json;
use uuid::Uuid;

/// Linear algebra, finished with a best score of 80 on its quiz; differential equations, a
/// quarter done; and programming, not started. Drafts do not count.
const SEED: &str = "
    DELETE FROM categories;
    INSERT INTO categories (id, slug, name, icon, sort_order, created_at)
    SELECT gen_random_uuid(), slug, name, '', 0, now()
    FROM (VALUES ('eng-math', 'Engineering Math'), ('linalg', 'Linear Algebra'),
                 ('diffeq', 'Differential Equations'), ('programming', 'Programming'))
         AS category (slug, name);
    UPDATE categories SET parent_id = (SELECT id FROM categories WHERE slug = 'eng-math')
    WHERE slug IN ('linalg', 'diffeq');
    INSERT INTO courses (id, slug, title, description, level, status, mandatory, sort_order,
                         category_id, created_at)
    SELECT gen_random_uuid(), course.slug, course.slug, 'd', 'Beginner', status, false, 1,
           category.id, now()
    FROM (VALUES ('linalg-101', 'linalg', 'published'), ('diffeq-101', 'diffeq', 'published'),
                 ('py-101', 'programming', 'published'), ('draft-x', 'linalg', 'draft'))
         AS course (slug, category, status)
    JOIN categories category ON category.slug = course.category;
    INSERT INTO lessons (id, course_id, title, lesson_type, sort_order, created_at)
    SELECT gen_random_uuid(), id, slug, 'text', n, now() FROM courses, generate_series(1, 2) n;
    INSERT INTO lesson_progress (id, user_id, course_id, lesson_id, percent, started_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000077', course_id, id,
           CASE title WHEN 'linalg-101' THEN 100 ELSE 10 + 10 * sort_order END, now()
    FROM lessons WHERE title IN ('linalg-101', 'diffeq-101');
    INSERT INTO quizzes (id, lesson_id, passing_score, created_at)
    SELECT gen_random_uuid(), id, 70, now() FROM lessons
    WHERE title = 'linalg-101' AND sort_order = 1;
    INSERT INTO quiz_attempts (id, user_id, quiz_id, lesson_id, score, passed, attempt_number,
                               answers, submitted_at)
    SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000077', id, lesson_id, 40 + 20 * n,
           n > 1, n, '{}', now() FROM quizzes, generate_series(1, 2) n;";

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_skill_map() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
        let learner = client.with_token(format!("user:{}", Uuid::from_u128(0x77)));
        let skill = |id: &str, name: &str, domain: &str, mastery: i64| {
            json!({
                "id": id, "name": name, "domain": domain, "mastery": mastery,
                "courseCount": 1, "weak": mastery < 40,
            })
        };
        // Progress is 20 and 30 on two lessons of differential equations.
        assert_eq!(
            learner.get("/api/v1/skills/me").await.json(),
            json!({
                "skills": [
                    skill("diffeq", "Differential Equations", "Engineering Math", 25),
                    skill("linalg", "Linear Algebra", "Engineering Math", 92),
                    skill("programming", "Programming", "Programming", 0),
                ],
                "weakAreas": ["diffeq", "programming"],
                "suggestions": ["py-101", "diffeq-101"],
            })
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_skill_map_needs_a_learner() {
    with_service(|client, _| async move {
        let status =
            async |client: cyberdyne_testkit::Client| client.get("/api/v1/skills/me").await.status;
        assert_eq!(
            status(client.with_token("service:bot")).await,
            StatusCode::FORBIDDEN
        );
        assert_eq!(status(client).await, StatusCode::UNAUTHORIZED);
    })
    .await;
}
