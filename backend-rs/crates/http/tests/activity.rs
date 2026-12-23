#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const ACTIVITY: &str = "/api/v1/me/activity";

fn user(client: &Client, id: u128) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(id)))
}

async fn stats(client: &Client) -> Value {
    client.get("/api/v1/me/stats").await.json()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn activity_adds_up_for_its_learner_only() {
    with_service(|client, _| async move {
        let learner = user(&client, 1);
        let nothing = json!({
            "currentStreakDays": 0, "longestStreakDays": 0, "lastActiveOn": null,
            "codeRunsCount": 0, "simulationsRun": 0, "conceptsMastered": 0,
        });
        assert_eq!(stats(&learner).await, nothing);
        for body in [
            json!({ "kind": "code_run" }),
            json!({ "kind": "code_run" }),
            json!({ "kind": "simulation_run" }),
            json!({ "kind": "concept_mastered", "ref": "ohms-law" }),
            json!({ "kind": "concept_mastered", "ref": "ohms-law" }),
        ] {
            let reply = learner.post(ACTIVITY, body.clone()).await;
            assert_eq!(reply.status, StatusCode::CREATED);
            assert_eq!(
                (&reply.json()["kind"], &reply.json()["ref"]),
                (&body["kind"], &body["ref"])
            );
        }
        let stats_now = stats(&learner).await;
        assert_eq!(stats_now["codeRunsCount"], 2);
        assert_eq!(stats_now["simulationsRun"], 1);
        assert_eq!(stats_now["conceptsMastered"], 1);
        assert_eq!(stats_now["currentStreakDays"], 1);
        assert!(stats_now["lastActiveOn"].is_string());
        assert_eq!(stats(&user(&client, 2)).await, nothing);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn unknown_activity_and_offsets_are_refused() {
    with_service(|client, _| async move {
        let learner = user(&client, 1);
        let refused = learner.post(ACTIVITY, json!({ "kind": "bogus" })).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        let refused = learner.get("/api/v1/me/stats?tzOffsetMinutes=99999").await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            client.get("/api/v1/me/stats").await.status,
            StatusCode::UNAUTHORIZED
        );
        let service = client.with_token("service:bot");
        let refused = service.post(ACTIVITY, json!({ "kind": "code_run" })).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    })
    .await;
}
