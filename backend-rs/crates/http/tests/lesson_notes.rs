#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const LESSON: &str = "/api/v1/lessons/l1/notes";
const NOTES: &str = "/api/v1/notes";

fn learner(client: &Client) -> Client {
    client.with_token("user:d4d4d4d4-d4d4-d4d4-d4d4-d4d4d4d4d4d4")
}

fn other(client: &Client) -> Client {
    client.with_token("user:e5e5e5e5-e5e5-e5e5-e5e5-e5e5e5e5e5e5")
}

fn payload(body: &str) -> Value {
    json!({ "courseSlug": "rotational-motion", "body": body, "quote": "highlighted" })
}

fn with_id(body: &str, id: Uuid) -> Value {
    let mut payload = payload(body);
    payload["id"] = json!(id);
    payload
}

fn path_of(note: &Value) -> String {
    format!("{NOTES}/{}", note["id"].as_str().unwrap())
}

fn bodies(notes: &Value) -> Vec<Value> {
    let body = |note: &Value| note["body"].clone();
    notes.as_array().unwrap().iter().map(body).collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn notes_are_listed_by_lesson_and_by_course() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let created = me.post(LESSON, payload("my note")).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let note = created.json();
        assert_eq!(
            (&note["lessonId"], &note["quote"]),
            (&json!("l1"), &json!("highlighted"))
        );
        assert_eq!(me.get(LESSON).await.json(), json!([note]));
        let elsewhere = json!({ "courseSlug": "optics", "body": "second" });
        me.post("/api/v1/lessons/l2/notes", elsewhere).await;

        let course = me
            .get(&format!("{NOTES}?courseSlug=rotational-motion"))
            .await
            .json();
        assert_eq!(course, json!({ "items": [note], "nextCursor": null }));
        let all = me.get(NOTES).await.json();
        assert_eq!(bodies(&all["items"]), ["second", "my note"], "newest first");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn syncing_the_same_id_replaces_the_note() {
    with_service(|client, _| async move {
        let (me, id) = (learner(&client), Uuid::from_u128(5));
        let first = me.post(LESSON, with_id("v1", id)).await;
        assert_eq!(
            (first.status, first.json()["id"].clone()),
            (StatusCode::CREATED, json!(id))
        );
        let second = me.post(LESSON, with_id("v2", id)).await;
        assert_eq!(
            (second.status, second.json()["id"].clone()),
            (StatusCode::OK, json!(id))
        );

        let notes = me.get(LESSON).await.json();
        assert_eq!(bodies(&notes), ["v2"]);
        assert_eq!(
            notes[0]["createdAt"],
            first.json()["createdAt"],
            "stored once"
        );
        assert_eq!(notes[0]["updatedAt"], second.json()["updatedAt"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn notes_are_edited_and_deleted() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let path = path_of(&me.post(LESSON, payload("b")).await.json());
        let edited = me.patch(&path, json!({ "body": "edited" })).await;
        assert_eq!(edited.status, StatusCode::OK);
        assert_eq!(edited.json()["body"], "edited");
        assert_eq!(edited.json()["quote"], "highlighted");
        let cleared = me.patch(&path, json!({ "quote": null })).await.json();
        assert_eq!(
            (&cleared["body"], &cleared["quote"]),
            (&json!("edited"), &Value::Null)
        );
        assert_eq!(me.get(LESSON).await.json(), json!([cleared]));

        assert_eq!(me.delete(&path).await.status, StatusCode::NO_CONTENT);
        assert_eq!(me.get(LESSON).await.json(), json!([]));
        let missing = me.patch(&path, json!({ "body": "x" })).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        assert_eq!(me.delete(&path).await.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn blank_bodies_are_refused() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let refused = me.post(LESSON, payload("   ")).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            refused.json(),
            json!({ "detail": "body must be 1..10000 chars" })
        );
        let path = path_of(&me.post(LESSON, payload("b")).await.json());
        let refused = me.patch(&path, json!({ "body": " " })).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(bodies(&me.get(LESSON).await.json()), ["b"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pages_follow_the_cursor() {
    with_service(|client, _| async move {
        let me = learner(&client);
        for body in ["n0", "n1", "n2"] {
            me.post(LESSON, payload(body)).await;
        }
        let first = me.get(&format!("{NOTES}?limit=2")).await.json();
        assert_eq!(bodies(&first["items"]), ["n2", "n1"]);
        let cursor = first["nextCursor"].as_str().unwrap();
        let second = me
            .get(&format!("{NOTES}?limit=2&cursor={cursor}"))
            .await
            .json();
        assert_eq!(bodies(&second["items"]), ["n0"]);
        assert_eq!(second["nextCursor"], Value::Null);
        // Someone else's cursor only says where to start in one's own list.
        let theirs = other(&client)
            .get(&format!("{NOTES}?cursor={cursor}"))
            .await;
        assert_eq!(theirs.json(), json!({ "items": [], "nextCursor": null }));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn lesson_notes_are_private() {
    with_service(|client, _| async move {
        let (me, other, id) = (learner(&client), other(&client), Uuid::from_u128(5));
        let mine = me.post(LESSON, with_id("secret", id)).await.json();
        assert_eq!(other.get(LESSON).await.json(), json!([]));
        assert_eq!(other.get(NOTES).await.json()["items"], json!([]));

        let missing = json!({ "detail": format!("note {id} not found") });
        let edited = other.patch(&path_of(&mine), json!({ "body": "x" })).await;
        assert_eq!(
            (edited.status, edited.json()),
            (StatusCode::NOT_FOUND, missing.clone())
        );
        let deleted = other.delete(&path_of(&mine)).await;
        assert_eq!(
            (deleted.status, deleted.json()),
            (StatusCode::NOT_FOUND, missing)
        );
        let taken = other.post(LESSON, with_id("overwritten", id)).await;
        assert_eq!(taken.status, StatusCode::CONFLICT);
        let detail = format!("note id {id} is already in use");
        assert_eq!(taken.json(), json!({ "detail": detail }));

        assert_eq!(me.get(LESSON).await.json(), json!([mine]));
        assert_eq!(other.get(LESSON).await.json(), json!([]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn only_people_have_lesson_notes() {
    with_service(|client, _| async move {
        let one = format!("{NOTES}/{}", Uuid::from_u128(5));
        for (caller, status) in [
            (client.clone(), StatusCode::UNAUTHORIZED),
            (client.with_token("service:bot"), StatusCode::FORBIDDEN),
        ] {
            assert_eq!(caller.get(LESSON).await.status, status);
            assert_eq!(caller.post(LESSON, payload("b")).await.status, status);
            assert_eq!(caller.get(NOTES).await.status, status);
            assert_eq!(caller.patch(&one, json!({})).await.status, status);
            assert_eq!(caller.delete(&one).await.status, status);
        }
    })
    .await;
}
