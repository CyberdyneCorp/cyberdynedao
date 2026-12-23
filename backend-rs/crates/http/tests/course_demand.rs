#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, Reply, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const PUBLIC: &str = "/api/v1/learning/course-requests";
const ADMIN: &str = "/api/v1/admin/learning/course-requests";

async fn request(client: &Client, learner: u128, body: Value) -> Reply {
    let learner = client.with_token(format!("user:{}", Uuid::from_u128(learner)));
    learner.post(PUBLIC, body).await
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn requests_cluster_by_topic_and_rank_by_demand() {
    with_service(|client, _| async move {
        let typed = json!({ "topic": "Eigenvalues", "source": "typed", "subject": "Algebra" });
        let typed = request(&client, 1, typed).await;
        assert_eq!(typed.status, StatusCode::CREATED);
        let created = typed.json();
        assert_eq!(created["topicKey"], "eigenvalues");
        assert_eq!(created["source"], "typed");
        let scan = json!({
            "topic": "eigenvalues?", "source": "scan", "sourceQuestionText": "Find them",
        });
        let latest = request(&client, 2, scan).await.json();
        for topic in ["Topology", "Calculus"] {
            request(&client, 3, json!({ "topic": topic, "source": "typed" })).await;
        }

        let clusters = client.editor().get(ADMIN).await.json();
        assert_eq!(
            clusters[0],
            json!({
                "topicKey": "eigenvalues", "topic": "eigenvalues?", "subject": null, "count": 2,
                "lastRequestedAt": latest["createdAt"],
            }),
            "labelled by the latest request"
        );
        let rest = [&clusters[1]["topicKey"], &clusters[2]["topicKey"]];
        assert_eq!(rest, ["calculus", "topology"], "ties go to the latest");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn bad_input_and_callers_are_refused() {
    with_service(|client, _| async move {
        // "agent" is reserved for the chat agent.
        for source in ["voice", "agent"] {
            let reply = request(&client, 1, json!({ "topic": "x", "source": source })).await;
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
        let valid = json!({ "topic": "x", "source": "typed" });
        let service = client.with_token("service:bot").post(PUBLIC, valid).await;
        assert_eq!(service.status, StatusCode::FORBIDDEN);
        assert_eq!(client.get(ADMIN).await.status, StatusCode::UNAUTHORIZED);
        let learner = client.with_token(format!("user:{}", Uuid::nil()));
        assert_eq!(learner.get(ADMIN).await.status, StatusCode::FORBIDDEN);
    })
    .await;
}
