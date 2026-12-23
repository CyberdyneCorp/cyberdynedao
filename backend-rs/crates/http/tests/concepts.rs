#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, Reply, with_service};
use serde_json::{Value, json};

const ADMIN: &str = "/api/v1/admin/concepts";
const PUBLIC: &str = "/api/v1/concepts";

fn payload(slug: &str, title: &str, domain: &str) -> Value {
    json!({
        "slug": slug, "title": title, "domain": domain,
        "summary": format!("Summary for {slug}."), "formula": "V = I·R",
    })
}

async fn create(client: &Client, slug: &str) -> Reply {
    client
        .editor()
        .post(ADMIN, payload(slug, slug, "Electronics"))
        .await
}

async fn browse(client: &Client, query: &str) -> (Vec<String>, Value) {
    let page = client.get(&format!("{PUBLIC}{query}")).await.json();
    let items = page["items"].as_array().unwrap();
    let slugs = items
        .iter()
        .map(|item| item["slug"].as_str().unwrap().to_owned())
        .collect();
    (slugs, page["nextCursor"].clone())
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn created_concepts_are_public() {
    with_service(|client, _| async move {
        let created = create(&client, "ohms-law").await;
        assert_eq!(created.status, StatusCode::CREATED);
        assert_eq!(created.json()["formula"], "V = I·R");
        let read = client.get("/api/v1/concepts/ohms-law").await;
        assert_eq!(read.status, StatusCode::OK);
        assert_eq!(read.json(), created.json());
        assert_eq!(browse(&client, "").await.0, ["ohms-law"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn duplicates_conflict_and_bad_slugs_are_rejected() {
    with_service(|client, _| async move {
        create(&client, "kvl").await;
        let duplicate = create(&client, "kvl").await;
        assert_eq!(duplicate.status, StatusCode::CONFLICT);
        assert_eq!(
            duplicate.json(),
            json!({ "detail": "concept 'kvl' already exists" })
        );
        let invalid = create(&client, "Not A Slug").await;
        assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
        let detail = "slug must be kebab-case ([a-z0-9-]), got 'Not A Slug'";
        assert_eq!(invalid.json(), json!({ "detail": detail }));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn update_and_delete() {
    with_service(|client, _| async move {
        let (editor, path) = (client.editor(), "/api/v1/admin/concepts/kcl");
        let body = payload("kcl", "Kirchhoff Current Law", "Electronics");
        assert_eq!(
            editor.put(path, body.clone()).await.status,
            StatusCode::NOT_FOUND
        );
        create(&client, "kcl").await;
        let updated = editor.put(path, body).await;
        assert_eq!(updated.status, StatusCode::OK);
        assert_eq!(updated.json()["title"], "Kirchhoff Current Law");
        let deleted = editor.delete(path).await;
        assert_eq!(
            (deleted.status, deleted.bytes.len()),
            (StatusCode::NO_CONTENT, 0)
        );
        assert_eq!(
            client.get("/api/v1/concepts/kcl").await.status,
            StatusCode::NOT_FOUND
        );
        assert_eq!(editor.delete(path).await.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn search_and_domain_filter() {
    with_service(|client, _| async move {
        client
            .editor()
            .post(ADMIN, payload("fourier", "Fourier", "Math"))
            .await;
        create(&client, "ohms-law").await;
        assert_eq!(browse(&client, "?domain=Math").await.0, ["fourier"]);
        assert_eq!(browse(&client, "?q=FOURIER").await.0, ["fourier"]);
        assert_eq!(browse(&client, "?q=").await.0, ["fourier", "ohms-law"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pages_follow_the_cursor() {
    with_service(|client, _| async move {
        for slug in ["a-one", "b-two", "c-three"] {
            create(&client, slug).await;
        }
        let (first, cursor) = browse(&client, "?limit=2").await;
        assert_eq!(first, ["a-one", "b-two"]);
        let next = format!("?limit=2&cursor={}", cursor.as_str().unwrap());
        assert_eq!(
            browse(&client, &next).await,
            (vec!["c-three".to_owned()], Value::Null)
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn authoring_requires_an_editor_before_checking_input() {
    with_service(|client, _| async move {
        assert_eq!(
            client.post(ADMIN, json!({})).await.status,
            StatusCode::UNAUTHORIZED
        );
        let user = client.with_token("user:00000000-0000-0000-0000-000000000002");
        assert_eq!(
            user.post(ADMIN, json!({})).await.status,
            StatusCode::FORBIDDEN
        );
        let editor = client.editor().post(ADMIN, json!({})).await;
        assert_eq!(editor.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(editor.json()["detail"][0]["loc"], json!(["body", "slug"]));
    })
    .await;
}
