#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use cyberdyne_domain::leads::{Ask, Captcha, CaptchaError};
use cyberdyne_domain::notifications::AskNotifier;
use cyberdyne_testkit::{Client, Reply, with_service, with_state};
use serde_json::{Value, json};

const PUBLIC: &str = "/api/v1/asks";
const ADMIN: &str = "/api/v1/admin/asks";

/// Refuses the token "bad", and counts notifications.
#[derive(Default)]
struct Outside {
    remote_ips: Mutex<Vec<Option<String>>>,
    notified: Mutex<Vec<Ask>>,
}

#[async_trait]
impl Captcha for Outside {
    async fn verify(&self, token: &str, remote_ip: Option<&str>) -> Result<(), CaptchaError> {
        self.remote_ips
            .lock()
            .unwrap()
            .push(remote_ip.map(str::to_owned));
        match token {
            "bad" => Err(CaptchaError("no".to_owned())),
            _ => Ok(()),
        }
    }
}

#[async_trait]
impl AskNotifier for Outside {
    async fn ask_received(&self, ask: &Ask) {
        self.notified.lock().unwrap().push(ask.clone());
        assert_ne!(ask.name, "crash");
    }
}

fn payload(name: &str, token: &str) -> Value {
    json!({ "name": name, "email": format!("{name}@example.com"), "body": "Hi", "captchaToken": token })
}

async fn submit(client: &Client, name: &str) -> String {
    let reply = client.post(PUBLIC, payload(name, "ok")).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    reply.json()["id"].as_str().unwrap().to_owned()
}

async fn submit_from(client: &Client, address: &str, body: Value) -> Reply {
    submit_through(client, address, "", body).await
}

/// `forwarded` is what a proxy at `address` says about its clients.
async fn submit_through(client: &Client, address: &str, forwarded: &str, body: Value) -> Reply {
    let mut request = Request::post(PUBLIC)
        .header("content-type", "application/json")
        .header("x-forwarded-for", forwarded)
        .body(Body::from(body.to_string()))
        .unwrap();
    let address: SocketAddr = address.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(address));
    client.send(request).await
}

async fn total(client: &Client, query: &str) -> Value {
    client.editor().get(&format!("{ADMIN}{query}")).await.json()["total"].clone()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_ask_is_stored_and_the_team_notified() {
    let outside = Arc::new(Outside::default());
    let (captcha, notifier) = (outside.clone(), outside.clone());
    with_state(
        |state| (state.captcha, state.ask_notifier) = (captcha, notifier),
        |client, _| async move {
            let refused = submit_from(&client, "9.9.9.9:1", payload("eve", "bad")).await;
            assert_eq!(refused.status, StatusCode::BAD_REQUEST);
            assert_eq!(refused.json(), json!({ "detail": "captcha rejected: no" }));
            assert_eq!(total(&client, "").await, 0);
            assert!(outside.notified.lock().unwrap().is_empty());

            let id = submit(&client, "alice").await;
            assert_eq!(total(&client, "").await, 1);
            let notified = std::mem::take(&mut *outside.notified.lock().unwrap());
            assert_eq!(notified.len(), 1);
            assert_eq!(notified[0].id.to_string(), id);
            let ips = outside.remote_ips.lock().unwrap().clone();
            assert_eq!(ips, [Some("9.9.9.9".to_owned()), None]);
            submit(&client, "crash").await;
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn each_address_may_ask_five_times_a_minute() {
    with_service(|client, _| async move {
        for port in 1..=5 {
            // Rejected input does not count.
            let invalid = submit_from(&client, &format!("1.2.3.4:{port}"), json!({})).await;
            assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
            let address = format!("1.2.3.4:{port}");
            let accepted = submit_from(&client, &address, payload("a", "ok")).await;
            assert_eq!(accepted.status, StatusCode::CREATED);
        }
        let limited = submit_from(&client, "1.2.3.4:6", payload("a", "ok")).await;
        assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            limited.json(),
            json!({ "detail": "too many ask submissions; slow down" })
        );
        let other = submit_from(&client, "1.2.3.5:1", payload("a", "ok")).await;
        assert_eq!(other.status, StatusCode::CREATED);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn clients_of_a_local_proxy_are_told_apart() {
    with_service(|client, _| async move {
        for host in 1..=6 {
            let forwarded = format!("1.2.3.{host}");
            let body = payload("a", "ok");
            let accepted = submit_through(&client, "127.0.0.1:1", &forwarded, body).await;
            assert_eq!(accepted.status, StatusCode::CREATED);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn editors_search_the_queue() {
    with_service(|client, _| async move {
        let alice = submit(&client, "alice").await;
        submit(&client, "bob").await;
        let close = json!({ "newStatus": "closed" });
        client
            .editor()
            .patch(&format!("{ADMIN}/{alice}"), close)
            .await;
        for (query, expected) in [
            ("", 2),
            ("?status=closed", 1),
            ("?status=triaged", 0),
            ("?channel=contact_form", 2),
            ("?channel=chat_agent_handoff", 0),
            ("?q=BOB@", 1),
            ("?q=hi", 2),
        ] {
            assert_eq!(total(&client, query).await, expected, "{query}");
        }
        let page = client
            .editor()
            .get(&format!("{ADMIN}?page=2&page_size=1"))
            .await
            .json();
        assert_eq!(page["total"], 2);
        assert_eq!(page["items"][0]["id"], alice.as_str(), "newest first");
        assert_eq!(client.get(ADMIN).await.status, StatusCode::UNAUTHORIZED);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn triage_keeps_a_history_and_refusals_change_nothing() {
    with_service(|client, _| async move {
        let path = format!("{ADMIN}/{}", submit(&client, "alice").await);
        let editor = client.editor();
        let first = editor
            .patch(
                &path,
                json!({ "newStatus": "triaged", "note": "call back" }),
            )
            .await
            .json();
        assert_eq!(
            (&first["status"], &first["notesMd"]),
            (&json!("triaged"), &json!("call back"))
        );
        let refused = editor
            .patch(&path, json!({ "newStatus": "new", "note": "lost" }))
            .await;
        assert_eq!(refused.status, StatusCode::CONFLICT);
        assert_eq!(
            refused.json(),
            json!({ "detail": "cannot transition triaged -> new" })
        );

        let unchanged = editor.patch(&path, json!({})).await.json();
        assert_eq!(unchanged, first, "events are read back in order");
        let events = unchanged["events"].as_array().unwrap();
        let kinds: Vec<_> = events.iter().map(|event| &event["kind"]).collect();
        assert_eq!(
            json!(kinds),
            json!(["created", "note_added", "status_changed"])
        );

        let missing = "00000000-0000-0000-0000-000000000009";
        let missing = editor.patch(&format!("{ADMIN}/{missing}"), json!({})).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
    })
    .await;
}
