//! Asking for a course to be translated, and following how far that got.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::courses::PgCourseTranslationRepository;
use cyberdyne_domain::course_translations::{
    CourseTranslationRepository, LANGUAGES, TranslationJob,
};
use cyberdyne_domain::courses::CourseError;
use serde::{Deserialize, Serialize};

use super::BySlug;
use crate::auth::Editor;
use crate::input::Input;
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/courses/{slug}/translations", get(status))
        .route(
            "/api/v1/admin/courses/{slug}/translations/{language}",
            post(start),
        )
}

#[derive(Deserialize)]
struct ByLanguage {
    slug: String,
    language: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JobResponse {
    language: String,
    status: String,
    attempts: i32,
    error: Option<String>,
    #[serde(with = "wire::timestamp")]
    updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LanguagesResponse {
    available: Vec<String>,
    supported: [&'static str; LANGUAGES.len()],
    can_translate: bool,
    jobs: Vec<JobResponse>,
}

#[derive(Serialize)]
struct StartedResponse {
    slug: String,
    language: String,
    status: &'static str,
}

impl From<TranslationJob> for JobResponse {
    fn from(job: TranslationJob) -> Self {
        Self {
            language: job.language,
            status: job.status,
            attempts: job.attempts,
            error: job.error,
            updated_at: job.updated_at,
        }
    }
}

fn can_translate(state: &AppState) -> bool {
    state.settings.openai_api_key.is_some()
}

async fn status(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<Json<LanguagesResponse>, ApiError> {
    let translations = PgCourseTranslationRepository(state.unit_of_work());
    let slug = input.path.slug;
    let coverage = translations.coverage(&slug).await?;
    let jobs = translations.jobs(&slug).await?;
    let coverage = coverage.ok_or(CourseError::NotFound(slug))?;
    Ok(Json(LanguagesResponse {
        available: coverage.available(),
        supported: LANGUAGES,
        can_translate: can_translate(&state),
        jobs: jobs.into_iter().map(JobResponse::from).collect(),
    }))
}

/// Queues the work: one course takes many slow requests to a language model.
async fn start(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLanguage>,
) -> Result<(StatusCode, Json<StartedResponse>), ApiError> {
    let ByLanguage { slug, language } = input.path;
    if !LANGUAGES[1..].contains(&language.as_str()) {
        let detail = format!("unsupported language: {language}");
        return Err(ApiError::unprocessable(detail));
    }
    if !can_translate(&state) {
        let detail = "translation unavailable (no OpenAI key)";
        return Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, detail));
    }
    let work = state.unit_of_work();
    let translations = PgCourseTranslationRepository(work.clone());
    if translations.coverage(&slug).await?.is_none() {
        return Err(CourseError::NotFound(slug).into());
    }
    translations.enqueue(&slug, &language, Utc::now()).await?;
    work.commit().await?;
    let started = StartedResponse {
        slug,
        language,
        status: "started",
    };
    Ok((StatusCode::ACCEPTED, Json(started)))
}
