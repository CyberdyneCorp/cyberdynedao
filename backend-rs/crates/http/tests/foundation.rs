//! Caller resolution, guards, conditional requests, CORS and probes, through real routers.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{HeaderMap, Request, Response, StatusCode, header};
use axum::routing::get;
use axum::{Json, Router, middleware};
use cyberdyne_adapters::database;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_domain::auth_identity::{
    AuthError, AuthPort, Principal, ServicePrincipal, UserPrincipal, UserProfile, UserProfilePort,
};
use cyberdyne_http::auth::{Authenticated, Editor, OptionalUser, resolve_principal};
use cyberdyne_http::{AppState, http_cache, router};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

/// Resolves tokens by name, and counts calls.
#[derive(Default)]
struct FakeAuth(AtomicUsize);

fn user(scopes: &[&str], is_admin: bool) -> Principal {
    Principal::User(UserPrincipal {
        user_id: Uuid::nil(),
        username: None,
        scopes: scopes.iter().map(|scope| (*scope).to_owned()).collect(),
        audience: None,
        expires_at: chrono::Utc::now(),
        is_admin,
        entitlements: Default::default(),
    })
}

#[async_trait]
impl AuthPort for FakeAuth {
    async fn introspect(&self, token: &str) -> Result<Principal, AuthError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        match token {
            "user" | "profile-admin" => Ok(user(&[], false)),
            "editor" => Ok(user(&["editor"], false)),
            "admin" => Ok(user(&[], true)),
            "service" => Ok(Principal::Service(ServicePrincipal {
                client_id: "bot".to_owned(),
                scopes: ["editor".to_owned()].into(),
                audience: None,
                expires_at: chrono::Utc::now(),
            })),
            "outage" => Err(AuthError::Unavailable("down".to_owned())),
            _ => Err(AuthError::InvalidToken("bad".to_owned())),
        }
    }
}

#[derive(Default)]
struct FakeProfiles(AtomicUsize);

#[async_trait]
impl UserProfilePort for FakeProfiles {
    async fn get_profile(&self, token: &str) -> Option<UserProfile> {
        self.0.fetch_add(1, Ordering::SeqCst);
        (token == "profile-admin").then(|| UserProfile {
            user_id: Uuid::nil(),
            email: None,
            wallet_address: None,
            organization_id: None,
            is_email_verified: false,
            is_admin: true,
        })
    }
}

struct Harness {
    app: Router,
    auth: Arc<FakeAuth>,
    profiles: Arc<FakeProfiles>,
}

fn state(auth: Arc<FakeAuth>, profiles: Arc<FakeProfiles>) -> AppState {
    let settings = Settings::from_vars([(
        "DATABASE_URL".to_owned(),
        "postgresql://x@127.0.0.1:1/x".to_owned(),
    )])
    .unwrap();
    let pool = database::connect_lazy(&settings).unwrap();
    AppState {
        auth,
        profiles,
        ..cyberdyne_testkit::state(settings, pool)
    }
}

fn harness() -> Harness {
    let (auth, profiles) = (Arc::<FakeAuth>::default(), Arc::<FakeProfiles>::default());
    let state = state(auth.clone(), profiles.clone());
    let app = Router::new()
        .route("/guarded", get(|_: Authenticated| async { "ok" }))
        .route("/edit", get(|_: Editor| async { "ok" }))
        .route(
            "/public",
            get(|OptionalUser(user): OptionalUser| async move { Json(user.is_some()) }),
        )
        .route(
            "/list",
            get(|headers: HeaderMap| async move {
                http_cache::conditional_json(&headers, &[json!({ "slug": "a" })])
            }),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            resolve_principal,
        ))
        .with_state(state);
    Harness {
        app,
        auth,
        profiles,
    }
}

async fn send(app: &Router, path: &str, headers: &[(&str, &str)]) -> Response<Body> {
    let mut request = Request::builder().uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn body(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

async fn status_as(app: &Router, path: &str, token: &str) -> StatusCode {
    send(app, path, &[("authorization", &format!("Bearer {token}"))])
        .await
        .status()
}

#[tokio::test]
async fn a_valid_token_passes_from_the_header_or_the_cookie() {
    let app = harness().app;
    assert_eq!(status_as(&app, "/guarded", "user").await, StatusCode::OK);
    let cookie = [("cookie", "theme=dark; access_token=user")];
    assert_eq!(
        send(&app, "/guarded", &cookie).await.status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_missing_token_is_401_without_asking_upstream() {
    let Harness { app, auth, .. } = harness();
    let response = send(&app, "/guarded", &[]).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body(response).await,
        json!({ "detail": "authentication required" })
    );
    for scheme in ["Basic dXNlcjpwYXNz", "user", "bearer user", "Bearer "] {
        let response = send(&app, "/guarded", &[("authorization", scheme)]).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{scheme}");
    }
    assert_eq!(auth.0.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_invalid_token_only_blocks_guarded_routes() {
    let app = harness().app;
    assert_eq!(
        status_as(&app, "/guarded", "stale").await,
        StatusCode::UNAUTHORIZED
    );
    let public = send(&app, "/public", &[("authorization", "Bearer stale")]).await;
    assert_eq!(public.status(), StatusCode::OK);
    assert_eq!(body(public).await, json!(false));
}

#[tokio::test]
async fn an_auth_outage_is_503_even_on_public_routes() {
    let response = send(
        &harness().app,
        "/public",
        &[("authorization", "Bearer outage")],
    )
    .await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body(response).await,
        json!({ "detail": "auth service unavailable" })
    );
}

#[tokio::test]
async fn editors_and_admins_may_author() {
    let Harness { app, profiles, .. } = harness();
    assert_eq!(status_as(&app, "/edit", "editor").await, StatusCode::OK);
    assert_eq!(status_as(&app, "/edit", "admin").await, StatusCode::OK);
    assert_eq!(profiles.0.load(Ordering::SeqCst), 0, "the token was enough");
    assert_eq!(
        status_as(&app, "/edit", "profile-admin").await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn others_may_not_author() {
    let app = harness().app;
    assert_eq!(
        status_as(&app, "/edit", "user").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status_as(&app, "/edit", "service").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(&app, "/edit", &[]).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn lists_revalidate_with_their_etag() {
    let app = harness().app;
    let first = send(&app, "/list", &[]).await;
    let etag = first.headers()[header::ETAG].to_str().unwrap().to_owned();
    assert_eq!(
        first.headers()[header::CACHE_CONTROL],
        "private, max-age=60"
    );
    assert_eq!(first.headers()[header::VARY], "Accept-Language");
    assert_eq!(body(first).await, json!([{ "slug": "a" }]));

    let unchanged = send(&app, "/list", &[("if-none-match", &etag)]).await;
    assert_eq!(unchanged.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(unchanged.headers()[header::ETAG], etag.as_str());
    assert!(
        unchanged
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty()
    );
    let stale = send(&app, "/list", &[("if-none-match", "\"old\"")]).await;
    assert_eq!(stale.status(), StatusCode::OK);
}

fn service() -> Router {
    router(state(Arc::default(), Arc::default()))
}

#[tokio::test]
async fn preflights_allow_every_api_method() {
    for method in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
        let request = Request::options("/api/v1/courses")
            .header("origin", "http://localhost:5173")
            .header("access-control-request-method", method)
            .header(
                "access-control-request-headers",
                "authorization,content-type",
            )
            .body(Body::empty())
            .unwrap();
        let response = service().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let allowed = |name| response.headers()[name].to_str().unwrap();
        assert_eq!(
            allowed(header::ACCESS_CONTROL_ALLOW_ORIGIN),
            "http://localhost:5173"
        );
        assert_eq!(allowed(header::ACCESS_CONTROL_ALLOW_CREDENTIALS), "true");
        assert!(allowed(header::ACCESS_CONTROL_ALLOW_METHODS).contains(method));
    }
}

#[tokio::test]
async fn other_origins_get_no_cors_grant() {
    let response = send(
        &service(),
        "/healthz",
        &[("origin", "https://evil.example")],
    )
    .await;
    assert!(
        !response
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}

#[tokio::test]
async fn liveness_needs_no_database_but_readiness_does() {
    let live = send(&service(), "/healthz", &[]).await;
    assert_eq!(live.status(), StatusCode::OK);
    assert_eq!(
        body(live).await,
        json!({ "status": "ok", "version": "0.1.0" })
    );
    let started = std::time::Instant::now();
    let ready = send(&service(), "/readyz", &[]).await;
    assert!(
        started.elapsed().as_secs() < 10,
        "probes give up after that"
    );
    assert_eq!(ready.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body(ready).await,
        json!({ "status": "degraded:db", "version": "0.1.0" })
    );
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn readiness_with_a_database() {
    cyberdyne_testkit::with_service(|client, _| async move {
        let ready = client.get("/readyz").await;
        assert_eq!(ready.status, StatusCode::OK);
        assert_eq!(
            ready.json(),
            json!({ "status": "ready", "version": "0.1.0" })
        );
    })
    .await;
}

/// Swagger shows padlocks and its "Authorize" button only for what the schema declares.
#[tokio::test]
async fn the_schema_declares_which_operations_need_a_token() {
    let schema = body(send(&service(), "/openapi.json", &[]).await).await;
    assert_eq!(
        schema["components"]["securitySchemes"]["HTTPBearer"],
        json!({ "type": "http", "scheme": "bearer" })
    );
    let bearer = json!([{ "HTTPBearer": [] }]);
    let paths = schema["paths"].as_object().unwrap();
    assert_eq!(
        paths["/api/v1/marketplace/checkout"]["post"]["security"],
        bearer
    );
    for open in ["/healthz", "/readyz"] {
        assert!(paths[open]["get"].get("security").is_none(), "{open}");
    }
    let declared = paths.values().filter_map(Value::as_object).flatten();
    for security in declared.filter_map(|(_, operation)| operation.get("security")) {
        assert_eq!(*security, bearer);
    }
}

#[tokio::test]
async fn unknown_routes_and_methods_answer_in_json() {
    let missing = send(&service(), "/nope", &[]).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert_eq!(body(missing).await, json!({ "detail": "Not Found" }));
    let request = Request::delete("/healthz").body(Body::empty()).unwrap();
    let wrong = service().oneshot(request).await.unwrap();
    assert_eq!(wrong.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body(wrong).await, json!({ "detail": "Method Not Allowed" }));
}
