//! Public browsing and editor authoring of the concepts library.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::concepts::PgConceptRepository;
use cyberdyne_application::concepts as use_cases;
use cyberdyne_domain::concepts::{
    Concept, ConceptDraft, ConceptError, ConceptFilter, ConceptRepository,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Editor;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/concepts", get(list))
        .route("/api/v1/concepts/{slug}", get(read))
        .route("/api/v1/admin/concepts", post(create))
        .route("/api/v1/admin/concepts/{slug}", put(update).delete(remove))
}

#[derive(Deserialize)]
struct BySlug {
    slug: String,
}

#[derive(Deserialize)]
struct Browse {
    q: Option<String>,
    domain: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WriteRequest {
    slug: String,
    title: String,
    domain: String,
    summary: String,
    formula: Option<String>,
    #[serde(default)]
    related_lessons: Vec<Uuid>,
    #[serde(default)]
    related_courses: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConceptResponse {
    id: Uuid,
    slug: String,
    title: String,
    domain: String,
    summary: String,
    formula: Option<String>,
    related_lessons: Vec<Uuid>,
    related_courses: Vec<String>,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    items: Vec<ConceptResponse>,
    next_cursor: Option<String>,
}

impl From<WriteRequest> for ConceptDraft {
    fn from(body: WriteRequest) -> Self {
        Self {
            slug: body.slug,
            title: body.title,
            domain: body.domain,
            summary: body.summary,
            formula: body.formula,
            related_lesson_ids: body.related_lessons,
            related_course_slugs: body.related_courses,
        }
    }
}

impl From<Concept> for ConceptResponse {
    fn from(concept: Concept) -> Self {
        Self {
            id: concept.id,
            slug: concept.slug,
            title: concept.title,
            domain: concept.domain,
            summary: concept.summary,
            formula: concept.formula,
            related_lessons: concept.related_lesson_ids,
            related_courses: concept.related_course_slugs,
            created_at: concept.created_at,
            updated_at: concept.updated_at,
        }
    }
}

impl From<ConceptError> for ApiError {
    fn from(error: ConceptError) -> Self {
        let detail = error.to_string();
        match error {
            ConceptError::NotFound(_) => Self::not_found(detail),
            ConceptError::Duplicate(_) => Self::conflict(detail),
            ConceptError::Invalid(_) => Self::unprocessable(detail),
            ConceptError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgConceptRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgConceptRepository(work))
}

async fn list(
    State(state): State<AppState>,
    input: Input<Nothing, Browse>,
) -> Result<Json<ListResponse>, ApiError> {
    let Browse {
        q,
        domain,
        cursor,
        limit,
    } = input.query;
    let filter = ConceptFilter {
        query: q,
        domain,
        cursor,
        limit: limit.unwrap_or(20),
    };
    let page = use_cases::list(&open(&state).1, filter).await?;
    let items = page.items.into_iter().map(ConceptResponse::from).collect();
    Ok(Json(ListResponse {
        items,
        next_cursor: page.next_cursor,
    }))
}

async fn read(
    State(state): State<AppState>,
    input: Input<BySlug>,
) -> Result<Json<ConceptResponse>, ApiError> {
    Ok(Json(open(&state).1.get(&input.path.slug).await?.into()))
}

async fn create(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, WriteRequest>,
) -> Result<(StatusCode, Json<ConceptResponse>), ApiError> {
    let (work, repository) = open(&state);
    let concept = use_cases::create(&repository, input.body.into()).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(concept.into())))
}

async fn update(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, WriteRequest>,
) -> Result<Json<ConceptResponse>, ApiError> {
    let (work, repository) = open(&state);
    let concept = use_cases::update(&repository, &input.path.slug, input.body.into()).await?;
    work.commit().await?;
    Ok(Json(concept.into()))
}

async fn remove(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<StatusCode, ApiError> {
    let (work, repository) = open(&state);
    repository.delete(&input.path.slug).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
