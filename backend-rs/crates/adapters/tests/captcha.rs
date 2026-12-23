//! Captcha checks against a local stand-in for Cloudflare Turnstile.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;
use std::sync::Arc;

use axum::http::StatusCode;
use axum::routing::post;
use axum::{Form, Json, Router};
use cyberdyne_adapters::captcha;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_domain::leads::Captcha;
use serde_json::{Value, json};

/// Accepts the token "good" sent with the secret "s3cret" from 1.2.3.4.
async fn siteverify(Form(form): Form<HashMap<String, String>>) -> (StatusCode, Json<Value>) {
    let sent = |name: &str| form.get(name).map(String::as_str);
    if sent("response") == Some("outage") {
        return (StatusCode::BAD_GATEWAY, Json(json!({})));
    }
    if sent("secret") != Some("s3cret") {
        let codes = ["invalid-input-secret", "other"];
        return (
            StatusCode::OK,
            Json(json!({ "success": false, "error-codes": codes })),
        );
    }
    let known = sent("response") == Some("good") && sent("remoteip") == Some("1.2.3.4");
    (StatusCode::OK, Json(json!({ "success": known })))
}

async fn configured(vars: &[(&str, &str)]) -> Arc<dyn Captcha> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let app = Router::new().route("/", post(siteverify));
    tokio::spawn(async move { axum::serve(listener, app).await });
    let vars = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned()));
    let settings = Settings::from_vars(vars).unwrap();
    captcha::from_settings(&settings, reqwest::Client::new(), &url)
}

async fn verdict(captcha: &dyn Captcha, token: &str) -> String {
    let verdict = captcha.verify(token, Some("1.2.3.4")).await;
    verdict.map_or_else(|error| error.to_string(), |()| "ok".to_owned())
}

#[tokio::test]
async fn turnstile_decides() {
    let captcha = configured(&[
        ("CAPTCHA_PROVIDER", "turnstile"),
        ("CAPTCHA_SECRET", "s3cret"),
    ])
    .await;
    for (token, expected) in [
        ("good", "ok"),
        ("bad", "turnstile rejected token: []"),
        ("", "captcha token missing"),
        ("outage", "turnstile siteverify returned 502"),
    ] {
        assert_eq!(verdict(captcha.as_ref(), token).await, expected);
    }
    assert!(
        captcha.verify("good", None).await.is_err(),
        "the address is forwarded"
    );
}

#[tokio::test]
async fn a_wrong_secret_is_reported() {
    let captcha = configured(&[("CAPTCHA_PROVIDER", "turnstile"), ("CAPTCHA_SECRET", "x")]).await;
    let expected = "turnstile rejected token: ['invalid-input-secret', 'other']";
    assert_eq!(verdict(captcha.as_ref(), "good").await, expected);
}

#[tokio::test]
async fn turnstile_without_a_secret_refuses_everyone() {
    let provider = ("CAPTCHA_PROVIDER", "turnstile");
    for vars in [vec![provider], vec![provider, ("CAPTCHA_SECRET", "")]] {
        let captcha = configured(&vars).await;
        let expected = "captcha is not configured";
        assert_eq!(verdict(captcha.as_ref(), "good").await, expected);
    }
}

#[tokio::test]
async fn by_default_any_token_will_do() {
    let captcha = configured(&[]).await;
    assert_eq!(verdict(captcha.as_ref(), "anything").await, "ok");
    assert_eq!(verdict(captcha.as_ref(), "").await, "captcha token missing");
}
