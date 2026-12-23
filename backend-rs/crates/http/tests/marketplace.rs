//! Checkout to delivery, and everything Stripe or a stranger may send to the webhook.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::Utc;
use cyberdyne_adapters::settings::Secret;
use cyberdyne_adapters::stripe::SignatureVerifier;
use cyberdyne_domain::marketplace::{CheckoutError, CheckoutGateway, CheckoutSession, Product};
use cyberdyne_domain::notifications::{LicenseDelivery, LicenseNotifier, UndeliveredLicense};
use cyberdyne_http::AppState;
use cyberdyne_testkit::{Client, Reply, with_service, with_state};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

const SECRET: &str = "whsec_test";
const WEBHOOK: &str = "/api/v1/stripe/webhook";
const CHECKOUT: &str = "/api/v1/marketplace/checkout";
const LICENSE: &str = "license-trade4me";
const TRAINING: &str = "training-web3-basics";

#[derive(Clone, Default)]
struct Outbox(Arc<Mutex<Vec<LicenseDelivery>>>);

#[async_trait]
impl LicenseNotifier for Outbox {
    async fn license_issued(&self, delivery: &LicenseDelivery) -> Result<(), UndeliveredLicense> {
        self.0.lock().unwrap().push(delivery.clone());
        Ok(())
    }
}

impl Outbox {
    fn sent(&self) -> Vec<LicenseDelivery> {
        self.0.lock().unwrap().clone()
    }
}

/// Verifies signatures, and keeps what would be emailed.
fn real_stripe(outbox: &Outbox) -> impl FnOnce(&mut AppState) + use<> {
    let outbox = outbox.clone();
    move |state| {
        state.webhooks = Arc::new(SignatureVerifier::new(Secret::new(SECRET)));
        state.license_notifier = Arc::new(outbox);
    }
}

fn buyer(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(2)))
}

fn webhook(body: impl Into<Vec<u8>>, signature: Option<&str>) -> Request<Body> {
    let mut request = Request::post(WEBHOOK);
    if let Some(signature) = signature {
        request = request.header("stripe-signature", signature);
    }
    request.body(Body::from(body.into())).unwrap()
}

fn sign(secret: &str, body: &str) -> String {
    let now = Utc::now().timestamp();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{now}.{body}").as_bytes());
    format!("t={now},v1={}", hex::encode(mac.finalize().into_bytes()))
}

async fn deliver(client: &Client, event: &Value) -> Reply {
    let body = event.to_string();
    let signature = sign(SECRET, &body);
    client.send(webhook(body, Some(&signature))).await
}

fn completed(id: &str, session: &str) -> Value {
    json!({
        "id": id, "type": "checkout.session.completed",
        "data": { "object": {
            "id": session, "payment_intent": format!("pi_{session}"), "amount_total": 49900,
            "customer_details": { "email": "buyer@example.com", "name": "Ada" },
        }},
    })
}

fn refunded(id: &str, session: &str) -> Value {
    json!({
        "id": id, "type": "charge.refunded",
        "data": { "object": { "id": "ch_1", "payment_intent": format!("pi_{session}") } },
    })
}

/// Starts a checkout and returns its session id.
async fn order(client: &Client, product: &str) -> String {
    let body = json!({ "productSlug": product });
    let reply = buyer(client).post(CHECKOUT, body).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    reply.json()["sessionId"].as_str().unwrap().to_owned()
}

async fn my(client: &Client, what: &str) -> Vec<Value> {
    let reply = buyer(client).get(&format!("/api/v1/me/{what}")).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json().as_array().unwrap().clone()
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap()
}

fn assert_detail(reply: &Reply, status: StatusCode, detail: &str) {
    assert_eq!(reply.status, status);
    assert_eq!(reply.json(), json!({ "detail": detail }));
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_catalogue_is_public_and_filtered() {
    with_service(|client, _| async move {
        let slugs = async |query: &str| -> Vec<String> {
            let path = format!("/api/v1/marketplace/products{query}");
            let products = client.get(&path).await.json();
            let products = products.as_array().unwrap().iter();
            products
                .map(|product| product["slug"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(slugs("").await.len(), 14);
        assert_eq!(slugs("?category=&type_=").await.len(), 14);
        let licenses = slugs("?type_=license").await;
        assert_eq!(licenses.len(), 4);
        assert_eq!(slugs("?category=Licenses&type_=license").await, licenses);
        assert!(slugs("?category=Licenses&type_=service").await.is_empty());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn checkout_opens_a_session_and_saves_a_pending_order() {
    with_service(|client, _| async move {
        let session = order(&client, LICENSE).await;
        assert!(session.starts_with("cs_mock_"));
        let orders = my(&client, "orders").await;
        assert_eq!(orders.len(), 1);
        assert_eq!(orders[0]["status"], "pending");
        assert_eq!(orders[0]["productSlug"], LICENSE);
        assert_eq!(orders[0]["paidAt"], Value::Null);
        // Other people do not see it.
        let other = client.with_token(format!("user:{}", Uuid::from_u128(3)));
        assert_eq!(other.get("/api/v1/me/orders").await.json(), json!([]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn checkout_refuses_what_cannot_be_sold() {
    with_service(|client, pool| async move {
        let buyer = buyer(&client);
        let try_to_buy = async |slug: &str| {
            let body = json!({ "productSlug": slug });
            buyer.post(CHECKOUT, body).await
        };
        assert_detail(
            &try_to_buy("nope").await,
            StatusCode::NOT_FOUND,
            "no product with slug='nope'",
        );
        assert_detail(
            &try_to_buy("backend-api").await,
            StatusCode::CONFLICT,
            "product backend-api is a service — use lead capture instead",
        );
        assert_detail(
            &try_to_buy("license-surf4me").await,
            StatusCode::CONFLICT,
            "product license-surf4me is not purchasable (status=coming_soon)",
        );
        let body = json!({ "productSlug": LICENSE });
        let anonymous = client.post(CHECKOUT, body.clone()).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        let service = client.with_token("service:bot").post(CHECKOUT, body).await;
        assert_detail(&service, StatusCode::FORBIDDEN, "user token required");
        assert_eq!(count(&pool, "marketplace_orders").await, 0);
    })
    .await;
}

struct BrokenGateway;

#[async_trait]
impl CheckoutGateway for BrokenGateway {
    async fn create_session(
        &self,
        _: &Product,
        _: Uuid,
        _: &str,
        _: &str,
    ) -> Result<CheckoutSession, CheckoutError> {
        Err(CheckoutError::Failed("sk_live_secret is wrong".to_owned()))
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_failed_checkout_saves_no_order_and_reveals_nothing() {
    with_state(
        |state| state.checkout = Arc::new(BrokenGateway),
        |client, pool| async move {
            let body = json!({ "productSlug": LICENSE });
            let reply = buyer(&client).post(CHECKOUT, body).await;
            assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(reply.bytes, b"Internal Server Error");
            assert_eq!(count(&pool, "marketplace_orders").await, 0);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_paid_license_is_emailed_once_then_revoked_by_a_refund() {
    let outbox = Outbox::default();
    with_state(real_stripe(&outbox), |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let paid = completed("evt_paid", &session);
        assert_eq!(deliver(&client, &paid).await.json()["status"], "ok");
        let again = deliver(&client, &paid).await;
        assert_eq!(again.status, StatusCode::OK);
        assert_eq!(again.json(), json!({ "status": "duplicate" }));

        assert_eq!(my(&client, "orders").await[0]["status"], "paid");
        let [license] = &my(&client, "licenses").await[..] else {
            panic!("expected one license");
        };
        assert_eq!(license["isActive"], true);
        assert_eq!(license["plaintextKey"], Value::Null);

        let [delivery] = &outbox.sent()[..] else {
            panic!("expected one email");
        };
        assert_eq!(delivery.to_email, "buyer@example.com");
        let hash: String = sqlx::query_scalar("SELECT key_hash FROM marketplace_licenses")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(hash, hex::encode(Sha256::digest(&delivery.plaintext_key)));

        let refund = deliver(&client, &refunded("evt_refund", &session)).await;
        assert_eq!(refund.json()["status"], "ok");
        assert_eq!(my(&client, "orders").await[0]["status"], "refunded");
        assert_eq!(my(&client, "licenses").await[0]["isActive"], false);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_paid_training_enrolls_once() {
    with_state(real_stripe(&Outbox::default()), |client, pool| async move {
        for id in ["evt_1", "evt_2"] {
            let session = order(&client, TRAINING).await;
            let reply = deliver(&client, &completed(id, &session)).await;
            assert_eq!(reply.json()["status"], "ok");
        }
        // Enrolling by hand finds the enrolment that was paid for.
        let enroll = "/api/v1/learning/paths/blockchain-developer/enroll";
        let reply = buyer(&client).post(enroll, json!({})).await;
        assert_eq!(reply.status, StatusCode::CREATED);
        let enrolled: Vec<(Uuid, String, String)> =
            sqlx::query_as("SELECT user_id, path_slug, status FROM enrollments")
                .fetch_all(&pool)
                .await
                .unwrap();
        let expected = (
            Uuid::from_u128(2),
            "blockchain-developer".to_owned(),
            "active".to_owned(),
        );
        assert_eq!(enrolled, [expected]);
    })
    .await;
}

/// Sends every event at the same time, and returns the answers in order.
async fn deliver_together(client: &Client, events: Vec<Value>) -> Vec<Reply> {
    let sent: Vec<_> = events
        .into_iter()
        .map(|event| {
            let client = client.clone();
            tokio::spawn(async move { deliver(&client, &event).await })
        })
        .collect();
    let mut replies = Vec::new();
    for reply in sent {
        replies.push(reply.await.unwrap());
    }
    replies
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs TEST_DATABASE_URL"]
async fn concurrent_deliveries_of_one_event_fulfil_it_once() {
    let outbox = Outbox::default();
    with_state(real_stripe(&outbox), |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let events = vec![completed("evt_1", &session); 8];
        let replies = deliver_together(&client, events).await;
        let mut statuses: Vec<_> = replies
            .iter()
            .map(|reply| reply.json()["status"].as_str().unwrap().to_owned())
            .collect();
        statuses.sort();
        assert_eq!(statuses[..7], vec!["duplicate"; 7]);
        assert_eq!(statuses[7], "ok");
        assert_eq!(count(&pool, "marketplace_licenses").await, 1);
        assert_eq!(outbox.sent().len(), 1);
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs TEST_DATABASE_URL"]
async fn concurrent_events_about_one_order_fulfil_it_once() {
    let outbox = Outbox::default();
    with_state(real_stripe(&outbox), |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let events = (0..8)
            .map(|n| completed(&format!("evt_{n}"), &session))
            .collect();
        let replies = deliver_together(&client, events).await;
        assert!(replies.iter().all(|reply| reply.status == StatusCode::OK));
        assert_eq!(count(&pool, "marketplace_licenses").await, 1);
        assert_eq!(outbox.sent().len(), 1);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_event_that_fails_is_handled_when_retried() {
    let outbox = Outbox::default();
    with_state(real_stripe(&outbox), |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let hide = "UPDATE marketplace_products SET status = 'broken' WHERE slug = $1";
        let restore = "UPDATE marketplace_products SET status = 'available' WHERE slug = $1";
        let event = completed("evt_1", &session);
        sqlx::query(hide)
            .bind(LICENSE)
            .execute(&pool)
            .await
            .unwrap();
        let failed = deliver(&client, &event).await;
        assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(my(&client, "orders").await[0]["status"], "pending");
        assert!(outbox.sent().is_empty());
        sqlx::query(restore)
            .bind(LICENSE)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(deliver(&client, &event).await.json()["status"], "ok");
        assert_eq!(outbox.sent().len(), 1);
    })
    .await;
}

/// A relay that is down for the first message.
#[derive(Clone, Default)]
struct Recovering(Arc<Mutex<Vec<LicenseDelivery>>>);

#[async_trait]
impl LicenseNotifier for Recovering {
    async fn license_issued(&self, delivery: &LicenseDelivery) -> Result<(), UndeliveredLicense> {
        let mut attempts = self.0.lock().unwrap();
        attempts.push(delivery.clone());
        match attempts.len() {
            1 => Err(UndeliveredLicense),
            _ => Ok(()),
        }
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_license_that_cannot_be_emailed_is_issued_when_stripe_retries() {
    let relay = Recovering::default();
    let notifier = Arc::new(relay.clone());
    let setup = |state: &mut AppState| {
        state.webhooks = Arc::new(SignatureVerifier::new(Secret::new(SECRET)));
        state.license_notifier = notifier;
    };
    with_state(setup, |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let event = completed("evt_1", &session);
        let failed = deliver(&client, &event).await;
        assert_eq!(failed.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(my(&client, "orders").await[0]["status"], "pending");
        for table in ["marketplace_licenses", "stripe_webhook_events"] {
            assert_eq!(count(&pool, table).await, 0, "{table}");
        }

        assert_eq!(deliver(&client, &event).await.json()["status"], "ok");
        assert_eq!(my(&client, "licenses").await.len(), 1);
        assert_eq!(relay.0.lock().unwrap().len(), 2);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn forged_events_are_rejected_and_do_nothing() {
    with_state(real_stripe(&Outbox::default()), |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let body = completed("evt_1", &session).to_string();
        let missing = client.send(webhook(body.clone(), None)).await;
        let empty = client.send(webhook(body.clone(), Some(""))).await;
        for reply in [missing, empty] {
            assert_detail(
                &reply,
                StatusCode::BAD_REQUEST,
                "missing Stripe-Signature header",
            );
        }
        let forged = sign("whsec_guess", &body);
        let reply = client.send(webhook(body, Some(&forged))).await;
        assert_detail(
            &reply,
            StatusCode::BAD_REQUEST,
            "stripe webhook signature mismatch",
        );
        assert_eq!(my(&client, "orders").await[0]["status"], "pending");
        assert_eq!(count(&pool, "stripe_webhook_events").await, 0);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_empty_webhook_secret_never_fulfils_an_order() {
    let unconfigured =
        |state: &mut AppState| state.webhooks = Arc::new(SignatureVerifier::new(Secret::new("")));
    with_state(unconfigured, |client, pool| async move {
        let session = order(&client, LICENSE).await;
        let body = completed("evt_1", &session).to_string();
        let signature = sign("", &body);
        let reply = client.send(webhook(body, Some(&signature))).await;
        assert_detail(
            &reply,
            StatusCode::BAD_REQUEST,
            "stripe webhook is not configured",
        );
        assert_eq!(count(&pool, "stripe_webhook_events").await, 0);
        assert_eq!(my(&client, "orders").await[0]["status"], "pending");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn oversized_events_are_refused_before_the_signature_is_checked() {
    with_state(real_stripe(&Outbox::default()), |client, _| async move {
        let limit = 256 * 1024;
        let send = async |body: Body, declared: Option<usize>| {
            let mut request = Request::post(WEBHOOK).header("stripe-signature", "t=1,v1=deadbeef");
            if let Some(length) = declared {
                request = request.header("content-length", length);
            }
            client.send(request.body(body).unwrap()).await
        };
        let too_large = "webhook payload too large";
        // An honest length, no length, and a false one.
        let big = || Body::from(vec![b'x'; limit + 1]);
        for declared in [Some(limit + 1), None, Some(10)] {
            let reply = send(big(), declared).await;
            assert_detail(&reply, StatusCode::PAYLOAD_TOO_LARGE, too_large);
        }
        let largest = send(Body::from(vec![b'x'; limit]), Some(limit)).await;
        assert_eq!(largest.status, StatusCode::BAD_REQUEST);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_stored_event_has_no_personal_data() {
    with_state(real_stripe(&Outbox::default()), |client, pool| async move {
        deliver(&client, &completed("evt_1", "cs_unknown")).await;
        let (kind, payload): (String, Value) = sqlx::query_as(
            "SELECT type, payload FROM stripe_webhook_events WHERE stripe_event_id = 'evt_1'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(kind, "checkout.session.completed");
        let object = &payload["data"]["object"];
        assert_eq!(object["id"], "cs_unknown");
        assert_eq!(object["amount_total"], 49900);
        let redacted = json!({ "email": "[redacted]", "name": "[redacted]" });
        assert_eq!(object["customer_details"], redacted);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn editors_revoke_licenses_once() {
    with_state(real_stripe(&Outbox::default()), |client, _| async move {
        let session = order(&client, LICENSE).await;
        deliver(&client, &completed("evt_1", &session)).await;
        let id = my(&client, "licenses").await[0]["id"].clone();
        let id = id.as_str().unwrap();
        let path = format!("/api/v1/admin/marketplace/licenses/{id}/revoke");
        let refused = buyer(&client).post(&path, json!(null)).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);

        let revoked = client.editor().post(&path, json!(null)).await;
        assert_eq!(revoked.status, StatusCode::OK);
        assert_eq!(revoked.json()["isActive"], false);
        assert_eq!(my(&client, "licenses").await[0], revoked.json());
        let again = client.editor().post(&path, json!(null)).await;
        let detail = format!("license {id} already revoked");
        assert_detail(&again, StatusCode::CONFLICT, &detail);

        let unknown = path.replace(id, &Uuid::nil().to_string());
        let unknown = client.editor().post(&unknown, json!(null)).await;
        let detail = format!("no license with id={}", Uuid::nil());
        assert_detail(&unknown, StatusCode::NOT_FOUND, &detail);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn stored_events_keep_their_key_order_and_every_character() {
    with_service(|client, pool| async move {
        let body = r#"{"id":"evt_1","type":"other","data":{"z":1,"a":"x\u0000y"}}"#;
        let request = Request::post("/api/v1/stripe/webhook")
            .header("stripe-signature", "t=1,v1=00")
            .body(Body::from(body))
            .unwrap();
        assert_eq!(client.send(request).await.status, StatusCode::OK);
        let query = sqlx::query_scalar("SELECT payload::text FROM stripe_webhook_events");
        let stored: String = query.fetch_one(&pool).await.unwrap();
        assert_eq!(stored, body);
    })
    .await;
}
