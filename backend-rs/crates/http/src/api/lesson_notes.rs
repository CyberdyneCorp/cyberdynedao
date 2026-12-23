//! The caller's notes on lessons: synced and listed under a lesson, edited by id.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::lesson_notes::PgLessonNoteRepository;
use cyberdyne_application::lesson_notes as use_cases;
use cyberdyne_domain::lesson_notes::{
    LessonNote, LessonNoteChanges, LessonNoteDraft, LessonNoteError, LessonNoteFilter,
    LessonNoteRepository, Synced,
};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/lessons/{lesson_id}/notes",
            get(list_for_lesson).post(sync),
        )
        .route("/api/v1/notes", get(list))
        .route("/api/v1/notes/{note_id}", patch(update).delete(remove))
}

#[derive(Deserialize)]
struct ByLesson {
    lesson_id: String,
}

#[derive(Deserialize)]
struct ById {
    note_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Browse {
    course_slug: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncRequest {
    id: Option<Uuid>,
    course_slug: String,
    quote: Option<String>,
    body: String,
}

#[derive(Deserialize)]
struct UpdateRequest {
    body: Option<String>,
    /// An explicit null removes the quote.
    #[serde(default, deserialize_with = "sent")]
    quote: Option<Option<String>>,
}

fn sent<'de, D: Deserializer<'de>>(input: D) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(input).map(Some)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LessonNoteResponse {
    id: Uuid,
    course_slug: String,
    lesson_id: String,
    quote: Option<String>,
    body: String,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    items: Vec<LessonNoteResponse>,
    next_cursor: Option<String>,
}

impl From<LessonNote> for LessonNoteResponse {
    fn from(note: LessonNote) -> Self {
        Self {
            id: note.id,
            course_slug: note.course_slug,
            lesson_id: note.lesson_id,
            quote: note.quote,
            body: note.body,
            created_at: note.created_at,
            updated_at: note.updated_at,
        }
    }
}

impl From<LessonNoteError> for ApiError {
    fn from(error: LessonNoteError) -> Self {
        let detail = error.to_string();
        match error {
            LessonNoteError::NotFound(_) => Self::not_found(detail),
            LessonNoteError::IdTaken(_) => Self::conflict(detail),
            LessonNoteError::Invalid(_) => Self::unprocessable(detail),
            LessonNoteError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgLessonNoteRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgLessonNoteRepository(work))
}

/// Answers 201 when the note is new, and 200 when it replaced an earlier version.
async fn sync(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByLesson, Nothing, SyncRequest>,
) -> Result<(StatusCode, Json<LessonNoteResponse>), ApiError> {
    let user = caller.into_user()?;
    let draft = LessonNoteDraft {
        id: input.body.id,
        course_slug: input.body.course_slug,
        lesson_id: input.path.lesson_id,
        quote: input.body.quote,
        body: input.body.body,
    };
    let (work, repository) = open(&state);
    let (note, synced) = use_cases::sync(&repository, user.user_id, draft).await?;
    work.commit().await?;
    let status = match synced {
        Synced::Created => StatusCode::CREATED,
        Synced::Updated => StatusCode::OK,
    };
    Ok((status, Json(note.into())))
}

async fn list_for_lesson(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByLesson>,
) -> Result<Json<Vec<LessonNoteResponse>>, ApiError> {
    let user = caller.into_user()?;
    let repository = open(&state).1;
    let notes = repository
        .list_for_lesson(user.user_id, &input.path.lesson_id)
        .await?;
    Ok(Json(notes.into_iter().map(Into::into).collect()))
}

async fn list(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Browse>,
) -> Result<Json<ListResponse>, ApiError> {
    let user = caller.into_user()?;
    let filter = LessonNoteFilter {
        course_slug: input.query.course_slug,
        cursor: input.query.cursor,
        limit: input.query.limit.unwrap_or(50),
    };
    let page = open(&state).1.list(user.user_id, filter).await?;
    Ok(Json(ListResponse {
        items: page.items.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor,
    }))
}

async fn update(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ById, Nothing, UpdateRequest>,
) -> Result<Json<LessonNoteResponse>, ApiError> {
    let user = caller.into_user()?;
    let changes = LessonNoteChanges {
        body: input.body.body,
        quote: input.body.quote,
    };
    let (work, repository) = open(&state);
    let id = input.path.note_id;
    let note = use_cases::update(&repository, user.user_id, id, changes).await?;
    work.commit().await?;
    Ok(Json(note.into()))
}

async fn remove(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ById>,
) -> Result<StatusCode, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    repository.delete(user.user_id, input.path.note_id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
