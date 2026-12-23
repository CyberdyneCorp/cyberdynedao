//! Token verification and profile lookups against a local stand-in for CyberdyneAuth.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::Utc;
use cyberdyne_adapters::auth::{JwksConfig, JwksVerifier, ProfileClient};
use cyberdyne_domain::auth_identity::{AuthError, AuthPort, Principal, UserProfilePort};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use rsa::RsaPrivateKey;
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};
use uuid::Uuid;

static KEYS: LazyLock<[RsaPrivateKey; 2]> = LazyLock::new(|| {
    std::array::from_fn(|_| RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap())
});

/// The upstream server: a canned answer, and what it was asked.
#[derive(Clone)]
struct Upstream {
    url: String,
    answer: Arc<Mutex<(StatusCode, Value)>>,
    authorizations: Arc<Mutex<Vec<String>>>,
}

impl Upstream {
    async fn start(status: StatusCode, body: Value) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = Self {
            url: format!("http://{}", listener.local_addr().unwrap()),
            answer: Arc::new(Mutex::new((status, body))),
            authorizations: Arc::default(),
        };
        let app = Router::new()
            .route("/.well-known/jwks.json", get(Self::reply))
            .route("/api/v1/users/me", get(Self::reply))
            .with_state(upstream.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        upstream
    }

    async fn reply(State(upstream): State<Self>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
        let sent = headers
            .get("authorization")
            .map_or("", |value| value.to_str().unwrap());
        upstream
            .authorizations
            .lock()
            .unwrap()
            .push(sent.to_owned());
        let (status, body) = upstream.answer.lock().unwrap().clone();
        (status, Json(body))
    }

    fn calls(&self) -> usize {
        self.authorizations.lock().unwrap().len()
    }

    fn verifier(&self, min_refresh: Duration) -> JwksVerifier {
        verifier(&self.url, min_refresh)
    }
}

fn verifier(base_url: &str, min_refresh: Duration) -> JwksVerifier {
    JwksVerifier::new(
        reqwest::Client::new(),
        JwksConfig {
            base_url: base_url.to_owned(),
            jwks_path: "/.well-known/jwks.json".to_owned(),
            accepted_issuers: vec![
                "cyberdyne-auth".to_owned(),
                "https://auth.example".to_owned(),
            ],
            leeway: Duration::from_secs(60),
            min_refresh,
            timeout: Duration::from_secs(5),
            cache_ttl: Duration::from_secs(30),
        },
    )
}

fn jwks(keys: &[(&str, &RsaPrivateKey)]) -> Value {
    let keys: Vec<Value> = keys
        .iter()
        .map(|(kid, key)| {
            json!({
                "kty": "RSA", "use": "sig", "alg": "RS256", "kid": kid,
                "n": URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()),
                "e": URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()),
            })
        })
        .collect();
    json!({ "keys": keys })
}

fn sign(key: &RsaPrivateKey, kid: Option<&str>, overrides: Value) -> String {
    let now = Utc::now().timestamp();
    let mut claims = json!({
        "iss": "cyberdyne-auth", "type": "access", "sub": Uuid::new_v4(),
        "scope": "content:read", "exp": now + 3600, "iat": now,
    });
    for (name, value) in overrides.as_object().unwrap() {
        claims[name] = value.clone();
    }
    let header = Header {
        kid: kid.map(str::to_owned),
        ..Header::new(Algorithm::RS256)
    };
    let der = key.to_pkcs1_der().unwrap();
    encode(&header, &claims, &EncodingKey::from_rsa_der(der.as_bytes())).unwrap()
}

async fn serving_first_key() -> Upstream {
    Upstream::start(StatusCode::OK, jwks(&[("k1", &KEYS[0])])).await
}

fn assert_invalid(result: Result<Principal, AuthError>) {
    assert!(
        matches!(result, Err(AuthError::InvalidToken(_))),
        "{result:?}"
    );
}

#[tokio::test]
async fn valid_tokens_resolve_and_keys_are_cached() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::ZERO);
    let id = Uuid::new_v4();
    let principal = verifier
        .introspect(&sign(&KEYS[0], Some("k1"), json!({ "sub": id })))
        .await;
    assert!(matches!(principal, Ok(Principal::User(user)) if user.user_id == id));

    let issuer = json!({ "iss": "https://auth.example" });
    assert!(
        verifier
            .introspect(&sign(&KEYS[0], Some("k1"), issuer))
            .await
            .is_ok()
    );
    let service = json!({ "type": "service", "sub": "bot", "client_id": "bot" });
    let principal = verifier
        .introspect(&sign(&KEYS[0], Some("k1"), service))
        .await;
    assert!(matches!(principal, Ok(Principal::Service(service)) if service.client_id == "bot"));
    // No key id is unambiguous while there is one key.
    assert!(
        verifier
            .introspect(&sign(&KEYS[0], None, json!({})))
            .await
            .is_ok()
    );
    assert_eq!(upstream.calls(), 1);
}

#[tokio::test]
async fn bad_tokens_are_rejected() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::ZERO);
    let now = Utc::now().timestamp();
    let hs256 = encode(
        &Header::new(Algorithm::HS256),
        &json!({ "sub": "x", "exp": now + 60 }),
        &EncodingKey::from_secret(&[b'x'; 32]),
    )
    .unwrap();
    for token in [
        String::new(),
        "not.a.jwt".to_owned(),
        hs256,
        sign(&KEYS[0], Some("k1"), json!({ "exp": now - 600 })),
        sign(&KEYS[0], Some("k1"), json!({ "iat": now + 600 })),
        sign(&KEYS[0], Some("k1"), json!({ "nbf": now + 600 })),
        sign(&KEYS[0], Some("k1"), json!({ "iss": "evil" })),
        sign(&KEYS[0], Some("k1"), json!({ "iss": null })),
        // Signed by a key other than the published one.
        sign(&KEYS[1], Some("k1"), json!({})),
    ] {
        assert_invalid(verifier.introspect(&token).await);
    }
}

#[tokio::test]
async fn clock_skew_within_the_leeway_is_accepted() {
    let verifier = serving_first_key().await.verifier(Duration::ZERO);
    let now = Utc::now().timestamp();
    for claims in [json!({ "exp": now - 30 }), json!({ "iat": now + 30 })] {
        assert!(
            verifier
                .introspect(&sign(&KEYS[0], Some("k1"), claims))
                .await
                .is_ok()
        );
    }
}

#[tokio::test]
async fn an_unknown_key_id_refreshes_the_keys() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::ZERO);
    verifier
        .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
        .await
        .unwrap();
    *upstream.answer.lock().unwrap() = (StatusCode::OK, jwks(&[("k2", &KEYS[1])]));
    assert!(
        verifier
            .introspect(&sign(&KEYS[1], Some("k2"), json!({})))
            .await
            .is_ok()
    );
    assert_eq!(upstream.calls(), 2);
}

#[tokio::test]
async fn refreshes_are_rate_limited() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::from_secs(999));
    verifier
        .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
        .await
        .unwrap();
    assert_invalid(
        verifier
            .introspect(&sign(&KEYS[0], Some("other"), json!({})))
            .await,
    );
    assert_eq!(upstream.calls(), 1);
}

#[tokio::test]
async fn cached_keys_survive_an_outage() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::ZERO);
    verifier
        .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
        .await
        .unwrap();
    *upstream.answer.lock().unwrap() = (StatusCode::BAD_GATEWAY, json!({}));
    assert_invalid(
        verifier
            .introspect(&sign(&KEYS[0], Some("other"), json!({})))
            .await,
    );
    assert!(
        verifier
            .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn without_any_key_an_outage_is_unavailable_but_never_fails_prewarm() {
    let failing = Upstream::start(StatusCode::SERVICE_UNAVAILABLE, json!({})).await;
    for base_url in [failing.url.as_str(), "http://127.0.0.1:1"] {
        let verifier = verifier(base_url, Duration::ZERO);
        verifier.prewarm().await;
        let result = verifier
            .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
            .await;
        assert!(
            matches!(result, Err(AuthError::Unavailable(_))),
            "{result:?}"
        );
    }
}

#[tokio::test]
async fn prewarm_saves_the_first_request_a_fetch() {
    let upstream = serving_first_key().await;
    let verifier = upstream.verifier(Duration::ZERO);
    verifier.prewarm().await;
    verifier
        .introspect(&sign(&KEYS[0], Some("k1"), json!({})))
        .await
        .unwrap();
    assert_eq!(upstream.calls(), 1);
}

fn profiles(upstream: &Upstream, ttl: Duration) -> ProfileClient {
    ProfileClient::new(
        reqwest::Client::new(),
        &upstream.url,
        ttl,
        Duration::from_secs(5),
    )
}

#[tokio::test]
async fn profiles_are_fetched_as_the_caller_and_cached() {
    let body = json!({ "id": Uuid::new_v4(), "email": "a@b.c" });
    let upstream = Upstream::start(StatusCode::OK, body).await;
    let client = profiles(&upstream, Duration::from_secs(60));
    assert_eq!(client.get_profile("").await, None);
    for _ in 0..2 {
        let profile = client.get_profile("tok").await.unwrap();
        assert_eq!(profile.email.as_deref(), Some("a@b.c"));
    }
    assert_eq!(*upstream.authorizations.lock().unwrap(), ["Bearer tok"]);
}

#[tokio::test]
async fn profile_failures_resolve_to_none() {
    let upstream = Upstream::start(StatusCode::UNAUTHORIZED, json!({ "detail": "nope" })).await;
    assert_eq!(
        profiles(&upstream, Duration::ZERO).get_profile("tok").await,
        None
    );
    *upstream.answer.lock().unwrap() = (StatusCode::OK, json!(["not", "a", "profile"]));
    assert_eq!(
        profiles(&upstream, Duration::ZERO).get_profile("tok").await,
        None
    );
    let gone = Upstream {
        url: "http://127.0.0.1:1".to_owned(),
        ..upstream
    };
    assert_eq!(
        profiles(&gone, Duration::ZERO).get_profile("tok").await,
        None
    );
}
