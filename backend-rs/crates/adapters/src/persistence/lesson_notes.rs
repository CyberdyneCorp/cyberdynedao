use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::lesson_notes::{
    LessonNote, LessonNoteError, LessonNoteFilter, LessonNotePage, LessonNoteRepository, Synced,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use super::cursor;
use crate::database::UnitOfWork;

pub struct PgLessonNoteRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    user_id: Uuid,
    course_slug: String,
    lesson_id: String,
    quote: Option<String>,
    body: String,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

impl From<Row> for LessonNote {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            course_slug: row.course_slug,
            lesson_id: row.lesson_id,
            quote: row.quote,
            body: row.body,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl LessonNoteRepository for PgLessonNoteRepository {
    async fn sync(&self, note: &LessonNote) -> Result<Synced, LessonNoteError> {
        // `xmax` is zero only on rows this statement inserted.
        let query = sqlx::query_scalar::<_, bool>(
            "INSERT INTO lesson_notes AS mine (id, user_id, course_slug, lesson_id, quote, body,
                                               created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (id) DO UPDATE SET course_slug = $3, lesson_id = $4, quote = $5,
                                            body = $6, updated_at = $8
             WHERE mine.user_id = $2
             RETURNING xmax = 0",
        )
        .bind(note.id)
        .bind(note.user_id)
        .bind(&note.course_slug)
        .bind(&note.lesson_id)
        .bind(&note.quote)
        .bind(&note.body)
        .bind(note.created_at)
        .bind(note.updated_at);
        match self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?
        {
            Some(true) => Ok(Synced::Created),
            Some(false) => Ok(Synced::Updated),
            None => Err(StorageError::new("the lesson note's id belongs to another user").into()),
        }
    }

    async fn get(&self, user_id: Uuid, id: Uuid) -> Result<LessonNote, LessonNoteError> {
        let query =
            sqlx::query_as::<_, Row>("SELECT * FROM lesson_notes WHERE id = $1 AND user_id = $2")
                .bind(id)
                .bind(user_id);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        row.map(LessonNote::from)
            .ok_or(LessonNoteError::NotFound(id))
    }

    async fn list_for_lesson(
        &self,
        user_id: Uuid,
        lesson_id: &str,
    ) -> Result<Vec<LessonNote>, LessonNoteError> {
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM lesson_notes WHERE user_id = $1 AND lesson_id = $2
             ORDER BY created_at DESC, id DESC",
        )
        .bind(user_id)
        .bind(lesson_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(LessonNote::from).collect())
    }

    async fn list(
        &self,
        user_id: Uuid,
        filter: LessonNoteFilter,
    ) -> Result<LessonNotePage, LessonNoteError> {
        let after = filter.cursor.as_deref().and_then(cursor::decode);
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM lesson_notes
             WHERE user_id = $1 AND ($2::text IS NULL OR course_slug = $2)
               AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
             ORDER BY created_at DESC, id DESC LIMIT $5",
        )
        .bind(user_id)
        .bind(filter.course_slug)
        .bind(after.map(|(created_at, _)| created_at))
        .bind(after.map(|(_, id)| id))
        .bind(filter.limit + 1);
        let mut rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let next_cursor = cursor::next(&mut rows, filter.limit, |row| (row.created_at, row.id));
        Ok(LessonNotePage {
            items: rows.into_iter().map(LessonNote::from).collect(),
            next_cursor,
        })
    }

    async fn update(&self, note: &LessonNote) -> Result<(), LessonNoteError> {
        let query = sqlx::query(
            "UPDATE lesson_notes SET quote = $3, body = $4, updated_at = $5
             WHERE id = $1 AND user_id = $2",
        )
        .bind(note.id)
        .bind(note.user_id)
        .bind(&note.quote)
        .bind(&note.body)
        .bind(note.updated_at);
        let updated = self.0.run(async |db| query.execute(db).await).await?;
        found(updated.rows_affected(), note.id)
    }

    async fn delete(&self, user_id: Uuid, id: Uuid) -> Result<(), LessonNoteError> {
        let query = sqlx::query("DELETE FROM lesson_notes WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        found(deleted.rows_affected(), id)
    }
}

fn found(rows: u64, id: Uuid) -> Result<(), LessonNoteError> {
    match rows {
        0 => Err(LessonNoteError::NotFound(id)),
        _ => Ok(()),
    }
}
