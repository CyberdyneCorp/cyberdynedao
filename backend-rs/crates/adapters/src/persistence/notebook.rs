use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::notebook::{
    Flashcard, Note, NoteContent, NoteFilter, NotePage, NotebookError, NotebookRepository,
    ReviewSchedule,
};
use cyberdyne_domain::storage::StorageError;
use serde_json::Value;
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use super::{cursor, json_text, known};
use crate::database::UnitOfWork;

pub struct PgNotebookRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    user_id: Uuid,
    title: String,
    #[sqlx(rename = "type")]
    kind: String,
    body: String,
    course_slug: Option<String>,
    lesson_id: Option<Uuid>,
    code: Option<String>,
    language: Option<String>,
    run_result: Option<Json<Value>>,
    plot_refs: Json<Vec<String>>,
    tags: Json<Vec<String>>,
    reviewed_at: Option<DateTime<Utc>>,
    next_review_at: Option<DateTime<Utc>>,
    review_interval_days: i32,
    ai_summary: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct FlashcardRow {
    id: Uuid,
    note_id: Uuid,
    question: String,
    answer: String,
    created_at: DateTime<Utc>,
}

impl TryFrom<Row> for Note {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            content: NoteContent {
                title: row.title,
                kind: known(&row.kind)?,
                body: row.body,
                course_slug: row.course_slug,
                lesson_id: row.lesson_id,
                code: row.code,
                language: row.language,
                // The Python service stored "no result" as a JSON null.
                run_result: row.run_result.map(|json| json.0).filter(|v| !v.is_null()),
                plot_refs: row.plot_refs.0,
                tags: row.tags.0,
            },
            review: ReviewSchedule {
                reviewed_at: row.reviewed_at,
                next_review_at: row.next_review_at,
                interval_days: row.review_interval_days,
            },
            ai_summary: row.ai_summary,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

impl From<FlashcardRow> for Flashcard {
    fn from(row: FlashcardRow) -> Self {
        Self {
            id: row.id,
            note_id: row.note_id,
            question: row.question,
            answer: row.answer,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl NotebookRepository for PgNotebookRepository {
    async fn add(&self, note: &Note) -> Result<(), NotebookError> {
        let content = &note.content;
        let query = sqlx::query(
            "INSERT INTO notebook_notes (id, user_id, title, type, body, course_slug, lesson_id,
                                         code, language, run_result, plot_refs, tags, reviewed_at,
                                         next_review_at, review_interval_days, ai_summary,
                                         created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::json, $11::json, $12::json, $13,
                     $14, $15, $16, $17, $18)",
        )
        .bind(note.id)
        .bind(note.user_id)
        .bind(&content.title)
        .bind(content.kind.to_string())
        .bind(&content.body)
        .bind(&content.course_slug)
        .bind(content.lesson_id)
        .bind(&content.code)
        .bind(&content.language)
        .bind(content.run_result.as_ref().map(json_text))
        .bind(json_text(&content.plot_refs))
        .bind(json_text(&content.tags))
        .bind(note.review.reviewed_at)
        .bind(note.review.next_review_at)
        .bind(note.review.interval_days)
        .bind(&note.ai_summary)
        .bind(note.created_at)
        .bind(note.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn get(&self, user_id: Uuid, id: Uuid) -> Result<Note, NotebookError> {
        let query =
            sqlx::query_as::<_, Row>("SELECT * FROM notebook_notes WHERE id = $1 AND user_id = $2")
                .bind(id)
                .bind(user_id);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        Ok(row.ok_or(NotebookError::NoteNotFound(id))?.try_into()?)
    }

    async fn list(&self, user_id: Uuid, filter: NoteFilter) -> Result<NotePage, NotebookError> {
        let needle = filter
            .query
            .filter(|query| !query.is_empty())
            .map(|query| format!("%{}%", query.to_lowercase()));
        let after = filter.cursor.as_deref().and_then(cursor::decode);
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM notebook_notes
             WHERE user_id = $1 AND ($2::text IS NULL OR type = $2)
               AND ($3::text IS NULL OR lower(title) LIKE $3 OR lower(body) LIKE $3)
               AND ($4::timestamptz IS NULL OR next_review_at <= $4)
               AND ($5::timestamptz IS NULL OR (created_at, id) < ($5, $6))
             ORDER BY created_at DESC, id DESC LIMIT $7",
        )
        .bind(user_id)
        .bind(filter.kind.map(|kind| kind.to_string()))
        .bind(needle)
        .bind(filter.due_by)
        .bind(after.map(|(created_at, _)| created_at))
        .bind(after.map(|(_, id)| id))
        .bind(filter.limit + 1);
        let mut rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let next_cursor = cursor::next(&mut rows, filter.limit, |row| (row.created_at, row.id));
        let items: Result<_, StorageError> = rows.into_iter().map(Note::try_from).collect();
        Ok(NotePage {
            items: items?,
            next_cursor,
        })
    }

    async fn update(&self, note: &Note) -> Result<(), NotebookError> {
        let content = &note.content;
        let query = sqlx::query(
            "UPDATE notebook_notes
             SET title = $3, type = $4, body = $5, course_slug = $6, lesson_id = $7, code = $8,
                 language = $9, run_result = $10::json, plot_refs = $11::json,
                 tags = $12::json, reviewed_at = $13, next_review_at = $14,
                 review_interval_days = $15, updated_at = $16
             WHERE id = $1 AND user_id = $2",
        )
        .bind(note.id)
        .bind(note.user_id)
        .bind(&content.title)
        .bind(content.kind.to_string())
        .bind(&content.body)
        .bind(&content.course_slug)
        .bind(content.lesson_id)
        .bind(&content.code)
        .bind(&content.language)
        .bind(content.run_result.as_ref().map(json_text))
        .bind(json_text(&content.plot_refs))
        .bind(json_text(&content.tags))
        .bind(note.review.reviewed_at)
        .bind(note.review.next_review_at)
        .bind(note.review.interval_days)
        .bind(note.updated_at);
        let updated = self.0.run(async |db| query.execute(db).await).await?;
        found(
            updated.rows_affected(),
            NotebookError::NoteNotFound(note.id),
        )
    }

    async fn set_summary(
        &self,
        user_id: Uuid,
        id: Uuid,
        summary: &str,
    ) -> Result<Note, NotebookError> {
        let query = sqlx::query_as::<_, Row>(
            "UPDATE notebook_notes SET ai_summary = $3 WHERE id = $1 AND user_id = $2 RETURNING *",
        )
        .bind(id)
        .bind(user_id)
        .bind(summary);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        Ok(row.ok_or(NotebookError::NoteNotFound(id))?.try_into()?)
    }

    async fn delete(&self, user_id: Uuid, id: Uuid) -> Result<(), NotebookError> {
        let query = sqlx::query("DELETE FROM notebook_notes WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        found(deleted.rows_affected(), NotebookError::NoteNotFound(id))
    }

    async fn add_flashcards(
        &self,
        user_id: Uuid,
        note_id: Uuid,
        cards: &[Flashcard],
    ) -> Result<(), NotebookError> {
        if cards.is_empty() {
            return Ok(());
        }
        let ids: Vec<_> = cards.iter().map(|card| card.id).collect();
        let questions: Vec<_> = cards.iter().map(|card| card.question.as_str()).collect();
        let answers: Vec<_> = cards.iter().map(|card| card.answer.as_str()).collect();
        let times: Vec<_> = cards.iter().map(|card| card.created_at).collect();
        let query = sqlx::query(
            "INSERT INTO notebook_flashcards (id, note_id, question, answer, created_at)
             SELECT card.id, note.id, card.question, card.answer, card.created_at
             FROM notebook_notes note,
                  unnest($3::uuid[], $4::text[], $5::text[], $6::timestamptz[])
                      AS card (id, question, answer, created_at)
             WHERE note.id = $1 AND note.user_id = $2",
        )
        .bind(note_id)
        .bind(user_id)
        .bind(ids)
        .bind(questions)
        .bind(answers)
        .bind(times);
        let added = self.0.run(async |db| query.execute(db).await).await?;
        found(added.rows_affected(), NotebookError::NoteNotFound(note_id))
    }

    async fn list_flashcards(
        &self,
        user_id: Uuid,
        note_id: Uuid,
    ) -> Result<Vec<Flashcard>, NotebookError> {
        let query = sqlx::query_as::<_, FlashcardRow>(
            "SELECT card.* FROM notebook_flashcards card
             JOIN notebook_notes note ON note.id = card.note_id
             WHERE note.id = $1 AND note.user_id = $2
             ORDER BY card.created_at",
        )
        .bind(note_id)
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(Flashcard::from).collect())
    }

    async fn delete_flashcard(
        &self,
        user_id: Uuid,
        note_id: Uuid,
        id: Uuid,
    ) -> Result<(), NotebookError> {
        let query = sqlx::query(
            "DELETE FROM notebook_flashcards card USING notebook_notes note
             WHERE card.id = $1 AND card.note_id = $2 AND note.id = $2 AND note.user_id = $3",
        )
        .bind(id)
        .bind(note_id)
        .bind(user_id);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        found(
            deleted.rows_affected(),
            NotebookError::FlashcardNotFound(id),
        )
    }
}

fn found(rows: u64, missing: NotebookError) -> Result<(), NotebookError> {
    match rows {
        0 => Err(missing),
        _ => Ok(()),
    }
}
