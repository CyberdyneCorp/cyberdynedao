use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use cyberdyne_adapters::persistence::courses::PgCourseRepository;
use cyberdyne_domain::courses::{
    CourseAccess, CourseFilter, CourseRepository, MAX_PAGE, parse_level,
};
use serde::Deserialize;

use super::BySlug;
use super::responses::{DetailResponse, SummaryResponse};
use crate::auth::{OptionalUser, may_author};
use crate::http_cache::conditional_json;
use crate::input::{Input, Nothing};
use crate::locale::Locale;
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/courses", get(list))
        .route("/api/v1/courses/{slug}", get(read))
}

#[derive(Deserialize)]
struct Browse {
    level: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

async fn list(
    State(state): State<AppState>,
    OptionalUser(user): OptionalUser,
    Locale(locale): Locale,
    headers: HeaderMap,
    input: Input<Nothing, Browse>,
) -> Result<Response, ApiError> {
    let Browse {
        level,
        limit,
        offset,
    } = input.query;
    let filter = CourseFilter {
        level: level.as_deref().map(parse_level).transpose()?,
        include_drafts: user.as_ref().is_some_and(may_author),
        locale,
        limit: limit.map(|limit| limit.min(MAX_PAGE)),
        offset: offset.unwrap_or(0),
    };
    let courses = PgCourseRepository(state.unit_of_work())
        .list(filter)
        .await?;
    let now = Utc::now();
    let courses: Vec<_> = courses
        .into_iter()
        .map(|course| SummaryResponse::new(course, user.is_some(), now))
        .collect();
    conditional_json(&headers, &courses)
}

/// Everyone sees the syllabus; reading past the first lesson takes an account.
async fn read(
    State(state): State<AppState>,
    OptionalUser(user): OptionalUser,
    Locale(locale): Locale,
    input: Input<BySlug>,
) -> Result<Json<DetailResponse>, ApiError> {
    let access = CourseAccess {
        include_drafts: user.as_ref().is_some_and(may_author),
        first_lesson_only: user.is_none(),
    };
    let courses = PgCourseRepository(state.unit_of_work());
    let course = courses.get(&input.path.slug, access, locale).await?;
    Ok(Json(DetailResponse::new(course, user.is_some())))
}
