//! Metering for routes that are costly to serve, and the gate for Pro-only features.

use std::fmt;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use cyberdyne_adapters::persistence::quota::PgUsageCounters;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_application::quota as use_cases;
use cyberdyne_domain::auth_identity::{Principal, UserPrincipal};
use cyberdyne_domain::quota::{FreeLimits, QuotaDecision, QuotaError, QuotaMeter, UsageCounters};
use serde_json::json;

use crate::auth::Authenticated;
use crate::{ApiError, AppState};

const METER: HeaderName = HeaderName::from_static("x-quota-meter");
const LIMIT: HeaderName = HeaderName::from_static("x-quota-limit");
const REMAINING: HeaderName = HeaderName::from_static("x-quota-remaining");
const RESET: HeaderName = HeaderName::from_static("x-quota-reset");

/// Runs `work` as one use of `meter`: refuses with 402 (free) or 429 (Pro) at the cap, gives
/// the use back if `work` fails, and describes the quota in the headers if it succeeds.
///
/// Anonymous callers and services are not metered. The quota is checked before the input, so
/// take the input as `Result<Input<…>, ApiError>` and unwrap it inside `work`:
///
/// ```ignore
/// async fn run(
///     State(state): State<AppState>,
///     OptionalUser(user): OptionalUser,
///     input: Result<Input<ByLesson, Nothing, RunRequest>, ApiError>,
/// ) -> Result<Response, ApiError> {
///     metered(&state, user.as_ref(), QuotaMeter::CodeRuns, async {
///         let input = input?;
///         Ok(Json(…))
///     })
///     .await
/// }
/// ```
///
/// When the work outlives the handler, as in a stream, use [`charge`] directly.
pub async fn metered<T: IntoResponse>(
    state: &AppState,
    user: Option<&UserPrincipal>,
    meter: QuotaMeter,
    work: impl Future<Output = Result<T, ApiError>>,
) -> Result<Response, ApiError> {
    let charge = charge(state, user, meter).await?;
    match (work.await, charge) {
        (Ok(answer), Some(charge)) => {
            let mut response = answer.into_response();
            response.headers_mut().extend(charge.headers());
            Ok(response)
        }
        (Ok(answer), None) => Ok(answer.into_response()),
        (Err(error), charge) => {
            if let Some(charge) = charge {
                charge.give_back().await;
            }
            Err(error)
        }
    }
}

/// A use that was counted and committed.
pub struct Charge {
    state: AppState,
    decision: QuotaDecision,
}

/// Counts one use, or answers 402 or 429. `None` when the caller is not metered.
pub async fn charge(
    state: &AppState,
    user: Option<&UserPrincipal>,
    meter: QuotaMeter,
) -> Result<Option<Charge>, ApiError> {
    let Some(user) = user else { return Ok(None) };
    let work = state.unit_of_work();
    let decision = use_cases::charge(
        &PgUsageCounters(work.clone()),
        &free_limits(&state.settings),
        user.user_id,
        meter,
        user.is_pro(),
        Utc::now(),
    )
    .await?;
    work.commit().await?;
    Ok(Some(Charge {
        state: state.clone(),
        decision,
    }))
}

impl Charge {
    pub fn headers(&self) -> HeaderMap {
        let decision = &self.decision;
        let mut headers = HeaderMap::new();
        headers.insert(METER, value(decision.bucket.meter.as_str()));
        headers.insert(RESET, value(decision.reset_at.timestamp()));
        if let Some(limit) = decision.limit {
            headers.insert(LIMIT, value(limit));
            headers.insert(REMAINING, value(decision.remaining.unwrap_or(0)));
        }
        headers
    }

    /// For work that failed. If this fails too the user is out one use, which is only logged.
    pub async fn give_back(self) {
        let work = self.state.unit_of_work();
        let counters = PgUsageCounters(work.clone());
        if let Err(error) = counters.decrement(&self.decision.bucket).await {
            tracing::warn!(%error, "could not give back a metered use");
        } else if let Err(error) = work.commit().await {
            tracing::warn!(%error, "could not give back a metered use");
        }
    }
}

fn free_limits(settings: &Settings) -> FreeLimits {
    FreeLimits {
        tutor_messages: settings.quota_tutor_messages_free_limit,
        code_runs: settings.quota_code_runs_free_limit,
        scans: settings.quota_scans_free_limit,
    }
}

fn value(content: impl fmt::Display) -> HeaderValue {
    // Numbers and meter names are always valid header text.
    HeaderValue::from_str(&content.to_string()).unwrap_or(HeaderValue::from_static(""))
}

impl From<QuotaError> for ApiError {
    fn from(error: QuotaError) -> Self {
        let (meter, is_pro, limit, reset_at) = match error {
            QuotaError::Storage(error) => return error.into(),
            QuotaError::Exceeded {
                meter,
                is_pro,
                limit,
                reset_at,
            } => (meter, is_pro, limit, reset_at),
        };
        let mut headers = HeaderMap::new();
        headers.insert(METER, value(meter.as_str()));
        headers.insert(LIMIT, value(limit));
        headers.insert(REMAINING, value(0));
        headers.insert(RESET, value(reset_at.timestamp()));
        let (status, code) = if is_pro {
            let wait = (reset_at - Utc::now()).num_seconds().max(0);
            headers.insert(header::RETRY_AFTER, value(wait));
            (StatusCode::TOO_MANY_REQUESTS, "fair_use_throttled")
        } else {
            (StatusCode::PAYMENT_REQUIRED, "quota_exceeded")
        };
        Self::WithHeaders {
            status,
            detail: json!({
                "code": code,
                "meter": meter.as_str(),
                "limit": limit,
                "resetAt": reset_at.to_rfc3339(),
            }),
            headers: Box::new(headers),
        }
    }
}

/// Requires a Pro user. Others get 402, which clients answer with the paywall.
pub struct ProUser(pub UserPrincipal);

impl<S: Send + Sync> FromRequestParts<S> for ProUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Authenticated::from_request_parts(parts, state).await?.0 {
            Principal::User(user) if user.is_pro() => Ok(Self(user)),
            Principal::User(_) => Err(ApiError::new(
                StatusCode::PAYMENT_REQUIRED,
                json!({ "code": "pro_required", "feature": "certificate" }),
            )),
            Principal::Service(_) => Err(ApiError::forbidden("user token required")),
        }
    }
}
