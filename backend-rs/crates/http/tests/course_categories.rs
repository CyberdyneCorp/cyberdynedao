#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const ADMIN: &str = "/api/v1/admin/categories";

async fn create(client: &Client, name: &str, parent: &Value) -> Value {
    let body = json!({ "name": name, "icon": "🤖", "parentId": parent });
    let created = client.editor().post(ADMIN, body).await;
    assert_eq!(created.status, StatusCode::CREATED);
    created.json()
}

fn path(category: &Value) -> String {
    format!("{ADMIN}/{}", category["id"].as_str().unwrap())
}

/// The migrations bring categories of their own.
async fn is_listed(client: &Client, slug: &str) -> bool {
    let listed = client.get("/api/v1/categories").await.json();
    listed.as_array().unwrap().iter().any(|c| c["slug"] == slug)
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn categories_are_given_to_courses() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let category = create(&client, "Quantum", &Value::Null).await;
        assert_eq!(
            (&category["slug"], &category["icon"]),
            (&json!("quantum"), &json!("🤖"))
        );
        assert!(is_listed(&client, "quantum").await);
        let again = editor.post(ADMIN, json!({ "name": "Quantum" })).await;
        assert_eq!(again.status, StatusCode::CONFLICT);

        let course = json!({ "title": "Bots", "description": "d", "level": "Beginner" });
        let course = editor.post("/api/v1/admin/courses", course).await.json();
        assert_eq!(course["category"], Value::Null);
        let assign = async |id: Value| {
            let body = json!({ "categoryId": id });
            editor
                .put("/api/v1/admin/courses/bots/category", body)
                .await
        };
        let assigned = assign(category["id"].clone()).await.json();
        assert_eq!(assigned["category"]["slug"], "quantum");
        let unknown = assign(json!(Uuid::new_v4())).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        assert_eq!(assign(Value::Null).await.json()["category"], Value::Null);

        assign(category["id"].clone()).await;
        assert_eq!(
            editor.delete(&path(&category)).await.status,
            StatusCode::NO_CONTENT
        );
        assert!(!is_listed(&client, "quantum").await);
        let course = editor.get("/api/v1/courses/bots").await.json();
        assert_eq!(course["category"], Value::Null);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn categories_nest_one_level() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let group = create(&client, "Group", &Value::Null).await;
        let other = create(&client, "Other", &Value::Null).await;
        let child = create(&client, "Child", &group["id"]).await;
        assert_eq!(child["parentId"], group["id"]);

        for (parent, status) in [
            (child["id"].clone(), StatusCode::UNPROCESSABLE_ENTITY),
            (json!(Uuid::new_v4()), StatusCode::NOT_FOUND),
        ] {
            let body = json!({ "name": "Rust", "parentId": parent });
            assert_eq!(editor.post(ADMIN, body).await.status, status);
        }

        let body = json!({ "name": "Langs", "parentId": other["id"] });
        let moved = editor.patch(&path(&child), body).await.json();
        assert_eq!(
            (&moved["name"], &moved["parentId"]),
            (&json!("Langs"), &other["id"])
        );
        let renamed = editor
            .patch(&path(&child), json!({ "name": "L" }))
            .await
            .json();
        assert_eq!(renamed["parentId"], other["id"], "a parent left out stays");
        let cleared = editor
            .patch(&path(&child), json!({ "parentId": null }))
            .await;
        assert_eq!(cleared.json()["parentId"], Value::Null);

        let itself = json!({ "parentId": child["id"] });
        let refused = editor.patch(&path(&child), itself).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        let unknown = format!("{ADMIN}/{}", Uuid::new_v4());
        let unknown = editor.patch(&unknown, json!({ "name": "x" })).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_list_revalidates_with_its_etag() {
    with_service(|client, _| async move {
        let first = client.get("/api/v1/categories").await;
        assert_eq!(first.status, StatusCode::OK);
        let etag = first.headers["etag"].clone();
        let request = Request::get("/api/v1/categories").header("if-none-match", etag);
        let again = client.send(request.body(Body::empty()).unwrap()).await;
        assert_eq!(again.status, StatusCode::NOT_MODIFIED);
        assert!(again.bytes.is_empty());
    })
    .await;
}
