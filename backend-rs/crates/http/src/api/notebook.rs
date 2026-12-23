//! The caller's notebook: notes, flashcards, spaced review, and what a model makes of a note.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::notebook::PgNotebookRepository;
use cyberdyne_application::notebook::{self as use_cases, ai};
use cyberdyne_domain::ai_chat::llm::ProviderError;
use cyberdyne_domain::notebook::{
    Flashcard, Note, NoteContent, NoteFilter, NoteKind, NotebookError, NotebookRepository, Recall,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    const NOTE: &str = "/api/v1/notebook/notes/{note_id}";
    Router::new()
        .route("/api/v1/notebook/notes", get(list).post(create))
        .route(NOTE, get(read).patch(update).delete(remove))
        .route(&format!("{NOTE}/review"), post(review))
        .route(
            &format!("{NOTE}/flashcards"),
            get(list_flashcards).post(add_flashcard),
        )
        .route(&format!("{NOTE}/summary"), post(summarize))
        .route(
            &format!("{NOTE}/flashcards/generate"),
            post(generate_flashcards),
        )
        .route(
            &format!("{NOTE}/flashcards/{{flashcard_id}}"),
            delete(remove_flashcard),
        )
}

#[derive(Deserialize)]
struct ByNote {
    note_id: Uuid,
}

#[derive(Deserialize)]
struct ByFlashcard {
    note_id: Uuid,
    flashcard_id: Uuid,
}

#[derive(Deserialize)]
struct Browse {
    #[serde(rename = "type")]
    kind: Option<String>,
    q: Option<String>,
    #[serde(default)]
    due: bool,
    cursor: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WriteRequest {
    title: String,
    #[serde(rename = "type")]
    kind: NoteKind,
    #[serde(default)]
    body: String,
    course_slug: Option<String>,
    lesson_id: Option<Uuid>,
    code: Option<String>,
    language: Option<String>,
    run_result: Option<Value>,
    #[serde(default)]
    plot_refs: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct ReviewRequest {
    rating: Recall,
}

#[derive(Deserialize)]
struct FlashcardRequest {
    question: String,
    answer: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteResponse {
    id: Uuid,
    title: String,
    #[serde(rename = "type")]
    kind: NoteKind,
    body: String,
    course_slug: Option<String>,
    lesson_id: Option<Uuid>,
    code: Option<String>,
    language: Option<String>,
    run_result: Option<Value>,
    plot_refs: Vec<String>,
    tags: Vec<String>,
    #[serde(with = "wire::optional_timestamp")]
    reviewed_at: Option<DateTime<Utc>>,
    #[serde(with = "wire::optional_timestamp")]
    next_review_at: Option<DateTime<Utc>>,
    review_interval_days: i32,
    ai_summary: Option<String>,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    items: Vec<NoteResponse>,
    next_cursor: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FlashcardResponse {
    id: Uuid,
    note_id: Uuid,
    question: String,
    answer: String,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
}

impl From<WriteRequest> for NoteContent {
    fn from(body: WriteRequest) -> Self {
        Self {
            title: body.title,
            kind: body.kind,
            body: body.body,
            course_slug: body.course_slug,
            lesson_id: body.lesson_id,
            code: body.code,
            language: body.language,
            run_result: body.run_result,
            plot_refs: body.plot_refs,
            tags: body.tags,
        }
    }
}

impl From<Note> for NoteResponse {
    fn from(note: Note) -> Self {
        let content = note.content;
        Self {
            id: note.id,
            title: content.title,
            kind: content.kind,
            body: content.body,
            course_slug: content.course_slug,
            lesson_id: content.lesson_id,
            code: content.code,
            language: content.language,
            run_result: content.run_result,
            plot_refs: content.plot_refs,
            tags: content.tags,
            reviewed_at: note.review.reviewed_at,
            next_review_at: note.review.next_review_at,
            review_interval_days: note.review.interval_days,
            ai_summary: note.ai_summary,
            created_at: note.created_at,
            updated_at: note.updated_at,
        }
    }
}

impl From<Flashcard> for FlashcardResponse {
    fn from(card: Flashcard) -> Self {
        Self {
            id: card.id,
            note_id: card.note_id,
            question: card.question,
            answer: card.answer,
            created_at: card.created_at,
        }
    }
}

impl From<NotebookError> for ApiError {
    fn from(error: NotebookError) -> Self {
        let detail = error.to_string();
        match error {
            NotebookError::NoteNotFound(_) | NotebookError::FlashcardNotFound(_) => {
                Self::not_found(detail)
            }
            NotebookError::Invalid(_) => Self::unprocessable(detail),
            NotebookError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgNotebookRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgNotebookRepository(work))
}

async fn create(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, WriteRequest>,
) -> Result<(StatusCode, Json<NoteResponse>), ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let note = use_cases::create(&repository, user.user_id, input.body.into()).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(note.into())))
}

async fn list(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Browse>,
) -> Result<Json<ListResponse>, ApiError> {
    let user = caller.into_user()?;
    let query = input.query;
    // The contract does not restrict the type, and Python fails on one it does not know.
    let kind = query.kind.map(|kind| kind.parse::<NoteKind>()).transpose();
    let filter = NoteFilter {
        kind: kind.map_err(|error| ApiError::Internal(format!("note type: {error}")))?,
        query: query.q,
        due_by: query.due.then(Utc::now),
        cursor: query.cursor,
        limit: query.limit.unwrap_or(20),
    };
    let page = open(&state).1.list(user.user_id, filter).await?;
    Ok(Json(ListResponse {
        items: page.items.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor,
    }))
}

async fn read(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote>,
) -> Result<Json<NoteResponse>, ApiError> {
    let user = caller.into_user()?;
    let note = open(&state).1.get(user.user_id, input.path.note_id).await?;
    Ok(Json(note.into()))
}

/// Replaces the whole content: absent fields go back to their defaults.
async fn update(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote, Nothing, WriteRequest>,
) -> Result<Json<NoteResponse>, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let (id, content) = (input.path.note_id, input.body.into());
    let note = use_cases::update(&repository, user.user_id, id, content).await?;
    work.commit().await?;
    Ok(Json(note.into()))
}

async fn remove(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote>,
) -> Result<StatusCode, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    repository.delete(user.user_id, input.path.note_id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn review(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote, Nothing, ReviewRequest>,
) -> Result<Json<NoteResponse>, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let (id, recall) = (input.path.note_id, input.body.rating);
    let note = use_cases::review(&repository, user.user_id, id, recall).await?;
    work.commit().await?;
    Ok(Json(note.into()))
}

async fn add_flashcard(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote, Nothing, FlashcardRequest>,
) -> Result<(StatusCode, Json<FlashcardResponse>), ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let FlashcardRequest { question, answer } = &input.body;
    let id = input.path.note_id;
    let card = use_cases::add_flashcard(&repository, user.user_id, id, question, answer).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(card.into())))
}

async fn list_flashcards(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote>,
) -> Result<Json<Vec<FlashcardResponse>>, ApiError> {
    let user = caller.into_user()?;
    let repository = open(&state).1;
    let cards = use_cases::list_flashcards(&repository, user.user_id, input.path.note_id).await?;
    Ok(Json(cards.into_iter().map(Into::into).collect()))
}

async fn remove_flashcard(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByFlashcard>,
) -> Result<StatusCode, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let ByFlashcard {
        note_id,
        flashcard_id,
    } = input.path;
    use_cases::delete_flashcard(&repository, user.user_id, note_id, flashcard_id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Finishes the work even if the caller hangs up: models are slow, and their answer is paid for.
async fn to_the_end<T: Send + 'static>(
    work: impl Future<Output = Result<T, ApiError>> + Send + 'static,
) -> Result<T, ApiError> {
    let finished = tokio::spawn(work).await;
    finished.map_err(|error| ApiError::Internal(error.to_string()))?
}

fn unanswered(error: ProviderError) -> ApiError {
    ApiError::Internal(error.to_string())
}

/// Answers no cards when the model proposes none, as it does offline.
async fn generate_flashcards(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote>,
) -> Result<(StatusCode, Json<Vec<FlashcardResponse>>), ApiError> {
    let user_id = caller.into_user()?.user_id;
    let note_id = input.path.note_id;
    let cards = to_the_end(async move {
        let note = open(&state).1.get(user_id, note_id).await?;
        let cards = ai::draft_flashcards(state.chat_model.as_ref(), &note).await;
        let cards = cards.map_err(unanswered)?;
        let (work, repository) = open(&state);
        repository.add_flashcards(user_id, note_id, &cards).await?;
        work.commit().await?;
        Ok(cards)
    });
    let cards = cards.await?.into_iter().map(Into::into).collect();
    Ok((StatusCode::CREATED, Json(cards)))
}

async fn summarize(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByNote>,
) -> Result<Json<NoteResponse>, ApiError> {
    let user_id = caller.into_user()?.user_id;
    let note_id = input.path.note_id;
    let note = to_the_end(async move {
        let note = open(&state).1.get(user_id, note_id).await?;
        let summary = ai::summarize(state.chat_model.as_ref(), &note).await;
        let summary = summary.map_err(unanswered)?;
        let (work, repository) = open(&state);
        let note = repository.set_summary(user_id, note_id, &summary).await?;
        work.commit().await?;
        Ok(note)
    });
    Ok(Json(note.await?.into()))
}
