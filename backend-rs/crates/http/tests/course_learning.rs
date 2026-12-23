//! Learners' progress through courses, and the certificates it earns.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;

use axum::http::StatusCode;
use cyberdyne_adapters::certificates::Ed25519Signer;
use cyberdyne_testkit::{Client, with_service, with_state};
use serde_json::{Value, json};
use uuid::Uuid;

const COURSE: &str = "/api/v1/courses/cert-course";

fn learner(client: &Client) -> Client {
    client.with_token(format!("pro:{}", Uuid::from_u128(4)))
}

/// Publishes a course and returns the ids of its lessons.
async fn publish_course(client: &Client, lessons: usize) -> Vec<String> {
    let (editor, admin) = (client.editor(), "/api/v1/admin/courses");
    let course = json!({ "title": "Cert Course", "description": "d", "level": "Beginner" });
    editor.post(admin, course).await;
    let mut ids = Vec::new();
    for n in 0..lessons {
        let lesson = json!({
            "title": format!("Lesson {n}"), "lessonType": "text", "textBody": "b", "sortOrder": n,
        });
        let created = editor
            .post(&format!("{admin}/cert-course/lessons"), lesson)
            .await;
        ids.push(created.json()["id"].as_str().unwrap().to_owned());
    }
    editor
        .post(&format!("{admin}/cert-course/publish"), json!({}))
        .await;
    ids
}

async fn report(client: &Client, lesson: &str, percent: i32) -> Value {
    let path = format!("{COURSE}/lessons/{lesson}/progress");
    let reply = client.put(&path, json!({ "percent": percent })).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn progress_adds_up_to_a_completed_course() {
    with_service(|client, _| async move {
        let lessons = publish_course(&client, 2).await;
        let learner = learner(&client);
        let path = format!("{COURSE}/progress");
        let start = learner.get(&path).await.json();
        assert_eq!(
            (&start["percent"], &start["totalLessons"]),
            (&json!(0), &json!(2))
        );

        for percent in [40, 100, 100] {
            report(&learner, &lessons[0], percent).await;
        }
        let half = learner.get(&path).await.json();
        assert_eq!(
            (&half["percent"], &half["completedLessons"]),
            (&json!(50), &json!(1))
        );
        assert_eq!(half["completed"], false);
        let overview = learner.get("/api/v1/courses/me/progress").await.json();
        assert_eq!(overview[0]["slug"], "cert-course");
        assert_eq!(overview[0]["percent"], 50);

        let done = report(&learner, &lessons[1], 100).await;
        assert_eq!(
            (&done["percent"], &done["completed"]),
            (&json!(100), &json!(true))
        );
        let someone = client.with_token(format!("pro:{}", Uuid::from_u128(5)));
        assert_eq!(someone.get(&path).await.json()["percent"], 0);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn refused_progress() {
    with_service(|client, _| async move {
        let lessons = publish_course(&client, 1).await;
        let learner = learner(&client);
        let other = Uuid::new_v4().to_string();
        for (slug, lesson, percent, status) in [
            (
                "cert-course",
                &lessons[0],
                101,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            ("cert-course", &other, 100, StatusCode::NOT_FOUND),
            ("ghost", &lessons[0], 100, StatusCode::NOT_FOUND),
        ] {
            let path = format!("/api/v1/courses/{slug}/lessons/{lesson}/progress");
            let body = json!({ "percent": percent });
            assert_eq!(learner.put(&path, body).await.status, status);
        }
        let unknown = learner.get("/api/v1/courses/ghost/progress").await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        let anonymous = client.get(&format!("{COURSE}/progress")).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn completing_a_course_earns_a_certificate_anyone_can_verify() {
    with_service(|client, _| async move {
        let lessons = publish_course(&client, 2).await;
        let (learner, path) = (learner(&client), format!("{COURSE}/certificate"));
        assert_eq!(learner.get(&path).await.status, StatusCode::NOT_FOUND);
        assert_eq!(
            learner.post(&path, json!({})).await.status,
            StatusCode::CONFLICT
        );

        for lesson in &lessons {
            report(&learner, lesson, 100).await;
        }
        let earned = learner.get(&path).await;
        assert_eq!(earned.status, StatusCode::OK, "issued without asking");
        let earned = earned.json();
        assert_eq!(earned["courseSlug"], "cert-course");
        let claimed = learner.post(&path, json!({})).await;
        assert_eq!(claimed.status, StatusCode::CREATED);
        assert_eq!(claimed.json(), earned);

        let certificate = format!(
            "/api/v1/courses/certificates/{}",
            earned["id"].as_str().unwrap()
        );
        let verified = client.get(&format!("{certificate}/verify")).await.json();
        assert_eq!(verified["valid"], true);
        assert_eq!(verified["certificate"]["id"], earned["id"]);
        let pdf = client.get(&format!("{certificate}/pdf")).await;
        assert_eq!(pdf.headers["content-type"], "application/pdf");
        assert!(pdf.bytes.starts_with(b"%PDF"));

        client
            .editor()
            .delete("/api/v1/admin/courses/cert-course")
            .await;
        let pdf = client.get(&format!("{certificate}/pdf")).await;
        assert_eq!(
            pdf.status,
            StatusCode::OK,
            "the slug names a deleted course"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn refused_certificates() {
    with_service(|client, _| async move {
        let path = "/api/v1/courses/ghost/certificate";
        let unknown = learner(&client).post(path, json!({})).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        let anonymous = client.post(path, json!({})).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        let free = client.with_token(format!("user:{}", Uuid::from_u128(4)));
        let free = free.post(path, json!({})).await;
        assert_eq!(free.status, StatusCode::PAYMENT_REQUIRED);

        let certificate = format!("/api/v1/courses/certificates/{}", Uuid::new_v4());
        let verified = client.get(&format!("{certificate}/verify")).await;
        assert_eq!(verified.status, StatusCode::OK);
        assert_eq!(
            verified.json(),
            json!({ "valid": false, "certificate": null })
        );
        let pdf = client.get(&format!("{certificate}/pdf")).await;
        assert_eq!(pdf.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_shared_secret_publishes_no_key() {
    with_service(|client, _| async move {
        let key = client
            .get("/api/v1/learning/certificates/signing-key")
            .await
            .json();
        assert_eq!(key["publicKey"], Value::Null);
    })
    .await;
}

/// The published key alone must verify what the service signs.
#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_ed25519_signer_publishes_its_key() {
    let signer = Ed25519Signer::new("AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=").unwrap();
    with_state(
        |state| state.certificate_signer = Arc::new(signer),
        |client, pool| async move {
            let key = client
                .get("/api/v1/learning/certificates/signing-key")
                .await
                .json();
            let public_key = key["publicKey"].as_str().unwrap();
            let lessons = publish_course(&client, 1).await;
            let learner = learner(&client);
            report(&learner, &lessons[0], 100).await;
            let certificate = learner.get(&format!("{COURSE}/certificate")).await.json();
            let hash = certificate["verificationHash"].as_str().unwrap();
            let query = "SELECT signed_payload FROM course_certificates";
            let signature: String = sqlx::query_scalar(query).fetch_one(&pool).await.unwrap();
            assert!(Ed25519Signer::verify_with(public_key, hash, &signature));
            assert!(!Ed25519Signer::verify_with(public_key, "other", &signature));
        },
    )
    .await;
}
