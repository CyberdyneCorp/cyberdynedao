//! Marketing pages, as seeded by the migrations.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};

async fn read(client: &Client, page: &str) -> Value {
    let reply = client.get(&format!("/api/v1/content/{page}")).await;
    assert_eq!(reply.status, StatusCode::OK, "{page}");
    reply.json()
}

fn keys(value: &Value) -> Vec<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pages_are_camel_case_in_contract_order() {
    with_service(|client, _| async move {
        assert_eq!(
            keys(&read(&client, "team").await[0]),
            ["id", "name", "title", "imageUrl", "bio", "tags", "palette"]
        );
        assert_eq!(
            keys(&read(&client, "cyberdyne").await),
            [
                "heroTagline",
                "introLead",
                "introBullets",
                "domains",
                "beliefs",
                "targetUsers",
                "tokenomicsRows",
                "tokenUtilityPoints",
                "exampleEconomics",
                "roadmapPhases",
                "closingHeadline",
                "closingBody"
            ]
        );
        let services = read(&client, "services").await;
        assert_eq!(
            keys(&services),
            [
                "sections",
                "heroSubtitle",
                "workflowSteps",
                "whyPoints",
                "ctaHeadline",
                "ctaBody",
                "ctaPills"
            ]
        );
        assert_eq!(
            keys(&services["sections"][0]["bullets"][0]),
            ["title", "description"]
        );
        let contact = read(&client, "contact").await;
        assert_eq!(contact["intro"]["headline"], "Let's talk");
        assert!(contact["methods"][0]["brandRgb"].is_string());
        assert_eq!(
            keys(&read(&client, "resources").await[0]["links"][0]),
            ["label", "href", "disabled"]
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn projects_without_extra_features_have_null() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(
            "DELETE FROM projects;
             INSERT INTO projects (id, name, icon, description, features, extra_features, palette,
                                   status, sort_order) VALUES
               ('c', 'C', 'i', 'd', '[]', '[\"x\"]', 'blue', 'live', 2),
               ('b', 'B', 'i', 'd', '[\"f\"]', 'null', 'blue', 'live', 1),
               ('a', 'A', 'i', 'd', '[]', '[]', 'blue', 'live', 1),
               ('d', 'D', 'i', 'd', '[]', NULL, 'blue', 'live', 3)",
        )
        .execute(&pool)
        .await
        .unwrap();
        let projects = read(&client, "projects").await;
        let extras: Vec<_> = projects
            .as_array()
            .unwrap()
            .iter()
            .map(|project| (&project["id"], &project["extraFeatures"]))
            .collect();
        assert_eq!(
            json!(extras),
            json!([["a", null], ["b", null], ["c", ["x"]], ["d", null]])
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn missing_pages_are_404_and_empty_lists_are_fine() {
    with_service(|client, pool| async move {
        sqlx::raw_sql(
            "DELETE FROM content_pages; DELETE FROM team_members; DELETE FROM resource_groups",
        )
        .execute(&pool)
        .await
        .unwrap();
        for (page, detail) in [
            ("cyberdyne", "cyberdyne page not seeded"),
            ("services", "services-meta not seeded"),
            ("contact", "contact-meta not seeded"),
        ] {
            let reply = client.get(&format!("/api/v1/content/{page}")).await;
            assert_eq!(reply.status, StatusCode::NOT_FOUND);
            assert_eq!(reply.json(), json!({ "detail": detail }));
        }
        assert_eq!(read(&client, "team").await, json!([]));
        assert_eq!(read(&client, "resources").await, json!([]));
    })
    .await;
}
