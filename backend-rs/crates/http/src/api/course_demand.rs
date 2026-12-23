//! Learner requests for missing courses, and their ranking for authors.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::course_demand::PgCourseRequestRepository;
use cyberdyne_domain::course_demand::{
    CourseRequest, CourseRequestDraft, CourseRequestRepository, DemandCluster, RequestSource,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{Authenticated, Editor};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/learning/course-requests", post(submit))
        .route("/api/v1/admin/learning/course-requests", get(clusters))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitRequest {
    topic: String,
    source: RequestSource,
    subject: Option<String>,
    source_question_text: Option<String>,
    course_id: Option<String>,
    lesson_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CourseRequestResponse {
    id: Uuid,
    topic: String,
    topic_key: String,
    subject: Option<String>,
    source: RequestSource,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClusterResponse {
    topic_key: String,
    topic: String,
    subject: Option<String>,
    count: i64,
    #[serde(with = "wire::timestamp")]
    last_requested_at: DateTime<Utc>,
}

impl From<SubmitRequest> for CourseRequestDraft {
    fn from(body: SubmitRequest) -> Self {
        Self {
            topic: body.topic,
            source: body.source,
            subject: body.subject,
            source_question_text: body.source_question_text,
            course_id: body.course_id,
            lesson_id: body.lesson_id,
        }
    }
}

impl From<CourseRequest> for CourseRequestResponse {
    fn from(request: CourseRequest) -> Self {
        Self {
            id: request.id,
            topic: request.details.topic,
            topic_key: request.topic_key,
            subject: request.details.subject,
            source: request.details.source,
            created_at: request.created_at,
        }
    }
}

impl From<DemandCluster> for ClusterResponse {
    fn from(cluster: DemandCluster) -> Self {
        Self {
            topic_key: cluster.topic_key,
            topic: cluster.topic,
            subject: cluster.subject,
            count: cluster.count,
            last_requested_at: cluster.last_requested_at,
        }
    }
}

async fn submit(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, SubmitRequest>,
) -> Result<(StatusCode, Json<CourseRequestResponse>), ApiError> {
    let user = caller.into_user()?;
    let request = CourseRequest::new(user.user_id, input.body.into(), Utc::now());
    let work = state.unit_of_work();
    PgCourseRequestRepository(work.clone())
        .add(&request)
        .await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(request.into())))
}

async fn clusters(
    State(state): State<AppState>,
    _: Editor,
) -> Result<Json<Vec<ClusterResponse>>, ApiError> {
    let repository = PgCourseRequestRepository(state.unit_of_work());
    let clusters = repository.clusters().await?;
    Ok(Json(
        clusters.into_iter().map(ClusterResponse::from).collect(),
    ))
}
