use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::learning::{
    PgCatalogueRepository, PgCourseLinks, PgLearnerRepository,
};
use cyberdyne_application::learning::{self as use_cases, Learning};
use cyberdyne_domain::deadlines;
use cyberdyne_domain::learning::{Enrollment, LearnerRepository, ModuleGate, ModuleProgress};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::BySlug;
use super::certificates::CertificateResponse;
use crate::auth::{Authenticated, Editor};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/learning/me", get(my_state))
        .route("/api/v1/learning/deadlines", get(my_deadlines))
        .route("/api/v1/learning/paths/{slug}/enroll", post(enroll))
        .route("/api/v1/learning/paths/{slug}/gating", get(gating))
        .route(
            "/api/v1/learning/paths/{slug}/eligibility",
            get(eligibility),
        )
        .route(
            "/api/v1/learning/modules/{slug}/progress",
            patch(report_progress),
        )
        .route(
            "/api/v1/admin/learning/enrollments/{user_id}/{slug}/deadline",
            patch(set_deadline),
        )
}

#[derive(Deserialize)]
struct ByEnrollment {
    user_id: Uuid,
    slug: String,
}

#[derive(Deserialize)]
struct ProgressRequest {
    percent: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeadlineRequest {
    due_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EnrollmentResponse {
    id: Uuid,
    user_id: Uuid,
    path_slug: String,
    #[serde(with = "wire::timestamp")]
    started_at: DateTime<Utc>,
    status: String,
    #[serde(with = "wire::optional_timestamp")]
    due_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressResponse {
    module_slug: String,
    percent: i32,
    #[serde(with = "wire::timestamp")]
    started_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    completed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
struct StateResponse {
    enrollments: Vec<EnrollmentResponse>,
    progress: Vec<ProgressResponse>,
    certificates: Vec<CertificateResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeadlineResponse {
    path_slug: String,
    #[serde(with = "wire::optional_timestamp")]
    due_at: Option<DateTime<Utc>>,
    status: &'static str,
    days_remaining: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GateResponse {
    module_slug: String,
    level: String,
    position: usize,
    unlocked: bool,
    completed: bool,
    blocked_by: Option<String>,
    reason: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EligibilityResponse {
    eligible: bool,
    already_enrolled: bool,
    next_module: Option<String>,
    reason: Option<&'static str>,
}

impl From<Enrollment> for EnrollmentResponse {
    fn from(enrollment: Enrollment) -> Self {
        Self {
            id: enrollment.id,
            user_id: enrollment.user_id,
            path_slug: enrollment.path_slug,
            started_at: enrollment.started_at,
            status: enrollment.status.to_string(),
            due_at: enrollment.due_at,
        }
    }
}

impl From<ModuleProgress> for ProgressResponse {
    fn from(progress: ModuleProgress) -> Self {
        Self {
            module_slug: progress.module_slug,
            percent: progress.percent,
            started_at: progress.started_at,
            completed_at: progress.completed_at,
        }
    }
}

impl DeadlineResponse {
    fn new(enrollment: Enrollment, now: DateTime<Utc>) -> Self {
        let due_at = enrollment.due_at;
        Self {
            path_slug: enrollment.path_slug,
            due_at,
            status: deadlines::status(due_at, now).as_str(),
            days_remaining: deadlines::days_remaining(due_at, now),
        }
    }
}

impl From<ModuleGate> for GateResponse {
    fn from(gate: ModuleGate) -> Self {
        let (blocked_by, reason) = match gate.lock {
            Some(lock) => (Some(lock.blocked_by), Some(lock.reason.to_string())),
            None => (None, None),
        };
        Self {
            module_slug: gate.module_slug,
            level: gate.level,
            position: gate.position,
            unlocked: blocked_by.is_none(),
            completed: gate.completed,
            blocked_by,
            reason,
        }
    }
}

pub(super) struct Repositories {
    pub catalogue: PgCatalogueRepository,
    pub learners: PgLearnerRepository,
    courses: PgCourseLinks,
}

impl Repositories {
    pub fn new(work: &UnitOfWork) -> Self {
        Self {
            catalogue: PgCatalogueRepository(work.clone()),
            learners: PgLearnerRepository(work.clone()),
            courses: PgCourseLinks(work.clone()),
        }
    }

    pub fn learning(&self) -> Learning<'_> {
        Learning {
            catalogue: &self.catalogue,
            learners: &self.learners,
            courses: &self.courses,
        }
    }
}

fn read(state: &AppState) -> Repositories {
    Repositories::new(&state.unit_of_work())
}

async fn my_state(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<StateResponse>, ApiError> {
    let user = caller.into_user()?;
    let state = read(&state).learning().state(user.user_id).await?;
    Ok(Json(StateResponse {
        enrollments: state.enrollments.into_iter().map(Into::into).collect(),
        progress: state.progress.into_iter().map(Into::into).collect(),
        certificates: state.certificates.into_iter().map(Into::into).collect(),
    }))
}

async fn my_deadlines(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<Vec<DeadlineResponse>>, ApiError> {
    let user = caller.into_user()?;
    let enrollments = read(&state).learners.enrollments(user.user_id).await?;
    let now = Utc::now();
    let deadline = |enrollment| DeadlineResponse::new(enrollment, now);
    Ok(Json(enrollments.into_iter().map(deadline).collect()))
}

async fn enroll(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<BySlug>,
) -> Result<(StatusCode, Json<EnrollmentResponse>), ApiError> {
    let user = caller.into_user()?;
    let work = state.unit_of_work();
    let Repositories {
        catalogue,
        learners,
        ..
    } = Repositories::new(&work);
    let slug = &input.path.slug;
    let enrollment = use_cases::enroll(&catalogue, &learners, user.user_id, slug).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(enrollment.into())))
}

async fn report_progress(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<BySlug, Nothing, ProgressRequest>,
) -> Result<Json<ProgressResponse>, ApiError> {
    let user = caller.into_user()?;
    let work = state.unit_of_work();
    let learners = PgLearnerRepository(work.clone());
    let (slug, percent) = (&input.path.slug, input.body.percent);
    let progress = use_cases::report_progress(&learners, user.user_id, slug, percent).await?;
    work.commit().await?;
    Ok(Json(progress.into()))
}

async fn gating(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<BySlug>,
) -> Result<Json<Vec<GateResponse>>, ApiError> {
    let user = caller.into_user()?;
    let repositories = read(&state);
    let gates = repositories
        .learning()
        .gates(user.user_id, &input.path.slug)
        .await?;
    Ok(Json(gates.into_iter().map(Into::into).collect()))
}

async fn eligibility(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<BySlug>,
) -> Result<Json<EligibilityResponse>, ApiError> {
    let user = caller.into_user()?;
    let repositories = read(&state);
    let result = repositories
        .learning()
        .eligibility(user.user_id, &input.path.slug)
        .await?;
    Ok(Json(EligibilityResponse {
        eligible: result.obstacle.is_none(),
        already_enrolled: result.already_enrolled,
        next_module: result.next_module,
        reason: result.obstacle,
    }))
}

async fn set_deadline(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByEnrollment, Nothing, DeadlineRequest>,
) -> Result<Json<EnrollmentResponse>, ApiError> {
    let ByEnrollment { user_id, slug } = input.path;
    let work = state.unit_of_work();
    let learners = PgLearnerRepository(work.clone());
    let enrollment = learners
        .set_deadline(user_id, &slug, input.body.due_at)
        .await?;
    work.commit().await?;
    Ok(Json(enrollment.into()))
}
