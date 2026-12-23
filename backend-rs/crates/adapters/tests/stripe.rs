#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::settings::{Secret, Settings};
use cyberdyne_adapters::stripe::{self, SignatureVerifier, StripeCheckout};
use cyberdyne_domain::marketplace::{
    CheckoutError, CheckoutGateway, PaymentEvent, Product, ProductStatus, ProductType,
    WebhookError, WebhookVerifier,
};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use uuid::Uuid;

const SECRET: &str = "whsec_test";
const NOW: i64 = 1_700_000_000;
const EVENT: &[u8] = br#"{"id": "evt_1", "type": "checkout.session.completed"}"#;

fn digest(secret: &str, timestamp: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{timestamp}.").as_bytes());
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

fn sign(secret: &str, timestamp: i64, body: &[u8]) -> String {
    format!("t={timestamp},v1={}", digest(secret, timestamp, body))
}

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap()
}

fn verify(body: &[u8], signature: &str) -> Result<PaymentEvent, WebhookError> {
    SignatureVerifier::new(Secret::new(SECRET)).verify(body, signature, at(NOW))
}

fn settings(vars: &[(&str, &str)]) -> Settings {
    let vars = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned()));
    Settings::from_vars(vars).unwrap()
}

#[test]
fn a_signed_event_is_accepted() {
    let event = verify(EVENT, &sign(SECRET, NOW, EVENT)).unwrap();
    assert_eq!(event.id, "evt_1");
    assert_eq!(event.kind, "checkout.session.completed");
    assert_eq!(event.payload["id"], "evt_1");
}

#[test]
fn any_of_several_signatures_may_match() {
    let good = digest(SECRET, NOW, EVENT);
    let header = format!("t={NOW}, v0=old, v1={}, v1={good}", "0".repeat(64));
    assert!(verify(EVENT, &header).is_ok());
}

#[test]
fn wrong_signatures_are_rejected() {
    let good = digest(SECRET, NOW, EVENT);
    let mismatch = WebhookError::Rejected("stripe webhook signature mismatch");
    for header in [
        format!("t={NOW},v1=00"),
        format!("t={NOW},v1="),
        format!("t={NOW},v1={}", &good[..63]),
        format!("t={NOW},v1={good}0"),
        // The timestamp is part of what is signed.
        format!("t={},v1={good}", NOW + 1),
        sign("whsec_other", NOW, EVENT),
    ] {
        assert_eq!(verify(EVENT, &header).unwrap_err(), mismatch, "{header}");
    }
    let tampered = br#"{"id": "evt_2", "type": "checkout.session.completed"}"#;
    let header = sign(SECRET, NOW, EVENT);
    assert_eq!(verify(tampered, &header).unwrap_err(), mismatch);
}

#[test]
fn events_more_than_five_minutes_away_are_rejected() {
    for (timestamp, accepted) in [
        (NOW - 300, true),
        (NOW + 300, true),
        (NOW - 301, false),
        (NOW + 301, false),
        (i64::MIN, false),
        (i64::MAX, false),
    ] {
        let result = verify(EVENT, &sign(SECRET, timestamp, EVENT));
        assert_eq!(result.is_ok(), accepted, "{timestamp}");
    }
}

#[test]
fn malformed_headers_are_rejected() {
    for (header, reason) in [
        ("", "missing Stripe-Signature header"),
        ("nonsense", "Stripe-Signature header malformed"),
        ("t=1700000000", "Stripe-Signature header malformed"),
        ("v1=00", "Stripe-Signature header malformed"),
        ("t=soon,v1=00", "invalid Stripe-Signature timestamp"),
    ] {
        let error = verify(EVENT, header).unwrap_err();
        assert_eq!(error, WebhookError::Rejected(reason));
    }
}

#[test]
fn events_need_an_id_and_a_type() {
    for body in ["{}", r#"{"id": "evt_1"}"#, r#"{"id": "", "type": "t"}"#] {
        let error = verify(body.as_bytes(), &sign(SECRET, NOW, body.as_bytes())).unwrap_err();
        let reason = "stripe webhook body missing id / type";
        assert_eq!(error, WebhookError::Rejected(reason));
    }
}

#[test]
fn signed_nonsense_is_unreadable() {
    for body in ["{bad", "[]", r#"{"id": 5, "type": "t"}"#] {
        let error = verify(body.as_bytes(), &sign(SECRET, NOW, body.as_bytes())).unwrap_err();
        assert!(matches!(error, WebhookError::Unreadable(_)), "{body}");
    }
}

/// Compose passes an unset secret as an empty one. Anyone can sign with an empty key, so such
/// signatures, and unsigned events, must all be refused.
#[test]
fn an_empty_webhook_secret_refuses_everything() {
    for secret in ["", " "] {
        let verifier = stripe::webhook_verifier(&settings(&[("STRIPE_WEBHOOK_SECRET", secret)]));
        for header in [
            sign(secret, NOW, EVENT),
            "ignored".to_owned(),
            String::new(),
        ] {
            let error = verifier.verify(EVENT, &header, at(NOW)).unwrap_err();
            assert_eq!(error, WebhookError::Unconfigured);
        }
    }
}

#[test]
fn a_configured_secret_checks_signatures() {
    let verifier = stripe::webhook_verifier(&settings(&[("STRIPE_WEBHOOK_SECRET", SECRET)]));
    assert!(verifier.verify(EVENT, "ignored", at(NOW)).is_err());
    let signature = sign(SECRET, NOW, EVENT);
    assert!(verifier.verify(EVENT, &signature, at(NOW)).is_ok());
}

#[test]
fn shared_environments_never_trust_unsigned_events() {
    for environment in ["staging", "production"] {
        let verifier = stripe::webhook_verifier(&settings(&[("ENVIRONMENT", environment)]));
        for header in ["ignored", &sign("", NOW, EVENT)] {
            let error = verifier.verify(EVENT, header, at(NOW)).unwrap_err();
            assert_eq!(error, WebhookError::Unconfigured);
        }
    }
}

#[test]
fn only_an_absent_webhook_secret_trusts_every_event() {
    let verifier = stripe::webhook_verifier(&settings(&[]));
    let event = verifier.verify(EVENT, "ignored", at(NOW)).unwrap();
    assert_eq!(event.id, "evt_1");
    let bare = verifier.verify(b"{}", "ignored", at(NOW)).unwrap();
    assert_eq!((bare.id.as_str(), bare.kind.as_str()), ("evt_mock", ""));
}

#[test]
fn printing_an_event_leaves_out_its_payload() {
    let body = br#"{"id": "evt_1", "type": "t", "email": "buyer@example.com"}"#;
    let event = verify(body, &sign(SECRET, NOW, body)).unwrap();
    let printed = format!("{event:?}");
    assert!(printed.contains("evt_1"));
    assert!(!printed.contains("buyer@example.com"));
}

fn product() -> Product {
    Product {
        slug: "lic".to_owned(),
        kind: ProductType::License,
        title: "License".to_owned(),
        description_md: String::new(),
        price_cents: 100,
        currency: "USD".to_owned(),
        duration_label: String::new(),
        features: Vec::new(),
        category: String::new(),
        subcategory: None,
        image_url: String::new(),
        popular: false,
        status: ProductStatus::Available,
        stripe_price_id: Some("price_y".to_owned()),
        linked_learning_path_slug: None,
    }
}

type Received = Arc<Mutex<Vec<(HeaderMap, String)>>>;

/// A local stand-in for Stripe that always gives the same answer, and what it received.
async fn stripe_answering(status: StatusCode, answer: Value) -> (String, Received) {
    let received = Received::default();
    let handler = move |State(received): State<Received>, headers: HeaderMap, body: String| {
        received.lock().unwrap().push((headers, body));
        async move { (status, Json(answer)) }
    };
    let app = Router::new()
        .route("/v1/checkout/sessions", post(handler))
        .with_state(received.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, received)
}

#[tokio::test]
async fn checkout_sends_stripe_the_price_the_buyer_and_the_return_addresses() {
    let answer = json!({ "id": "cs_1", "url": "https://checkout.example/cs_1", "object": "x" });
    let (base, received) = stripe_answering(StatusCode::OK, answer).await;
    let gateway = StripeCheckout::new(reqwest::Client::new(), Secret::new("sk_test_x"), base);
    let success = "http://site/marketplace?session={CHECKOUT_SESSION_ID}";
    let session = gateway
        .create_session(&product(), Uuid::nil(), success, "http://site/cancel")
        .await
        .unwrap();
    assert_eq!(session.session_id, "cs_1");
    assert_eq!(session.url, "https://checkout.example/cs_1");

    let received = received.lock().unwrap();
    let (headers, body) = &received[0];
    // `sk_test_x:` as basic credentials.
    assert_eq!(headers[header::AUTHORIZATION], "Basic c2tfdGVzdF94Og==");
    let nil = Uuid::nil();
    let expected = format!(
        "mode=payment&line_items%5B0%5D%5Bprice%5D=price_y&line_items%5B0%5D%5Bquantity%5D=1\
         &success_url=http%3A%2F%2Fsite%2Fmarketplace%3Fsession%3D%7BCHECKOUT_SESSION_ID%7D\
         &cancel_url=http%3A%2F%2Fsite%2Fcancel&client_reference_id={nil}\
         &metadata%5Bproduct_slug%5D=lic&metadata%5Buser_id%5D={nil}"
    );
    assert_eq!(*body, expected);
}

#[tokio::test]
async fn a_stripe_error_is_reported_with_its_reason_only() {
    let answer = json!({
        "error": { "type": "invalid_request_error", "message": "No such price", "param": "p" },
        "customer_email": "buyer@example.com",
    });
    let (base, _) = stripe_answering(StatusCode::BAD_REQUEST, answer).await;
    let gateway = StripeCheckout::new(reqwest::Client::new(), Secret::new("sk_test_x"), base);
    let error = gateway
        .create_session(&product(), Uuid::nil(), "s", "c")
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "stripe checkout failed: 400 Bad Request invalid_request_error: No such price"
    );
}

#[tokio::test]
async fn an_empty_secret_key_refuses_checkout_and_only_an_absent_one_mocks_it() {
    let gateway = |vars| stripe::checkout_gateway(&settings(vars), reqwest::Client::new());
    let refused = gateway(&[("STRIPE_SECRET_KEY", "")])
        .create_session(&product(), Uuid::nil(), "s", "c")
        .await;
    assert!(matches!(refused, Err(CheckoutError::Unconfigured)));
    let mocked = gateway(&[])
        .create_session(&product(), Uuid::nil(), "s", "c")
        .await
        .unwrap();
    assert!(mocked.session_id.starts_with("cs_mock_"));
    assert_eq!(mocked.session_id.len(), "cs_mock_".len() + 24);
    let url = format!("/marketplace?mock_session={}", mocked.session_id);
    assert_eq!(mocked.url, url);
}
