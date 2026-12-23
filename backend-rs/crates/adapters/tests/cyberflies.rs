//! The meetings client against a local stand-in for Cyberflies.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use cyberdyne_adapters::cyberflies::CyberfliesClient;
use cyberdyne_domain::meetings::{MeetingDetail, MeetingSummary, Meetings};
use serde_json::{Value, json};

type Requests = Arc<Mutex<Vec<String>>>;

/// Gives every request the same answer, and records it as `METHOD uri authorization body`. It is
/// served below a path, which neither the records nor the errors show.
async fn upstream(status: StatusCode, answer: Value) -> (CyberfliesClient, Requests) {
    let requests = Requests::default();
    let reply = move |State(requests): State<Requests>,
                      method: Method,
                      uri: Uri,
                      headers: HeaderMap,
                      body: Bytes| async move {
        let authorization = headers
            .get("authorization")
            .map_or("-", |v| v.to_str().unwrap());
        let body = String::from_utf8(body.to_vec()).unwrap();
        let uri = uri.to_string();
        let uri = uri.strip_prefix("/base").unwrap();
        let line = format!("{method} {uri} {authorization} {body}");
        requests.lock().unwrap().push(line.trim_end().to_owned());
        (status, Json(answer))
    };
    let app = Router::new().fallback(reply).with_state(requests.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/base/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    (
        CyberfliesClient::new(reqwest::Client::new(), &url),
        requests,
    )
}

#[tokio::test]
async fn a_meeting_maps_its_summary_and_transcript() {
    let recording = json!({
        "id": "rec-7", "status": "completed", "captured_at": "2026-06-02T10:00:00Z",
        "created_at": "later",
        "summary": {
            "headline": "Sprint planning", "abstract": "Planned the sprint.",
            "bullets": ["Pick stories", "Estimate"],
        },
        "transcription": {
            "text": "We planned the sprint.", "word_count": 4, "duration_seconds": 600.5,
        },
    });
    let (client, requests) = upstream(StatusCode::OK, recording).await;
    let expected = MeetingDetail {
        id: "rec-7".to_owned(),
        headline: "Sprint planning".to_owned(),
        r#abstract: "Planned the sprint.".to_owned(),
        bullets: vec!["Pick stories".to_owned(), "Estimate".to_owned()],
        transcript: "We planned the sprint.".to_owned(),
        status: "completed".to_owned(),
        created_at: "2026-06-02T10:00:00Z".to_owned(),
        word_count: 4,
        duration_seconds: Some(600.5),
    };
    assert_eq!(
        client.get("rec-7", Some("tok-9")).await.unwrap(),
        Some(expected)
    );
    client.get("../chat?x", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        [
            "GET /api/v1/recordings/rec-7 Bearer tok-9",
            "GET /api/v1/recordings/..%2Fchat%3Fx -",
        ]
    );
}

#[tokio::test]
async fn an_unprocessed_meeting_has_blanks() {
    let recording = json!({ "id": "rec-8", "status": "processing", "created_at": "2026-06-03" });
    let (client, _) = upstream(StatusCode::OK, recording).await;
    let detail = client.get("rec-8", Some("t")).await.unwrap().unwrap();
    assert_eq!(
        (detail.id.as_str(), detail.created_at.as_str()),
        ("rec-8", "2026-06-03")
    );
    assert_eq!(
        (detail.headline.as_str(), detail.transcript.as_str()),
        ("", "")
    );
    assert!(detail.bullets.is_empty());
    assert_eq!((detail.word_count, detail.duration_seconds), (0, None));
}

#[tokio::test]
async fn an_unknown_meeting_is_none_but_other_failures_are_errors() {
    let (client, _) = upstream(StatusCode::NOT_FOUND, json!({ "detail": "not found" })).await;
    assert_eq!(client.get("missing", Some("t")).await.unwrap(), None);
    let error = client.ask("q", None).await.unwrap_err().to_string();
    assert_eq!(
        error,
        r#"cyberflies /api/v1/chat 404: {"detail":"not found"}"#
    );

    let (client, _) = upstream(StatusCode::BAD_GATEWAY, json!("x".repeat(500))).await;
    let error = client.get("rec-1", None).await.unwrap_err().to_string();
    let expected = format!(
        "cyberflies /api/v1/recordings/rec-1 502: \"{}",
        "x".repeat(239)
    );
    assert_eq!(error, expected);
}

#[tokio::test]
async fn questions_go_to_the_meetings_agent() {
    let (client, requests) = upstream(StatusCode::OK, json!({ "reply": "Tuesday" })).await;
    assert_eq!(client.ask("When?", Some("t")).await.unwrap(), "Tuesday");
    let expected = r#"POST /api/v1/chat Bearer t {"messages":[{"role":"user","content":"When?"}]}"#;
    assert_eq!(*requests.lock().unwrap(), [expected]);
}

#[tokio::test]
async fn untitled_recordings_are_listed_by_id() {
    let page = json!({ "items": [
        { "id": "a", "summary": { "headline": "Standup" }, "status": "completed", "captured_at": "t1" },
        { "id": "0123456789", "summary": null, "status": "processing", "created_at": "t2" },
        "junk",
    ] });
    let (client, requests) = upstream(StatusCode::OK, page).await;
    let meeting = |id: &str, headline: &str, status: &str, at: &str| MeetingSummary {
        id: id.to_owned(),
        headline: headline.to_owned(),
        status: status.to_owned(),
        created_at: at.to_owned(),
    };
    assert_eq!(
        client.list(Some("t")).await.unwrap(),
        [
            meeting("a", "Standup", "completed", "t1"),
            meeting("0123456789", "Recording 01234567", "processing", "t2"),
        ]
    );
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v1/recordings?limit=50 Bearer t"]
    );
}
