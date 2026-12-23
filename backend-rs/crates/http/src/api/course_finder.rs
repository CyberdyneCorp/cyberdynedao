//! Scan to learn: a photographed question, matched with the courses that cover it.

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use cyberdyne_application::course_finder::{self as use_cases, ScanResult};
use cyberdyne_domain::course_finder::{CourseMatch, FinderError};
use cyberdyne_domain::quota::QuotaMeter;
use serde::Serialize;
use uuid::Uuid;

use super::assistants::metered_to_the_end;
use crate::auth::{Authenticated, OptionalUser};
use crate::multipart::{self, Cap};
use crate::{ApiError, AppState};

const IMAGE_CAP: Cap = Cap {
    max_bytes: 10 * 1024 * 1024,
    detail: "image exceeds maximum size",
};
const IMAGE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/gif"];
/// Other files the platform accepts elsewhere, which get an explanation of their own.
const OTHER_TYPES: [&str; 9] = [
    "application/pdf",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "text/csv",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.ms-powerpoint",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "video/mp4",
    "video/webm",
    "video/ogg",
];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/learning/scan", post(scan))
        .layer(DefaultBodyLimit::disable())
}

#[derive(Serialize)]
struct ScanQueryView {
    question: String,
    subject: Option<String>,
    keywords: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseMatchView {
    course_slug: String,
    lesson_id: Option<Uuid>,
    score: f64,
    match_reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanResponse {
    query: ScanQueryView,
    matches: Vec<CourseMatchView>,
    no_match: bool,
}

impl From<CourseMatch> for CourseMatchView {
    fn from(found: CourseMatch) -> Self {
        Self {
            course_slug: found.course_slug,
            lesson_id: found.lesson_id,
            score: found.score,
            match_reason: found.match_reason,
        }
    }
}

impl From<ScanResult> for ScanResponse {
    fn from(result: ScanResult) -> Self {
        Self {
            query: ScanQueryView {
                question: result.query.question,
                subject: result.query.subject,
                keywords: result.query.keywords,
            },
            no_match: result.matches.is_empty(),
            matches: result.matches.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<FinderError> for ApiError {
    fn from(error: FinderError) -> Self {
        Self::Internal(error.to_string())
    }
}

fn image_cap(content_type: Option<&str>) -> Result<Cap, ApiError> {
    let declared = content_type.unwrap_or_default().trim();
    let essence = declared.split(';').next().unwrap_or_default();
    let essence = essence.trim().to_ascii_lowercase();
    if IMAGE_TYPES.contains(&essence.as_str()) {
        return Ok(IMAGE_CAP);
    }
    let detail = if OTHER_TYPES.contains(&essence.as_str()) {
        format!("scan requires an image, got {declared}")
    } else {
        format!("unsupported media type: {declared}")
    };
    Err(ApiError::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, detail))
}

async fn scan(
    State(state): State<AppState>,
    Authenticated(_): Authenticated,
    OptionalUser(user): OptionalUser,
    request: Request,
) -> Result<Response, ApiError> {
    let scan = find(state.clone(), request);
    metered_to_the_end(state, user, QuotaMeter::Scans, scan).await
}

async fn find(state: AppState, request: Request) -> Result<Json<ScanResponse>, ApiError> {
    let image = multipart::one_of_type(request, "file", image_cap).await?;
    let content_type = image.content_type.unwrap_or_default();
    let vision = state.vision_model.as_ref();
    let index = &state.catalog_index;
    let result = use_cases::scan(vision, index, &image.data, content_type.trim()).await?;
    Ok(Json(result.into()))
}
