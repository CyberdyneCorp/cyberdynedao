#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};

const FAVORITES: &str = "/api/v1/me/favorites";
const RECENT: &str = "/api/v1/me/recent";
const MISSING: &str = "00000000-0000-0000-0000-000000000009";

fn learner(client: &Client) -> Client {
    client.with_token("user:22222222-2222-2222-2222-222222222222")
}

fn other(client: &Client) -> Client {
    client.with_token("user:33333333-3333-3333-3333-333333333333")
}

async fn references(client: &Client, path: &str) -> Vec<Value> {
    let items = client.get(path).await.json();
    let reference = |item: &Value| item["ref"].clone();
    items.as_array().unwrap().iter().map(reference).collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn favorites_are_added_listed_and_removed() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let item = json!({ "type": "course", "ref": "quantum-101" });
        let created = me.post(FAVORITES, item).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let body = created.json();
        assert_eq!(
            (&body["type"], &body["ref"]),
            (&json!("course"), &json!("quantum-101"))
        );
        me.post(FAVORITES, json!({ "type": "lesson", "ref": "l1" }))
            .await;
        assert_eq!(
            references(&me, FAVORITES).await,
            ["l1", "quantum-101"],
            "newest first"
        );
        assert_eq!(me.get(FAVORITES).await.json()[1], body);

        let path = format!("{FAVORITES}/{}", body["id"].as_str().unwrap());
        assert_eq!(me.delete(&path).await.status, StatusCode::NO_CONTENT);
        assert_eq!(references(&me, FAVORITES).await, ["l1"]);
        assert_eq!(me.delete(&path).await.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn adding_a_favorite_twice_returns_the_first() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let item = json!({ "type": "lesson", "ref": "l1" });
        let first = me.post(FAVORITES, item.clone()).await;
        let second = me.post(FAVORITES, item).await;
        assert_eq!(second.status, StatusCode::CREATED);
        assert_eq!(first.json(), second.json());
        assert_eq!(references(&me, FAVORITES).await.len(), 1);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn viewing_again_moves_an_item_to_the_front() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let view = |reference: &str| {
            let (me, item) = (me.clone(), json!({ "type": "course", "ref": reference }));
            async move { me.post(RECENT, item).await.json() }
        };
        let first = view("a").await;
        view("b").await;
        let again = view("a").await;
        assert_eq!(first["id"], again["id"]);
        assert!(again["viewedAt"].as_str() > first["viewedAt"].as_str());
        assert_eq!(references(&me, RECENT).await, ["a", "b"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn recent_views_are_limited() {
    with_service(|client, _| async move {
        let me = learner(&client);
        for number in 0..22 {
            let item = json!({ "type": "note", "ref": format!("n{number}") });
            me.post(RECENT, item).await;
        }
        assert_eq!(references(&me, RECENT).await.len(), 20);
        assert_eq!(
            references(&me, &format!("{RECENT}?limit=2")).await,
            ["n21", "n20"]
        );
        assert_eq!(
            references(&me, &format!("{RECENT}?limit=100")).await.len(),
            22
        );
        for limit in [0, 101] {
            let refused = me.get(&format!("{RECENT}?limit={limit}")).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn bookmarks_are_private() {
    with_service(|client, _| async move {
        let (me, other) = (learner(&client), other(&client));
        let item = json!({ "type": "course", "ref": "mine" });
        let mine = me.post(FAVORITES, item.clone()).await.json();
        me.post(RECENT, item.clone()).await;
        assert!(references(&other, FAVORITES).await.is_empty());
        assert!(references(&other, RECENT).await.is_empty());

        let path = format!("{FAVORITES}/{}", mine["id"].as_str().unwrap());
        let refused = other.delete(&path).await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
        let detail = format!("favorite {} not found", mine["id"].as_str().unwrap());
        assert_eq!(refused.json(), json!({ "detail": detail }));

        // The same item is a separate bookmark for each person.
        let theirs = other.post(FAVORITES, item.clone()).await.json();
        assert_ne!(theirs["id"], mine["id"]);
        let viewed = me.get(RECENT).await.json();
        other.post(RECENT, item).await;
        assert_eq!(me.get(RECENT).await.json(), viewed);
        assert_eq!(me.get(FAVORITES).await.json(), json!([mine]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn bad_input_and_callers_are_refused() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let bogus = json!({ "type": "bogus", "ref": "x" });
        for path in [FAVORITES, RECENT] {
            let refused = me.post(path, bogus.clone()).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
        let item = json!({ "type": "note", "ref": "x" });
        let one = format!("{FAVORITES}/{MISSING}");
        for (caller, status) in [
            (client.clone(), StatusCode::UNAUTHORIZED),
            (client.with_token("service:bot"), StatusCode::FORBIDDEN),
        ] {
            for path in [FAVORITES, RECENT] {
                assert_eq!(caller.get(path).await.status, status);
                assert_eq!(caller.post(path, item.clone()).await.status, status);
            }
            assert_eq!(caller.delete(&one).await.status, status);
        }
    })
    .await;
}
