//! Learner feedback, and the queue editors triage.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::feedback::PgFeedbackRepository;
use cyberdyne_domain::feedback::{
    Feedback, FeedbackDraft, FeedbackKind, FeedbackRepository, FeedbackStatus,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{Authenticated, Editor};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/feedback", post(submit))
        .route("/api/v1/admin/feedback", get(list))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitRequest {
    kind: FeedbackKind,
    message: String,
    course_id: Option<String>,
    lesson_id: Option<String>,
    app_version: Option<String>,
    platform: Option<String>,
}

#[derive(Deserialize)]
struct Filter {
    kind: Option<FeedbackKind>,
    status: Option<FeedbackStatus>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeedbackResponse {
    id: Uuid,
    kind: FeedbackKind,
    status: FeedbackStatus,
    message: String,
    course_id: Option<String>,
    lesson_id: Option<String>,
    app_version: Option<String>,
    platform: Option<String>,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::timestamp")]
    updated_at: DateTime<Utc>,
}

impl From<SubmitRequest> for FeedbackDraft {
    fn from(body: SubmitRequest) -> Self {
        Self {
            kind: body.kind,
            message: body.message,
            course_id: body.course_id,
            lesson_id: body.lesson_id,
            app_version: body.app_version,
            platform: body.platform,
        }
    }
}

impl From<Feedback> for FeedbackResponse {
    fn from(feedback: Feedback) -> Self {
        let details = feedback.details;
        Self {
            id: feedback.id,
            kind: details.kind,
            status: feedback.status,
            message: details.message,
            course_id: details.course_id,
            lesson_id: details.lesson_id,
            app_version: details.app_version,
            platform: details.platform,
            created_at: feedback.created_at,
            updated_at: feedback.updated_at,
        }
    }
}

async fn submit(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, SubmitRequest>,
) -> Result<(StatusCode, Json<FeedbackResponse>), ApiError> {
    let user = caller.into_user()?;
    let feedback = Feedback::new(user.user_id, input.body.into(), Utc::now());
    let work = state.unit_of_work();
    PgFeedbackRepository(work.clone()).add(&feedback).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(feedback.into())))
}

async fn list(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Filter>,
) -> Result<Json<Vec<FeedbackResponse>>, ApiError> {
    let repository = PgFeedbackRepository(state.unit_of_work());
    let queue = repository
        .list(input.query.kind, input.query.status)
        .await?;
    Ok(Json(
        queue.into_iter().map(FeedbackResponse::from).collect(),
    ))
}
