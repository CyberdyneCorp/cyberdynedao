//! What a learner did, and the streaks and counts it adds up to.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, SubsecRound, Utc};
use cyberdyne_adapters::persistence::activity::PgActivityRepository;
use cyberdyne_application::activity as use_cases;
use cyberdyne_domain::activity::{ActivityEvent, ActivityKind, ActivityRepository, LearnerStats};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/me/activity", post(record))
        .route("/api/v1/me/stats", get(stats))
}

#[derive(Deserialize)]
struct RecordRequest {
    kind: ActivityKind,
    r#ref: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Clock {
    #[serde(default)]
    tz_offset_minutes: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EventResponse {
    id: Uuid,
    kind: ActivityKind,
    r#ref: Option<String>,
    #[serde(with = "wire::timestamp")]
    occurred_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatsResponse {
    current_streak_days: usize,
    longest_streak_days: usize,
    last_active_on: Option<NaiveDate>,
    code_runs_count: usize,
    simulations_run: usize,
    concepts_mastered: usize,
}

impl From<LearnerStats> for StatsResponse {
    fn from(stats: LearnerStats) -> Self {
        Self {
            current_streak_days: stats.streaks.current,
            longest_streak_days: stats.streaks.longest,
            last_active_on: stats.last_active_on,
            code_runs_count: stats.code_runs,
            simulations_run: stats.simulation_runs,
            concepts_mastered: stats.concepts_mastered,
        }
    }
}

async fn record(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, RecordRequest>,
) -> Result<(StatusCode, Json<EventResponse>), ApiError> {
    let user = caller.into_user()?;
    let now = Utc::now().trunc_subsecs(6);
    let event = ActivityEvent::new(user.user_id, input.body.kind, input.body.r#ref, now);
    let work = state.unit_of_work();
    PgActivityRepository(work.clone()).record(&event).await?;
    work.commit().await?;
    let response = EventResponse {
        id: event.id,
        kind: event.kind,
        r#ref: event.reference,
        occurred_at: event.occurred_at,
    };
    Ok((StatusCode::CREATED, Json(response)))
}

async fn stats(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Clock>,
) -> Result<Json<StatsResponse>, ApiError> {
    let user = caller.into_user()?;
    let repository = PgActivityRepository(state.unit_of_work());
    let offset = input.query.tz_offset_minutes;
    let stats = use_cases::stats(&repository, user.user_id, offset, Utc::now()).await?;
    Ok(Json(stats.into()))
}
