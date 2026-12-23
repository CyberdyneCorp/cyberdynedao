//! Runs the whole service in a test, over a PostgreSQL database of its own.
//!
//! Needs `TEST_DATABASE_URL`, whose user may create databases. Mark such tests
//! `#[ignore = "needs TEST_DATABASE_URL"]` and run them with `--include-ignored`.
#![allow(
    clippy::unwrap_used,
    reason = "test support: a failure should stop the test"
)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use axum::response::Response;
use cyberdyne_adapters::access::StaticAccessReader;
use cyberdyne_adapters::certificates::HmacSigner;
use cyberdyne_adapters::code_execution::{MatlabClient, PythonClient};
use cyberdyne_adapters::documents::Documents;
use cyberdyne_adapters::llm::offline::{OfflineChat, OfflineEmbeddings, OfflineVision};
use cyberdyne_adapters::persistence::toolbox::PgCatalog;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_adapters::youtube::YouTubeClient;
use cyberdyne_adapters::{chain, database, stripe, web};
use cyberdyne_application::course_finder::CatalogIndex;
use cyberdyne_application::recommendations::RecommendationsCache;
use cyberdyne_domain::auth_identity::{
    AuthError, AuthPort, Principal, ServicePrincipal, UserPrincipal, UserProfile, UserProfilePort,
};
use cyberdyne_domain::leads::{Ask, Captcha, CaptchaError};
use cyberdyne_domain::meetings::{MeetingDetail, MeetingSummary, Meetings, MeetingsError};
use cyberdyne_domain::notifications::{
    AskNotifier, LicenseDelivery, LicenseNotifier, UndeliveredLicense,
};
use cyberdyne_domain::storage::StorageError;
use cyberdyne_domain::uploads::{FileStorage, UploadError};
use cyberdyne_http::AppState;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgConnectOptions;
use tower::ServiceExt;
use uuid::Uuid;

/// Tokens name the caller: `editor:<uuid>`, `admin:<uuid>`, `user:<uuid>`, `pro:<uuid>` or
/// `service:<id>`.
struct TokenNames;

fn principal(token: &str) -> Option<Principal> {
    let (role, id) = token.split_once(':')?;
    let expires_at = chrono::DateTime::from_timestamp(32_472_144_000, 0)?;
    let one = |wanted: &str, value: &str| -> std::collections::BTreeSet<String> {
        (role == wanted)
            .then(|| value.to_owned())
            .into_iter()
            .collect()
    };
    match role {
        "service" => Some(Principal::Service(ServicePrincipal {
            client_id: id.to_owned(),
            scopes: Default::default(),
            audience: None,
            expires_at,
        })),
        "editor" | "admin" | "user" | "pro" => Some(Principal::User(UserPrincipal {
            user_id: Uuid::parse_str(id).ok()?,
            username: Some(role.to_owned()),
            scopes: one("editor", "editor"),
            audience: None,
            expires_at,
            is_admin: role == "admin",
            entitlements: one("pro", "pro"),
        })),
        _ => None,
    }
}

#[async_trait]
impl AuthPort for TokenNames {
    async fn introspect(&self, token: &str) -> Result<Principal, AuthError> {
        principal(token).ok_or_else(|| AuthError::InvalidToken("unknown test token".to_owned()))
    }
}

#[async_trait]
impl UserProfilePort for TokenNames {
    async fn get_profile(&self, _: &str) -> Option<UserProfile> {
        None
    }
}

/// Stands in for outside services: accepts everything, sends nothing and knows nothing.
struct Offline;

#[async_trait]
impl Captcha for Offline {
    async fn verify(&self, _: &str, _: Option<&str>) -> Result<(), CaptchaError> {
        Ok(())
    }
}

#[async_trait]
impl AskNotifier for Offline {
    async fn ask_received(&self, _: &Ask) {}
}

#[async_trait]
impl LicenseNotifier for Offline {
    async fn license_issued(&self, _: &LicenseDelivery) -> Result<(), UndeliveredLicense> {
        Ok(())
    }
}

#[async_trait]
impl Meetings for Offline {
    async fn ask(&self, _: &str, _: Option<&str>) -> Result<String, MeetingsError> {
        Ok(String::new())
    }

    async fn list(&self, _: Option<&str>) -> Result<Vec<MeetingSummary>, MeetingsError> {
        Ok(Vec::new())
    }

    async fn get(&self, _: &str, _: Option<&str>) -> Result<Option<MeetingDetail>, MeetingsError> {
        Ok(None)
    }
}

/// Nothing listens here, so that a test which forgets a fake fails instead of going online.
const NOWHERE: &str = "http://127.0.0.1:9";

/// Everything the service needs, with outside services replaced by harmless fakes.
pub fn state(settings: Settings, pool: PgPool) -> AppState {
    let http = web::client(Duration::from_secs(5)).unwrap();
    AppState {
        // Samples and mocks, which reach nothing outside.
        access: Arc::new(StaticAccessReader::default()),
        chain: chain::reader(&settings).unwrap(),
        checkout: Arc::new(stripe::MockCheckout),
        webhooks: stripe::webhook_verifier(&settings),
        settings: Arc::new(settings),
        catalog_index: Arc::new(CatalogIndex::new(
            Arc::new(PgCatalog(pool.clone())),
            Arc::new(OfflineEmbeddings),
        )),
        pool,
        auth: Arc::new(TokenNames),
        profiles: Arc::new(TokenNames),
        captcha: Arc::new(Offline),
        ask_notifier: Arc::new(Offline),
        license_notifier: Arc::new(Offline),
        meetings: Arc::new(Offline),
        certificate_signer: Arc::new(HmacSigner::ephemeral().unwrap()),
        chat_model: Arc::new(OfflineChat),
        recommendations: Arc::new(RecommendationsCache::new(Duration::from_secs(3600))),
        storage: Arc::new(MemoryStorage::default()),
        vision_model: Arc::new(OfflineVision),
        text_extractor: Arc::new(Documents),
        document_renderer: Arc::new(Documents),
        matlab: Arc::new(MatlabClient::new(http.clone(), NOWHERE)),
        python: Arc::new(PythonClient::new(http.clone(), NOWHERE)),
        web_search: None,
        youtube: Arc::new(YouTubeClient::new(http, NOWHERE)),
    }
}

/// Uploaded files, by relative path.
#[derive(Default)]
pub struct MemoryStorage(pub Mutex<HashMap<String, Vec<u8>>>);

#[async_trait]
impl FileStorage for MemoryStorage {
    async fn save(&self, relative_path: &str, data: Vec<u8>) -> Result<(), StorageError> {
        let mut files = self.0.lock().unwrap();
        files.insert(relative_path.to_owned(), data);
        Ok(())
    }

    async fn read(&self, relative_path: &str) -> Result<Vec<u8>, UploadError> {
        let files = self.0.lock().unwrap();
        files
            .get(relative_path)
            .cloned()
            .ok_or(UploadError::NotFound)
    }
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub bytes: Vec<u8>,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes)
            .unwrap_or_else(|_| panic!("not JSON: {}", String::from_utf8_lossy(&self.bytes)))
    }
}

/// The service as seen by one caller.
#[derive(Clone)]
pub struct Client {
    app: Router,
    token: Option<String>,
}

impl Client {
    pub fn with_token(&self, token: impl Into<String>) -> Self {
        Self {
            app: self.app.clone(),
            token: Some(token.into()),
        }
    }

    pub fn editor(&self) -> Self {
        self.with_token(format!("editor:{}", Uuid::from_u128(1)))
    }

    /// The answer as it comes, for bodies that are streamed.
    pub async fn open(&self, mut request: Request<Body>) -> Response {
        if let Some(token) = &self.token {
            let value = format!("Bearer {token}").parse().unwrap();
            request.headers_mut().insert("authorization", value);
        }
        self.app.clone().oneshot(request).await.unwrap()
    }

    pub async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.open(request).await;
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes().to_vec();
        Reply {
            status: parts.status,
            headers: parts.headers,
            bytes,
        }
    }

    pub async fn get(&self, path: &str) -> Reply {
        self.send(Request::get(path).body(Body::empty()).unwrap())
            .await
    }

    pub async fn delete(&self, path: &str) -> Reply {
        self.send(Request::delete(path).body(Body::empty()).unwrap())
            .await
    }

    pub async fn post(&self, path: &str, body: Value) -> Reply {
        self.send_json("POST", path, body).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Reply {
        self.send_json("PUT", path, body).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> Reply {
        self.send_json("PATCH", path, body).await
    }

    async fn send_json(&self, method: &str, path: &str, body: Value) -> Reply {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }
}

/// Starts the service for an anonymous client. The database is dropped when the test passes.
pub async fn with_service<F: Future<Output = ()>>(test: impl FnOnce(Client, PgPool) -> F) {
    with_state(|_| {}, test).await;
}

/// Like [`with_service`], after `change` has replaced settings or adapters.
pub async fn with_state<F: Future<Output = ()>>(
    change: impl FnOnce(&mut AppState),
    test: impl FnOnce(Client, PgPool) -> F,
) {
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
    let server: PgConnectOptions = url.parse().unwrap();
    let admin = PgPool::connect_with(server.clone()).await.unwrap();
    let name = format!("test_{}", Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
    let pool = PgPool::connect_with(server.database(&name)).await.unwrap();
    database::migrate(&pool).await.unwrap();

    let mut state = state(Settings::from_vars([]).unwrap(), pool.clone());
    change(&mut state);
    test(
        Client {
            app: cyberdyne_http::router(state),
            token: None,
        },
        pool.clone(),
    )
    .await;

    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .execute(&admin)
        .await
        .unwrap();
}
