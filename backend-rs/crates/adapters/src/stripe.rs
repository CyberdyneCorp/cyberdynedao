//! Stripe: hosted checkout, and proof that webhook events come from Stripe.
//!
//! The mocks are for development, and only an *absent* secret selects them. An empty secret
//! selects the real adapter, which then refuses everything. Events are trusted unsigned only in
//! the local and CI environments.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::marketplace::{
    CheckoutError, CheckoutGateway, CheckoutSession, PaymentEvent, Product, WebhookError,
    WebhookVerifier,
};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::settings::{Environment, Secret, Settings};

const API_BASE: &str = "https://api.stripe.com/v1";
const TIMEOUT: Duration = Duration::from_secs(10);
/// How far an event's timestamp may be from now, which limits replays.
const TOLERANCE_SECONDS: f64 = 300.0;

pub fn checkout_gateway(settings: &Settings, http: reqwest::Client) -> Arc<dyn CheckoutGateway> {
    match &settings.stripe_secret_key {
        Some(key) => Arc::new(StripeCheckout::new(http, key.clone(), API_BASE)),
        None => Arc::new(MockCheckout),
    }
}

pub fn webhook_verifier(settings: &Settings) -> Arc<dyn WebhookVerifier> {
    match (&settings.stripe_webhook_secret, settings.environment) {
        (Some(secret), _) => Arc::new(SignatureVerifier::new(secret.clone())),
        (None, Environment::Local | Environment::Ci) => Arc::new(TrustingVerifier),
        (None, _) => Arc::new(SignatureVerifier::new(Secret::new(""))),
    }
}

fn is_blank(secret: &Secret) -> bool {
    secret.expose().trim().is_empty()
}

pub struct StripeCheckout {
    http: reqwest::Client,
    key: Secret,
    api_base: String,
}

#[derive(Deserialize)]
struct SessionReply {
    id: String,
    url: String,
}

impl StripeCheckout {
    pub fn new(http: reqwest::Client, key: Secret, api_base: impl Into<String>) -> Self {
        Self {
            http,
            key,
            api_base: api_base.into(),
        }
    }
}

fn failed(error: reqwest::Error) -> CheckoutError {
    CheckoutError::Failed(error.to_string())
}

/// What Stripe says went wrong, without the rest of its answer.
fn reason(body: &Value) -> String {
    ["type", "code", "message"]
        .into_iter()
        .filter_map(|field| body["error"][field].as_str())
        .collect::<Vec<_>>()
        .join(": ")
}

#[async_trait]
impl CheckoutGateway for StripeCheckout {
    async fn create_session(
        &self,
        product: &Product,
        user_id: Uuid,
        success_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession, CheckoutError> {
        if is_blank(&self.key) {
            return Err(CheckoutError::Unconfigured);
        }
        let price = product
            .stripe_price_id
            .as_deref()
            .filter(|price| !price.is_empty())
            .ok_or_else(|| {
                CheckoutError::Failed(format!("product {} has no stripe_price_id", product.slug))
            })?;
        let user_id = user_id.to_string();
        let form = [
            ("mode", "payment"),
            ("line_items[0][price]", price),
            ("line_items[0][quantity]", "1"),
            ("success_url", success_url),
            ("cancel_url", cancel_url),
            ("client_reference_id", &user_id),
            ("metadata[product_slug]", &product.slug),
            ("metadata[user_id]", &user_id),
        ];
        let response = self
            .http
            .post(format!("{}/checkout/sessions", self.api_base))
            .basic_auth(self.key.expose(), Some(""))
            .timeout(TIMEOUT)
            .form(&form)
            .send()
            .await
            .map_err(failed)?;
        let status = response.status();
        if !status.is_success() {
            let body = response.json().await.unwrap_or_default();
            return Err(CheckoutError::Failed(format!("{status} {}", reason(&body))));
        }
        let SessionReply { id, url } = response.json().await.map_err(failed)?;
        Ok(CheckoutSession {
            session_id: id,
            url,
        })
    }
}

/// Sells nothing: the address it returns only tells the frontend that checkout is mocked.
pub struct MockCheckout;

#[async_trait]
impl CheckoutGateway for MockCheckout {
    async fn create_session(
        &self,
        _: &Product,
        _: Uuid,
        _: &str,
        _: &str,
    ) -> Result<CheckoutSession, CheckoutError> {
        let random = Uuid::new_v4().simple().to_string();
        let session_id = format!("cs_mock_{}", &random[..24]);
        Ok(CheckoutSession {
            url: format!("/marketplace?mock_session={session_id}"),
            session_id,
        })
    }
}

/// Checks `Stripe-Signature: t=<unix time>,v1=<hex>[,v1=<hex>…]`, where each `v1` is an
/// HMAC-SHA256 of `<unix time>.<body>`. Several appear while the secret is being rotated.
pub struct SignatureVerifier {
    secret: Secret,
}

impl SignatureVerifier {
    pub fn new(secret: Secret) -> Self {
        Self { secret }
    }

    fn expected_signature(&self, timestamp: i64, body: &[u8]) -> Result<String, WebhookError> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.expose().as_bytes())
            .map_err(|_| WebhookError::Unconfigured)?;
        mac.update(format!("{timestamp}.").as_bytes());
        mac.update(body);
        Ok(hex::encode(mac.finalize().into_bytes()))
    }
}

impl WebhookVerifier for SignatureVerifier {
    fn verify(
        &self,
        body: &[u8],
        signature: &str,
        now: DateTime<Utc>,
    ) -> Result<PaymentEvent, WebhookError> {
        // Anyone can sign with an empty key, so this check is what makes it fail closed.
        if is_blank(&self.secret) {
            return Err(WebhookError::Unconfigured);
        }
        let (timestamp, candidates) = parse_signature(signature)?;
        let age = now.timestamp_micros() as f64 / 1e6 - timestamp as f64;
        if age.abs() > TOLERANCE_SECONDS {
            return Err(WebhookError::Rejected(
                "stripe webhook timestamp outside tolerance",
            ));
        }
        let expected = self.expected_signature(timestamp, body)?;
        let matches = |candidate: &&str| candidate.as_bytes().ct_eq(expected.as_bytes()).into();
        if !candidates.iter().any(matches) {
            return Err(WebhookError::Rejected("stripe webhook signature mismatch"));
        }
        let payload = parse_payload(body)?;
        let id = text_field(&payload, "id", "")?;
        let kind = text_field(&payload, "type", "")?;
        if id.is_empty() || kind.is_empty() {
            return Err(WebhookError::Rejected(
                "stripe webhook body missing id / type",
            ));
        }
        Ok(PaymentEvent { id, kind, payload })
    }
}

fn parse_signature(header: &str) -> Result<(i64, Vec<&str>), WebhookError> {
    if header.is_empty() {
        return Err(WebhookError::Rejected("missing Stripe-Signature header"));
    }
    let mut timestamp = None;
    let mut candidates = Vec::new();
    for (name, value) in header.split(',').filter_map(|part| part.split_once('=')) {
        match name.trim() {
            "t" => {
                timestamp =
                    Some(value.trim().parse().map_err(|_| {
                        WebhookError::Rejected("invalid Stripe-Signature timestamp")
                    })?);
            }
            "v1" => candidates.push(value.trim()),
            _ => {}
        }
    }
    match timestamp {
        Some(timestamp) if !candidates.is_empty() => Ok((timestamp, candidates)),
        _ => Err(WebhookError::Rejected("Stripe-Signature header malformed")),
    }
}

/// The parser's message gives a position, never the content.
fn parse_payload(body: &[u8]) -> Result<Value, WebhookError> {
    let payload: Value = serde_json::from_slice(body)
        .map_err(|error| WebhookError::Unreadable(error.to_string()))?;
    if !payload.is_object() {
        return Err(WebhookError::Unreadable("not an object".to_owned()));
    }
    Ok(payload)
}

fn text_field(payload: &Value, name: &str, default: &str) -> Result<String, WebhookError> {
    match payload.get(name) {
        None => Ok(default.to_owned()),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(Value::Null) => Ok(String::new()),
        Some(_) => Err(WebhookError::Unreadable(format!("{name} is not text"))),
    }
}

/// Accepts every event unverified. For development only.
pub struct TrustingVerifier;

impl WebhookVerifier for TrustingVerifier {
    fn verify(&self, body: &[u8], _: &str, _: DateTime<Utc>) -> Result<PaymentEvent, WebhookError> {
        let payload = parse_payload(body)?;
        Ok(PaymentEvent {
            id: text_field(&payload, "id", "evt_mock")?,
            kind: text_field(&payload, "type", "")?,
            payload,
        })
    }
}
