#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};

const PUBLIC: &str = "/api/v1/feedback";
const ADMIN: &str = "/api/v1/admin/feedback";

fn learner(client: &Client) -> Client {
    client.with_token("user:22222222-2222-2222-2222-222222222222")
}

async fn queue(client: &Client, query: &str) -> Vec<Value> {
    let reply = client.editor().get(&format!("{ADMIN}{query}")).await;
    let items = reply.json();
    let kind = |item: &Value| item["kind"].clone();
    items.as_array().unwrap().iter().map(kind).collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn learners_submit_and_editors_triage() {
    with_service(|client, _| async move {
        let problem = json!({
            "kind": "problem", "message": "Quiz 4 has no correct answer.",
            "courseId": "cheminformatics-basics", "platform": "ios", "appVersion": "1.4.2",
        });
        let created = learner(&client).post(PUBLIC, problem).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let body = created.json();
        assert_eq!(
            (&body["kind"], &body["status"]),
            (&json!("problem"), &json!("new"))
        );
        assert_eq!(body["courseId"], "cheminformatics-basics");
        assert_eq!(
            (&body["platform"], &body["lessonId"]),
            (&json!("ios"), &Value::Null)
        );
        let feature = json!({ "kind": "feature", "message": "Add a dark mode." });
        learner(&client).post(PUBLIC, feature).await;

        assert_eq!(
            queue(&client, "").await,
            ["feature", "problem"],
            "newest first"
        );
        assert_eq!(queue(&client, "?kind=problem").await, ["problem"]);
        assert_eq!(queue(&client, "?status=new").await.len(), 2);
        assert_eq!(
            queue(&client, "?kind=feature&status=new").await,
            ["feature"]
        );
        assert!(queue(&client, "?status=closed").await.is_empty());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn bad_input_and_callers_are_refused() {
    with_service(|client, _| async move {
        for body in [
            json!({ "kind": "complaint", "message": "x" }),
            json!({ "kind": "problem", "message": "" }),
        ] {
            let reply = learner(&client).post(PUBLIC, body).await;
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
        let valid = json!({ "kind": "problem", "message": "x" });
        let anonymous = client.post(PUBLIC, valid.clone()).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        let service = client.with_token("service:bot").post(PUBLIC, valid).await;
        assert_eq!(service.status, StatusCode::FORBIDDEN);
        assert_eq!(service.json(), json!({ "detail": "user token required" }));
        assert_eq!(client.get(ADMIN).await.status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            learner(&client).get(ADMIN).await.status,
            StatusCode::FORBIDDEN
        );
    })
    .await;
}
