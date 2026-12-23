#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::json;
use uuid::Uuid;

const PATH: &str = "/api/v1/recommendations/me";

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(0x22)))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_new_learner_is_offered_beginner_courses_first() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(
            "INSERT INTO courses (id, slug, title, description, level, status, mandatory,
                                  sort_order, created_at)
             SELECT gen_random_uuid(), slug, title, 'd', level, status, false, 0, now()
             FROM (VALUES ('advanced', 'Advanced Topic', 'Advanced', 'published'),
                          ('start', 'Getting Started', 'Beginner', 'published'),
                          ('draft', 'Draft', 'Beginner', 'draft'))
                  AS course (slug, title, level, status)",
        )
        .execute(&pool)
        .await
        .unwrap();
        let first = learner(&client).get(PATH).await.json();
        assert!(first["summary"].as_str().unwrap().contains("offline"));
        let course = |slug: &str, title: &str, level: &str, reason: &str| {
            json!({ "slug": slug, "title": title, "level": level, "reason": reason })
        };
        assert_eq!(
            first["courses"],
            json!([
                course("start", "Getting Started", "Beginner", "Matches your current level"),
                course("advanced", "Advanced Topic", "Advanced", "A step up to stretch your skills"),
            ])
        );

        // Asking again is answered from memory.
        sqlx::raw_sql("DELETE FROM courses").execute(&pool).await.unwrap();
        assert_eq!(learner(&client).get(PATH).await.json(), first);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_empty_catalogue_recommends_nothing() {
    with_service(|client, _| async move {
        let reply = learner(&client).get(PATH).await.json();
        assert_eq!(reply["courses"], json!([]));
        assert!(
            reply["summary"]
                .as_str()
                .unwrap()
                .contains("no published courses")
        );
        assert_eq!(client.get(PATH).await.status, StatusCode::UNAUTHORIZED);
        let service = client.with_token("service:bot");
        assert_eq!(service.get(PATH).await.status, StatusCode::FORBIDDEN);
    })
    .await;
}
