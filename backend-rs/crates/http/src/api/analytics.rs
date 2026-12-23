//! A learner's dashboard, and the platform overview for editors.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_adapters::persistence::analytics::PgAnalyticsRepository;
use cyberdyne_domain::analytics::{AnalyticsRepository, LearnerCounts, PlatformCounts};
use serde::Serialize;

use crate::auth::{Authenticated, Editor};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/analytics/me", get(mine))
        .route("/api/v1/admin/analytics/overview", get(overview))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LearnerResponse {
    enrolled_paths: i64,
    completed_paths: i64,
    active_paths: i64,
    completed_modules: i64,
    in_progress_modules: i64,
    avg_module_percent: f64,
    quizzes_attempted: i64,
    quizzes_passed: i64,
    quiz_pass_rate: f64,
    avg_quiz_score: f64,
    total_quiz_attempts: i64,
    certificates: i64,
    completed_courses: i64,
    in_progress_courses: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OverviewResponse {
    total_learners: i64,
    total_enrollments: i64,
    completed_enrollments: i64,
    enrollment_completion_rate: f64,
    published_courses: i64,
    draft_courses: i64,
    total_modules: i64,
    total_paths: i64,
    total_certificates: i64,
    total_quiz_attempts: i64,
    quiz_pass_rate: f64,
    avg_quiz_score: f64,
}

impl From<LearnerCounts> for LearnerResponse {
    fn from(counts: LearnerCounts) -> Self {
        Self {
            enrolled_paths: counts.enrolled_paths,
            completed_paths: counts.completed_paths,
            active_paths: counts.active_paths,
            completed_modules: counts.completed_modules,
            in_progress_modules: counts.in_progress_modules,
            avg_module_percent: counts.average_module_percent(),
            quizzes_attempted: counts.quizzes_attempted,
            quizzes_passed: counts.quizzes_passed,
            quiz_pass_rate: counts.quiz_pass_rate(),
            avg_quiz_score: counts.average_quiz_score(),
            total_quiz_attempts: counts.total_quiz_attempts,
            certificates: counts.certificates,
            completed_courses: counts.completed_courses,
            in_progress_courses: counts.in_progress_courses,
        }
    }
}

impl From<PlatformCounts> for OverviewResponse {
    fn from(counts: PlatformCounts) -> Self {
        Self {
            total_learners: counts.learners,
            total_enrollments: counts.enrollments,
            completed_enrollments: counts.completed_enrollments,
            enrollment_completion_rate: counts.enrollment_completion_rate(),
            published_courses: counts.published_courses,
            draft_courses: counts.draft_courses,
            total_modules: counts.modules,
            total_paths: counts.paths,
            total_certificates: counts.certificates,
            total_quiz_attempts: counts.quiz_attempts,
            quiz_pass_rate: counts.quiz_pass_rate(),
            avg_quiz_score: counts.average_quiz_score(),
        }
    }
}

async fn mine(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<LearnerResponse>, ApiError> {
    let user = caller.into_user()?;
    let repository = PgAnalyticsRepository(state.unit_of_work());
    Ok(Json(repository.learner(user.user_id).await?.into()))
}

async fn overview(
    State(state): State<AppState>,
    _: Editor,
) -> Result<Json<OverviewResponse>, ApiError> {
    let repository = PgAnalyticsRepository(state.unit_of_work());
    Ok(Json(repository.platform().await?.into()))
}
