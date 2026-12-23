//! Enrolment, progress, gating, deadlines and certificates of learners.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::time::Duration;

use axum::http::StatusCode;
use chrono::{TimeDelta, Utc};
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(2);
const ENROLL: &str = "/api/v1/learning/paths/p1/enroll";

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{LEARNER}"))
}

/// Path `p1`: module `b1` for beginners, then `i1`.
async fn seed(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO learning_modules (slug, title, category, description, level, duration, icon,
                                       topics, sort_order)
         VALUES ('b1', 'B1', 'c', 'd', 'Beginner', '1h', 'x', '[]', 101),
                ('b2', 'B2', 'c', 'd', 'Beginner', '1h', 'x', '[]', 102),
                ('i1', 'I1', 'c', 'd', 'Intermediate', '1h', 'x', '[]', 103);
         INSERT INTO learning_paths (slug, title, description, module_slugs, estimated_time, icon)
         VALUES ('p1', 'Path One', 'd', '[\"b1\", \"i1\"]', '4w', 'x'),
                ('p2', 'Path Two', 'd', '[\"b1\", \"b2\"]', '4w', 'x');",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn report(learner: &Client, module: &str, percent: i32) -> Value {
    let to = format!("/api/v1/learning/modules/{module}/progress");
    let reply = learner.patch(&to, json!({ "percent": percent })).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn enrolling_is_idempotent() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let first = learner.post(ENROLL, json!({})).await;
        assert_eq!(first.status, StatusCode::CREATED);
        let first = first.json();
        assert_eq!(first["userId"], LEARNER.to_string());
        assert_eq!(
            (&first["status"], &first["dueAt"]),
            (&json!("active"), &Value::Null)
        );
        let second = learner.post(ENROLL, json!({})).await;
        assert_eq!(second.status, StatusCode::CREATED);
        assert_eq!(second.json()["id"], first["id"]);

        let missing = learner.post("/api/v1/learning/paths/ghost/enroll", json!({}));
        let missing = missing.await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        assert_eq!(
            missing.json()["detail"],
            "no learning path with slug='ghost'"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_loser_of_an_enrolment_race_gets_the_winners_enrolment() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let winner = Uuid::from_u128(99);
        let mut transaction = pool.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO enrollments (id, user_id, path_slug, started_at, status)
             VALUES ($1, $2, 'p1', now(), 'active')",
        )
        .bind(winner)
        .bind(LEARNER)
        .execute(&mut *transaction)
        .await
        .unwrap();
        let learner = learner(&client);
        let loser = tokio::spawn(async move { learner.post(ENROLL, json!({})).await });
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(!loser.is_finished(), "waits for the other to settle");
        transaction.commit().await.unwrap();
        let loser = loser.await.unwrap();
        assert_eq!(loser.status, StatusCode::CREATED);
        assert_eq!(loser.json()["id"], winner.to_string());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn gates_follow_levels_then_order() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let gating = "/api/v1/learning/paths/p1/gating";
        let open = json!({
            "moduleSlug": "b1", "level": "Beginner", "position": 0, "unlocked": true,
            "completed": false, "blockedBy": null, "reason": null,
        });
        let locked = json!({
            "moduleSlug": "i1", "level": "Intermediate", "position": 1, "unlocked": false,
            "completed": false, "blockedBy": "b1", "reason": "level",
        });
        assert_eq!(learner.get(gating).await.json(), json!([open, locked]));
        report(&learner, "b1", 100).await;
        assert_eq!(learner.get(gating).await.json()[1]["unlocked"], true);
        report(&learner, "b1", 90).await;
        assert_eq!(learner.get(gating).await.json()[1]["unlocked"], false);

        let ghost = learner.get("/api/v1/learning/paths/ghost/gating").await;
        assert_eq!(ghost.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn reordering_a_path_moves_its_gates() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let gating = "/api/v1/learning/paths/p2/gating";
        let before = learner.get(gating).await.json();
        assert_eq!(before[1]["blockedBy"], "b1");
        assert_eq!(before[1]["reason"], "sequential");
        let reorder = "/api/v1/admin/learning/paths/p2/modules/reorder";
        let order = json!({ "moduleSlugs": ["b2", "b1"] });
        let moved = client.editor().post(reorder, order.clone()).await;
        assert_eq!(moved.status, StatusCode::OK);
        assert_eq!(moved.json()["moduleSlugs"], order["moduleSlugs"]);
        let after = learner.get(gating).await.json();
        assert_eq!(
            (&after[0]["moduleSlug"], &after[0]["unlocked"]),
            (&json!("b2"), &json!(true))
        );
        assert_eq!(after[1]["blockedBy"], "b2");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn eligibility_reports_the_next_module() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let eligibility = "/api/v1/learning/paths/p1/eligibility";
        let mut expected = json!({
            "eligible": true, "alreadyEnrolled": false, "nextModule": "b1", "reason": null,
        });
        assert_eq!(learner.get(eligibility).await.json(), expected);
        learner.post(ENROLL, json!({})).await;
        report(&learner, "b1", 100).await;
        expected["alreadyEnrolled"] = true.into();
        expected["nextModule"] = "i1".into();
        assert_eq!(learner.get(eligibility).await.json(), expected);

        // Modules deleted since leave nothing to learn.
        let modules = "/api/v1/admin/learning/modules";
        for module in ["b1", "i1"] {
            client.editor().delete(&format!("{modules}/{module}")).await;
        }
        let empty = learner.get(eligibility).await.json();
        assert_eq!(empty["eligible"], false);
        assert_eq!(empty["reason"], "path has no resolvable modules");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn deadlines_are_set_by_editors_and_seen_by_the_learner() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        learner.post(ENROLL, json!({})).await;
        let deadlines = "/api/v1/learning/deadlines";
        let none = json!([
            { "pathSlug": "p1", "dueAt": null, "status": "none", "daysRemaining": null }
        ]);
        assert_eq!(learner.get(deadlines).await.json(), none);

        let to = format!("/api/v1/admin/learning/enrollments/{LEARNER}/p1/deadline");
        for (days, status, remaining) in
            [(30, "upcoming", 30), (2, "urgent", 2), (-1, "overdue", -2)]
        {
            let due_at = Utc::now() + TimeDelta::days(days);
            let set = client.editor().patch(&to, json!({ "dueAt": due_at })).await;
            assert_eq!(set.status, StatusCode::OK);
            let listed = learner.get(deadlines).await.json();
            assert_eq!(listed[0]["dueAt"], set.json()["dueAt"]);
            assert_eq!(listed[0]["status"], status);
            assert_eq!(listed[0]["daysRemaining"], remaining);
        }

        // Digits past the microseconds are cut, and no offset means UTC.
        for (sent, stored) in [
            (
                "2030-01-01T00:00:00.123456789Z",
                "2030-01-01T00:00:00.123456Z",
            ),
            ("2030-01-01T02:00:00+02:00", "2030-01-01T00:00:00Z"),
            ("2030-01-01T00:00:00", "2030-01-01T00:00:00Z"),
        ] {
            let set = client.editor().patch(&to, json!({ "dueAt": sent })).await;
            assert_eq!(set.json()["dueAt"], stored);
        }

        // Absent clears it as well as null does.
        for clear in [json!({ "dueAt": null }), json!({})] {
            let due = json!({ "dueAt": "2030-01-01T00:00:00Z" });
            client.editor().patch(&to, due).await;
            let cleared = client.editor().patch(&to, clear).await;
            assert_eq!(cleared.json()["dueAt"], Value::Null);
        }
        assert_eq!(learner.get(deadlines).await.json(), none);
        let refused = learner.patch(&to, json!({})).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn deadlines_need_an_enrolment() {
    with_service(|client, _| async move {
        let to = format!("/api/v1/admin/learning/enrollments/{LEARNER}/ghost/deadline");
        let missing = client.editor().patch(&to, json!({ "dueAt": null })).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        let expected = format!("user {LEARNER} is not enrolled in 'ghost'");
        assert_eq!(missing.json()["detail"], expected);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn learners_must_be_signed_in_people() {
    with_service(|client, _| async move {
        let service = client.with_token("service:bot");
        for (caller, expected) in [
            (&client, StatusCode::UNAUTHORIZED),
            (&service, StatusCode::FORBIDDEN),
        ] {
            let progress = "/api/v1/learning/modules/b1/progress";
            for reply in [
                caller.get("/api/v1/learning/me").await,
                caller.get("/api/v1/learning/deadlines").await,
                caller.get("/api/v1/learning/paths/p1/gating").await,
                caller.get("/api/v1/learning/paths/p1/eligibility").await,
                caller.post(ENROLL, json!({})).await,
                caller.patch(progress, json!({ "percent": 1 })).await,
            ] {
                assert_eq!(reply.status, expected);
            }
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_state_bundles_enrolments_progress_and_certificates() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let first = report(&learner, "b1", 30).await;
        let second = report(&learner, "b1", 100).await;
        assert_eq!(second["startedAt"], first["startedAt"]);
        assert_eq!(first["completedAt"], Value::Null);
        assert_ne!(second["completedAt"], Value::Null);
        report(&learner, "i1", 100).await;
        report(&learner, "unknown", 5).await;
        let issue = format!("/api/v1/admin/learning/paths/p1/certificate/issue/{LEARNER}");
        client.editor().post(&issue, json!({})).await;

        let state = learner.get("/api/v1/learning/me").await.json();
        assert_eq!(state["enrollments"], json!([]));
        assert_eq!(state["progress"].as_array().unwrap().len(), 3);
        assert_eq!(state["certificates"], json!([]), "only of enrolled paths");

        learner.post(ENROLL, json!({})).await;
        let state = learner.get("/api/v1/learning/me").await.json();
        assert_eq!(state["enrollments"][0]["pathSlug"], "p1");
        assert_eq!(state["certificates"][0]["pathSlug"], "p1");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_bundle_is_completed_through_its_published_courses() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let (editor, learner) = (client.editor(), learner(&client));
        let course = json!({ "title": "C1", "description": "d", "level": "Beginner" });
        editor.post("/api/v1/admin/courses", course).await;
        let lesson = json!({ "title": "L", "lessonType": "text", "textBody": "t" });
        let lesson = editor
            .post("/api/v1/admin/courses/c1/lessons", lesson)
            .await;
        assert!(lesson.status.is_success(), "{}", lesson.json());
        editor
            .post("/api/v1/admin/courses/c1/publish", json!({}))
            .await;
        let bundle = json!({ "courseSlugs": ["c1"] });
        editor
            .patch("/api/v1/admin/learning/modules/b1", bundle)
            .await;

        let gating = "/api/v1/learning/paths/p1/gating";
        report(&learner, "b1", 100).await;
        let gates = learner.get(gating).await.json();
        assert_eq!(
            gates[0]["completed"], false,
            "what is reported does not count"
        );

        let lesson: Uuid = sqlx::query_scalar("SELECT id FROM lessons WHERE title = 'L'")
            .fetch_one(&pool)
            .await
            .unwrap();
        let to = format!("/api/v1/courses/c1/lessons/{lesson}/progress");
        let studied = learner.put(&to, json!({ "percent": 100 })).await;
        assert_eq!(studied.status, StatusCode::OK);
        let gates = learner.get(gating).await.json();
        assert_eq!(gates[0]["completed"], true);
        assert_eq!(gates[1]["unlocked"], true);
        let state = learner.get("/api/v1/learning/me").await.json();
        assert_eq!(state["progress"][0]["percent"], 100);

        // A withdrawn course cannot be completed, so its module closes again.
        editor
            .post("/api/v1/admin/courses/c1/unpublish", json!({}))
            .await;
        let gates = learner.get(gating).await.json();
        assert_eq!(gates[0]["completed"], false);
        assert_eq!(gates[1]["unlocked"], false);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn certificates_are_issued_verified_and_printed() {
    with_service(|client, pool| async move {
        seed(&pool).await;
        let learner = learner(&client);
        let issue = format!("/api/v1/admin/learning/paths/p1/certificate/issue/{LEARNER}");
        report(&learner, "b1", 100).await;
        let early = client.editor().post(&issue, json!({})).await;
        assert_eq!(early.status, StatusCode::CONFLICT);
        let expected = format!("user {LEARNER} hasn't completed every module in path p1");
        assert_eq!(early.json()["detail"], expected);
        let refused = learner.post(&issue, json!({})).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);

        report(&learner, "i1", 100).await;
        let issued = client.editor().post(&issue, json!({})).await;
        assert_eq!(issued.status, StatusCode::CREATED);
        let issued = issued.json();
        let of = |id: &Value, what: &str| {
            let id = id.as_str().unwrap();
            format!("/api/v1/learning/certificates/{id}/{what}")
        };
        // Anyone may verify and download, knowing the id.
        let verified = client.get(&of(&issued["id"], "verify")).await.json();
        assert_eq!(verified, json!({ "valid": true, "certificate": issued }));
        let pdf = client.get(&of(&issued["id"], "pdf")).await;
        assert_eq!(pdf.status, StatusCode::OK);
        assert_eq!(pdf.headers["content-type"], "application/pdf");
        let disposition = pdf.headers["content-disposition"].to_str().unwrap();
        assert!(disposition.starts_with("attachment;"));
        assert!(pdf.bytes.starts_with(b"%PDF"));

        // Issuing again renews the stored certificate, which keeps its id.
        let renewed = client.editor().post(&issue, json!({})).await.json();
        let verified = client.get(&of(&issued["id"], "verify")).await.json();
        assert_eq!(verified["valid"], true);
        assert_eq!(verified["certificate"]["issuedAt"], renewed["issuedAt"]);

        sqlx::query("UPDATE certificates SET signed_payload = 'forged'")
            .execute(&pool)
            .await
            .unwrap();
        let forged = client.get(&of(&issued["id"], "verify")).await.json();
        assert_eq!(forged["valid"], false);
        assert_eq!(
            forged["certificate"]["id"], issued["id"],
            "the claims still show"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn unknown_certificates_are_invalid_and_cannot_be_downloaded() {
    with_service(|client, _| async move {
        let certificate = format!("/api/v1/learning/certificates/{}", Uuid::from_u128(5));
        let verified = client.get(&format!("{certificate}/verify")).await;
        assert_eq!(verified.status, StatusCode::OK);
        assert_eq!(
            verified.json(),
            json!({ "valid": false, "certificate": null })
        );
        let pdf = client.get(&format!("{certificate}/pdf")).await;
        assert_eq!(pdf.status, StatusCode::NOT_FOUND);
        assert_eq!(pdf.json()["detail"], "certificate not found");
    })
    .await;
}
