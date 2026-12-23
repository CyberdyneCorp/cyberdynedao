//! Lets an editor clear a user's use, for example to unblock a test account.

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use chrono::Utc;
use cyberdyne_adapters::persistence::quota::PgUsageCounters;
use cyberdyne_application::quota as use_cases;
use cyberdyne_domain::quota::QuotaMeter;
use cyberdyne_domain::text::quoted;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Editor;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/admin/quota/reset", post(reset))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetRequest {
    user_id: Uuid,
    /// All meters when absent.
    meter: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResetResponse {
    user_id: Uuid,
    reset: Vec<&'static str>,
}

fn parse_meter(name: &str) -> Result<QuotaMeter, ApiError> {
    QuotaMeter::parse(name).ok_or_else(|| {
        let valid = QuotaMeter::ALL
            .map(|meter| quoted(meter.as_str()))
            .join(", ");
        ApiError::unprocessable(format!("unknown meter {}; valid: [{valid}]", quoted(name)))
    })
}

async fn reset(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, ResetRequest>,
) -> Result<Json<ResetResponse>, ApiError> {
    let ResetRequest { user_id, meter } = input.body;
    let meter = meter.as_deref().map(parse_meter).transpose()?;
    let work = state.unit_of_work();
    let cleared =
        use_cases::reset(&PgUsageCounters(work.clone()), user_id, meter, Utc::now()).await?;
    work.commit().await?;
    Ok(Json(ResetResponse {
        user_id,
        reset: cleared.into_iter().map(QuotaMeter::as_str).collect(),
    }))
}
