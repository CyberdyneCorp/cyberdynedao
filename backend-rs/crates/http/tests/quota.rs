#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::response::Response;
use axum::routing::post;
use axum::{Router, middleware};
use chrono::Utc;
use cyberdyne_domain::quota::{QuotaMeter, UsageBucket};
use cyberdyne_http::auth::{OptionalUser, resolve_principal};
use cyberdyne_http::quota::{ProUser, metered};
use cyberdyne_http::{ApiError, AppState};
use cyberdyne_testkit::{Reply, with_service, with_state};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;
use uuid::Uuid;

const RESET: &str = "/api/v1/admin/quota/reset";
const USER: Uuid = Uuid::from_u128(5);

async fn set_usage(pool: &PgPool, meter: QuotaMeter, count: i32) {
    let bucket = UsageBucket::at(USER, meter, Utc::now());
    sqlx::query(
        "INSERT INTO usage_counters (id, user_id, meter, period_key, count)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (user_id, meter, period_key) DO UPDATE SET count = excluded.count",
    )
    .bind(Uuid::new_v4())
    .bind(USER)
    .bind(meter.as_str())
    .bind(bucket.period_key)
    .bind(count)
    .execute(pool)
    .await
    .unwrap();
}

async fn usage(pool: &PgPool, meter: QuotaMeter) -> i32 {
    let bucket = UsageBucket::at(USER, meter, Utc::now());
    sqlx::query_scalar(
        "SELECT coalesce(sum(count), 0)::int FROM usage_counters
         WHERE user_id = $1 AND meter = $2 AND period_key = $3",
    )
    .bind(USER)
    .bind(meter.as_str())
    .bind(bucket.period_key)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_editor_resets_one_meter() {
    with_service(|client, pool| async move {
        set_usage(&pool, QuotaMeter::TutorMessages, 10).await;
        set_usage(&pool, QuotaMeter::Scans, 1).await;
        let body = json!({ "userId": USER, "meter": "tutor_messages" });
        let reply = client.editor().post(RESET, body).await;
        assert_eq!(reply.status, StatusCode::OK);
        let expected = json!({ "userId": USER, "reset": ["tutor_messages"] });
        assert_eq!(reply.json(), expected);
        assert_eq!(usage(&pool, QuotaMeter::TutorMessages).await, 0);
        assert_eq!(usage(&pool, QuotaMeter::Scans).await, 1);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_editor_resets_every_used_meter() {
    with_service(|client, pool| async move {
        set_usage(&pool, QuotaMeter::TutorMessages, 3).await;
        set_usage(&pool, QuotaMeter::Scans, 2).await;
        let body = json!({ "userId": USER });
        let reply = client.editor().post(RESET, body.clone()).await;
        assert_eq!(reply.json()["reset"], json!(["tutor_messages", "scans"]));
        assert_eq!(usage(&pool, QuotaMeter::Scans).await, 0);
        let again = client.editor().post(RESET, body).await;
        assert_eq!(again.status, StatusCode::OK);
        assert_eq!(again.json()["reset"], json!([]));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn resetting_needs_an_editor_and_a_known_meter() {
    with_service(|client, _| async move {
        let body = json!({ "userId": USER, "meter": "bogus" });
        let anonymous = client.post(RESET, body.clone()).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        let user = client.with_token(format!("user:{USER}"));
        let refused = user.post(RESET, body.clone()).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
        let unknown = client.editor().post(RESET, body).await;
        assert_eq!(unknown.status, StatusCode::UNPROCESSABLE_ENTITY);
        let detail = "unknown meter 'bogus'; valid: ['tutor_messages', 'code_runs', 'scans']";
        assert_eq!(unknown.json(), json!({ "detail": detail }));
    })
    .await;
}

/// A metered route, whose work fails when asked to, and a Pro-only one.
struct Metered(Router);

async fn work(
    State(state): State<AppState>,
    OptionalUser(user): OptionalUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let meter = QuotaMeter::parse(&query["meter"]).unwrap();
    metered(&state, user.as_ref(), meter, async {
        if query.contains_key("fail") {
            return Err(ApiError::conflict("failed"));
        }
        Ok("done")
    })
    .await
}

impl Metered {
    fn new(state: AppState) -> Self {
        let resolve = middleware::from_fn_with_state(state.clone(), resolve_principal);
        let routes = Router::new()
            .route("/work", post(work))
            .route("/pro", post(|_: ProUser| async { "pro" }));
        Self(routes.layer(resolve).with_state(state))
    }

    async fn post(&self, path: &str, token: Option<String>) -> Reply {
        let mut request = Request::post(path);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let request = request.body(Body::empty()).unwrap();
        let (parts, body) = self.0.clone().oneshot(request).await.unwrap().into_parts();
        Reply {
            status: parts.status,
            headers: parts.headers,
            bytes: body.collect().await.unwrap().to_bytes().to_vec(),
        }
    }
}

async fn with_metered<F: Future<Output = ()>>(
    change: impl FnOnce(&mut AppState),
    test: impl FnOnce(Metered, PgPool) -> F,
) {
    let kept = Arc::new(Mutex::new(None));
    let keep = kept.clone();
    let change = |state: &mut AppState| {
        change(state);
        *keep.lock().unwrap() = Some(state.clone());
    };
    with_state(change, |_, pool| async move {
        let state = kept.lock().unwrap().take().unwrap();
        test(Metered::new(state), pool).await;
    })
    .await;
}

fn free() -> Option<String> {
    Some(format!("user:{USER}"))
}

fn pro() -> Option<String> {
    Some(format!("pro:{USER}"))
}

fn quota(headers: &HeaderMap) -> [Option<&str>; 3] {
    ["x-quota-meter", "x-quota-limit", "x-quota-remaining"]
        .map(|name| headers.get(name).map(|value| value.to_str().unwrap()))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn free_users_get_402_after_the_cap() {
    with_metered(
        |_| {},
        |app, pool| async move {
            for remaining in (0..10).rev() {
                let reply = app.post("/work?meter=tutor_messages", free()).await;
                assert_eq!(reply.status, StatusCode::OK);
                let expected = [
                    Some("tutor_messages"),
                    Some("10"),
                    Some(&*remaining.to_string()),
                ];
                assert_eq!(quota(&reply.headers), expected);
            }
            let reply = app.post("/work?meter=tutor_messages", free()).await;
            assert_eq!(reply.status, StatusCode::PAYMENT_REQUIRED);
            let expected = [Some("tutor_messages"), Some("10"), Some("0")];
            assert_eq!(quota(&reply.headers), expected);
            assert!(!reply.headers.contains_key("retry-after"));
            let now = Utc::now();
            let reset = QuotaMeter::TutorMessages.policy().period.reset_at(now);
            assert_eq!(
                reply.headers["x-quota-reset"],
                reset.timestamp().to_string()
            );
            let detail = json!({
                "code": "quota_exceeded", "meter": "tutor_messages", "limit": 10,
                "resetAt": reset.format("%Y-%m-%dT00:00:00+00:00").to_string(),
            });
            assert_eq!(reply.json(), json!({ "detail": detail }));
            assert_eq!(usage(&pool, QuotaMeter::TutorMessages).await, 10);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn free_code_runs_stop_at_the_daily_cap() {
    with_metered(
        |_| {},
        |app, pool| async move {
            set_usage(&pool, QuotaMeter::CodeRuns, 19).await;
            let last = app.post("/work?meter=code_runs", free()).await;
            assert_eq!(last.status, StatusCode::OK);
            let blocked = app.post("/work?meter=code_runs", free()).await;
            assert_eq!(blocked.status, StatusCode::PAYMENT_REQUIRED);
            assert_eq!(blocked.json()["detail"]["code"], "quota_exceeded");
            // Pro has no cap here, so there is no limit to report.
            let pro = app.post("/work?meter=code_runs", pro()).await;
            assert_eq!(pro.status, StatusCode::OK);
            assert_eq!(quota(&pro.headers), [Some("code_runs"), None, None]);
            assert!(pro.headers.contains_key("x-quota-reset"));
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pro_users_pass_the_free_cap_and_get_429_at_fair_use() {
    with_metered(
        |_| {},
        |app, pool| async move {
            set_usage(&pool, QuotaMeter::TutorMessages, 499).await;
            let last = app.post("/work?meter=tutor_messages", pro()).await;
            assert_eq!(last.status, StatusCode::OK);
            let expected = [Some("tutor_messages"), Some("500"), Some("0")];
            assert_eq!(quota(&last.headers), expected);
            let blocked = app.post("/work?meter=tutor_messages", pro()).await;
            assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
            assert_eq!(blocked.json()["detail"]["code"], "fair_use_throttled");
            let wait: i64 = blocked.headers["retry-after"]
                .to_str()
                .unwrap()
                .parse()
                .unwrap();
            assert!((0..=31 * 24 * 3600).contains(&wait));
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn failed_work_is_not_charged() {
    with_metered(
        |_| {},
        |app, pool| async move {
            let failed = app.post("/work?meter=scans&fail=1", free()).await;
            assert_eq!(failed.status, StatusCode::CONFLICT);
            assert_eq!(quota(&failed.headers), [None; 3]);
            assert_eq!(usage(&pool, QuotaMeter::Scans).await, 0);
            app.post("/work?meter=scans", free()).await;
            app.post("/work?meter=scans&fail=1", free()).await;
            assert_eq!(usage(&pool, QuotaMeter::Scans).await, 1);
        },
    )
    .await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs TEST_DATABASE_URL"]
async fn parallel_requests_cannot_pass_the_cap_together() {
    with_metered(
        |_| {},
        |app, pool| async move {
            let app = Arc::new(app);
            let sent: Vec<_> = (0..12)
                .map(|_| {
                    let app = app.clone();
                    tokio::spawn(async move { app.post("/work?meter=scans", free()).await.status })
                })
                .collect();
            let mut allowed = 0;
            for status in sent {
                allowed += i32::from(status.await.unwrap() == StatusCode::OK);
            }
            assert_eq!(allowed, 5);
            assert_eq!(usage(&pool, QuotaMeter::Scans).await, 5);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn configured_free_caps_apply_even_when_zero() {
    let change = |state: &mut AppState| {
        let settings = Arc::make_mut(&mut state.settings);
        settings.quota_scans_free_limit = Some(0);
        settings.quota_code_runs_free_limit = Some(1);
    };
    with_metered(change, |app, _| async move {
        let status = async |meter: &str| {
            let path = format!("/work?meter={meter}");
            app.post(&path, free()).await.status
        };
        assert_eq!(status("scans").await, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(status("code_runs").await, StatusCode::OK);
        assert_eq!(status("code_runs").await, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(status("tutor_messages").await, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn anonymous_callers_and_services_are_not_metered() {
    with_metered(
        |_| {},
        |app, pool| async move {
            for token in [None, Some("service:bot".to_owned())] {
                let reply = app.post("/work?meter=scans", token).await;
                assert_eq!(reply.status, StatusCode::OK);
                assert_eq!(quota(&reply.headers), [None; 3]);
            }
            let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM usage_counters")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(rows, 0);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn pro_only_features_show_others_the_paywall() {
    with_metered(
        |_| {},
        |app, _| async move {
            assert_eq!(app.post("/pro", pro()).await.status, StatusCode::OK);
            let refused = app.post("/pro", free()).await;
            assert_eq!(refused.status, StatusCode::PAYMENT_REQUIRED);
            let detail: Value = json!({ "code": "pro_required", "feature": "certificate" });
            assert_eq!(refused.json(), json!({ "detail": detail }));
            let service = app.post("/pro", Some("service:bot".to_owned())).await;
            assert_eq!(service.status, StatusCode::FORBIDDEN);
            let anonymous = app.post("/pro", None).await;
            assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        },
    )
    .await;
}
