//! The next courses for a learner.

use std::time::Instant;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_adapters::persistence::recommendations::PgSituationReader;
use cyberdyne_application::recommendations::{self as use_cases, RecommendError};
use cyberdyne_domain::recommendations::{Recommendation, Recommendations};
use serde::Serialize;

use crate::auth::Authenticated;
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/recommendations/me", get(mine))
}

#[derive(Serialize)]
struct CourseResponse {
    slug: String,
    title: String,
    level: String,
    reason: &'static str,
}

#[derive(Serialize)]
struct RecommendationsResponse {
    summary: String,
    courses: Vec<CourseResponse>,
}

impl From<Recommendation> for CourseResponse {
    fn from(course: Recommendation) -> Self {
        Self {
            slug: course.slug,
            title: course.title,
            level: course.level.to_string(),
            reason: course.reason,
        }
    }
}

impl From<RecommendError> for ApiError {
    fn from(error: RecommendError) -> Self {
        Self::Internal(error.to_string())
    }
}

async fn mine(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<RecommendationsResponse>, ApiError> {
    let user = caller.into_user()?;
    let Recommendations { summary, courses } = use_cases::recommend(
        &PgSituationReader(state.pool.clone()),
        &*state.chat_model,
        &state.recommendations,
        user.user_id,
        Instant::now(),
    )
    .await?;
    Ok(Json(RecommendationsResponse {
        summary,
        courses: courses.into_iter().map(CourseResponse::from).collect(),
    }))
}
