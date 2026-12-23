#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::StatusCode;
use cyberdyne_testkit::{Client, Reply, with_service};
use serde_json::{Value, json};
use uuid::Uuid;

const NOTES: &str = "/api/v1/notebook/notes";

fn learner(client: &Client) -> Client {
    client.with_token("user:a1a1a1a1-a1a1-a1a1-a1a1-a1a1a1a1a1a1")
}

fn other(client: &Client) -> Client {
    client.with_token("user:b2b2b2b2-b2b2-b2b2-b2b2-b2b2b2b2b2b2")
}

fn note(title: &str, kind: &str) -> Value {
    json!({
        "title": title, "type": kind, "body": "V = I·R", "code": "print(2+2)",
        "language": "python", "runResult": { "stdout": "4\u{0}", "ok": true },
        "plotRefs": ["fig1.png"], "tags": ["electronics"],
    })
}

/// Creates a note and returns its path.
async fn create(client: &Client, title: &str, kind: &str) -> String {
    let created = client.post(NOTES, note(title, kind)).await;
    assert_eq!(created.status, StatusCode::CREATED);
    format!("{NOTES}/{}", created.json()["id"].as_str().unwrap())
}

fn missing_path() -> String {
    format!("{NOTES}/{}", Uuid::from_u128(9))
}

async fn titles(client: &Client, query: &str) -> Vec<Value> {
    let page = client.get(&format!("{NOTES}{query}")).await.json();
    let title = |note: &Value| note["title"].clone();
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(title)
        .collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn notes_are_created_read_rewritten_and_deleted() {
    with_service(|client, pool| async move {
        let me = learner(&client);
        let created = me.post(NOTES, note(" Ohm's Law ", "code")).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let body = created.json();
        assert_eq!(body["title"], "Ohm's Law");
        assert_eq!(body["plotRefs"], json!(["fig1.png"]));
        assert_eq!(
            (&body["reviewedAt"], &body["reviewIntervalDays"]),
            (&Value::Null, &json!(0))
        );

        let path = format!("{NOTES}/{}", body["id"].as_str().unwrap());
        let read = me.get(&path).await.json();
        assert_eq!(read, body);
        // Keys keep their order, and escaped characters survive.
        let result = r#"{"stdout":"4\u0000","ok":true}"#;
        assert_eq!(read["runResult"].to_string(), result);

        let short = json!({ "title": "Updated", "type": "theory" });
        let rewritten = me.patch(&path, short).await;
        assert_eq!(rewritten.status, StatusCode::OK);
        let rewritten = rewritten.json();
        assert_eq!(
            (&rewritten["title"], &rewritten["type"]),
            (&json!("Updated"), &json!("theory"))
        );
        assert_eq!(
            (&rewritten["body"], &rewritten["code"]),
            (&json!(""), &Value::Null)
        );
        assert_eq!(
            (&rewritten["id"], &rewritten["createdAt"]),
            (&body["id"], &body["createdAt"])
        );

        // How the Python service stored an absent result.
        let sql = "UPDATE notebook_notes SET run_result = 'null'";
        sqlx::query(sql).execute(&pool).await.unwrap();
        assert_eq!(me.get(&path).await.json(), rewritten);

        assert_eq!(me.delete(&path).await.status, StatusCode::NO_CONTENT);
        assert_eq!(me.get(&path).await.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn missing_notes_and_bad_input_are_refused() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let path = create(&me, "n", "lab").await;
        let missing = missing_path();
        let detail = json!({ "detail": format!("note {} not found", Uuid::from_u128(9)) });
        let good = json!({ "rating": "good" });
        // The note is looked up before the text is checked.
        let blank = json!({ "question": "  ", "answer": "a" });
        for reply in [
            me.get(&missing).await,
            me.patch(&missing, note(" ", "lab")).await,
            me.delete(&missing).await,
            me.post(&format!("{missing}/review"), good).await,
            me.post(&format!("{missing}/flashcards"), blank.clone())
                .await,
            me.get(&format!("{missing}/flashcards")).await,
            me.delete(&format!("{missing}/flashcards/{}", Uuid::nil()))
                .await,
        ] {
            assert_eq!(
                (reply.status, reply.json()),
                (StatusCode::NOT_FOUND, detail.clone())
            );
        }
        let refused = |reply: Reply| {
            assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
            reply.json()["detail"].clone()
        };
        refused(me.post(NOTES, note("n", "bogus")).await);
        let title = "title must be 1..200 chars";
        assert_eq!(refused(me.post(NOTES, note(" ", "lab")).await), title);
        assert_eq!(refused(me.patch(&path, note(" ", "lab")).await), title);
        refused(
            me.post(&format!("{path}/review"), json!({ "rating": "bogus" }))
                .await,
        );
        let cards = format!("{path}/flashcards");
        refused(
            me.post(&cards, json!({ "question": "", "answer": "a" }))
                .await,
        );
        let question = "question must be 1..2000 chars";
        assert_eq!(refused(me.post(&cards, blank).await), question);
        let unknown = me.delete(&format!("{cards}/{}", Uuid::nil())).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        let detail = format!("flashcard {} not found", Uuid::nil());
        assert_eq!(unknown.json(), json!({ "detail": detail }));
        let unknown = me.get(&format!("{NOTES}?type=bogus")).await;
        let detail = "unknown note type 'bogus'; expected one of: lesson, lab, code, simulation, theory, problem";
        assert_eq!(refused(unknown), detail);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn notes_are_found_by_type_and_text() {
    with_service(|client, _| async move {
        let me = learner(&client);
        create(&me, "Fourier", "theory").await;
        create(&me, "Loop demo", "code").await;
        assert_eq!(titles(&me, "?type=theory").await, ["Fourier"]);
        assert_eq!(titles(&me, "?q=LOOP").await, ["Loop demo"]);
        assert_eq!(
            titles(&me, "?q=i%C2%B7r&type=code").await,
            ["Loop demo"],
            "in the body"
        );
        assert_eq!(
            titles(&me, "?q=").await,
            ["Loop demo", "Fourier"],
            "newest first"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pages_follow_the_cursor() {
    with_service(|client, pool| async move {
        let me = learner(&client);
        for title in ["n0", "n1", "n2"] {
            create(&me, title, "lab").await;
        }
        // Equal times: the id decides, and no note is lost or repeated between pages.
        let sql = "UPDATE notebook_notes SET created_at = '2026-01-02T03:04:05Z'";
        sqlx::query(sql).execute(&pool).await.unwrap();
        let first = me.get(&format!("{NOTES}?limit=2")).await.json();
        assert_eq!(first["items"].as_array().unwrap().len(), 2);
        let next = format!("?limit=2&cursor={}", first["nextCursor"].as_str().unwrap());
        let second = me.get(&format!("{NOTES}{next}")).await.json();
        assert_eq!(second["nextCursor"], Value::Null);
        let mut seen = titles(&me, "?limit=2").await;
        seen.extend(titles(&me, &next).await);
        seen.sort_by_key(|title| title.to_string());
        assert_eq!(seen, ["n0", "n1", "n2"]);
        assert_eq!(titles(&me, "?cursor=@@@").await.len(), 3);
        for limit in [0, 101] {
            let refused = me.get(&format!("{NOTES}?limit={limit}")).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn flashcards_are_added_listed_and_deleted() {
    with_service(|client, _| async move {
        let me = learner(&client);
        let path = create(&me, "n", "theory").await;
        let cards = format!("{path}/flashcards");
        let created = me
            .post(
                &cards,
                json!({ "question": " What is V=IR? ", "answer": "Ohm's Law" }),
            )
            .await;
        assert_eq!(created.status, StatusCode::CREATED);
        let card = created.json();
        assert_eq!(card["question"], "What is V=IR?");
        assert!(path.ends_with(card["noteId"].as_str().unwrap()));
        let second = json!({ "question": "Q2", "answer": "A2" });
        let second = me.post(&cards, second).await.json();
        assert_eq!(
            me.get(&cards).await.json(),
            json!([card, second]),
            "oldest first"
        );

        let one = format!("{cards}/{}", card["id"].as_str().unwrap());
        // A card is only reached through its own note.
        let elsewhere = create(&me, "elsewhere", "theory").await;
        let wrong = format!("{elsewhere}/flashcards/{}", card["id"].as_str().unwrap());
        assert_eq!(me.delete(&wrong).await.status, StatusCode::NOT_FOUND);
        assert_eq!(me.delete(&one).await.status, StatusCode::NO_CONTENT);
        assert_eq!(me.get(&cards).await.json(), json!([second]));
        assert_eq!(me.delete(&path).await.status, StatusCode::NO_CONTENT);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn reviews_advance_the_schedule() {
    with_service(|client, pool| async move {
        let me = learner(&client);
        let path = create(&me, "n", "theory").await;
        create(&me, "never reviewed", "theory").await;
        let review = format!("{path}/review");
        let reviewed = me.post(&review, json!({ "rating": "good" })).await;
        assert_eq!(reviewed.status, StatusCode::OK);
        let reviewed = reviewed.json();
        assert_eq!(reviewed["reviewIntervalDays"], 2);
        assert!(reviewed["nextReviewAt"].as_str() > reviewed["reviewedAt"].as_str());
        assert_eq!(me.get(&path).await.json(), reviewed);
        let again = me.post(&review, json!({ "rating": "easy" })).await.json();
        assert_eq!(again["reviewIntervalDays"], 5);

        assert!(
            titles(&me, "?due=true").await.is_empty(),
            "due in the future"
        );
        assert_eq!(titles(&me, "?due=false").await.len(), 2);
        let sql = "UPDATE notebook_notes SET next_review_at = now() WHERE next_review_at > now()";
        sqlx::query(sql).execute(&pool).await.unwrap();
        assert_eq!(titles(&me, "?due=true").await, ["n"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_notebook_is_private() {
    with_service(|client, _| async move {
        let (me, other) = (learner(&client), other(&client));
        let path = create(&me, "secret", "theory").await;
        let cards = format!("{path}/flashcards");
        let card = json!({ "question": "q", "answer": "a" });
        let mine = me.post(&cards, card.clone()).await.json();
        let one = format!("{cards}/{}", mine["id"].as_str().unwrap());
        let before = me.get(&path).await.json();

        assert!(titles(&other, "").await.is_empty());
        assert!(titles(&other, "?q=secret&type=theory").await.is_empty());
        let detail = format!("note {} not found", before["id"].as_str().unwrap());
        let detail = json!({ "detail": detail });
        for reply in [
            other.get(&path).await,
            other.patch(&path, note("stolen", "code")).await,
            other.delete(&path).await,
            other
                .post(&format!("{path}/review"), json!({ "rating": "good" }))
                .await,
            other.post(&cards, card).await,
            other.get(&cards).await,
            other.delete(&one).await,
        ] {
            assert_eq!(
                (reply.status, reply.json()),
                (StatusCode::NOT_FOUND, detail.clone())
            );
        }
        // Nor through a note of one's own.
        let theirs = create(&other, "theirs", "theory").await;
        let through = format!("{theirs}/flashcards/{}", mine["id"].as_str().unwrap());
        assert_eq!(other.delete(&through).await.status, StatusCode::NOT_FOUND);

        assert_eq!(me.get(&path).await.json(), before);
        assert_eq!(me.get(&cards).await.json(), json!([mine]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn only_people_have_a_notebook() {
    with_service(|client, _| async move {
        let path = missing_path();
        let card = json!({ "question": "q", "answer": "a" });
        for (caller, status) in [
            (client.clone(), StatusCode::UNAUTHORIZED),
            (client.with_token("service:bot"), StatusCode::FORBIDDEN),
        ] {
            for reply in [
                caller.get(NOTES).await,
                caller.post(NOTES, note("n", "lab")).await,
                caller.get(&path).await,
                caller.patch(&path, note("n", "lab")).await,
                caller.delete(&path).await,
                caller
                    .post(&format!("{path}/review"), json!({ "rating": "good" }))
                    .await,
                caller.get(&format!("{path}/flashcards")).await,
                caller
                    .post(&format!("{path}/flashcards"), card.clone())
                    .await,
                caller
                    .delete(&format!("{path}/flashcards/{}", Uuid::nil()))
                    .await,
            ] {
                assert_eq!(reply.status, status);
            }
        }
    })
    .await;
}
