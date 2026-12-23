use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_domain::academy_translation::{
    AcademyTranslations, ClaimedJob, CourseRef, MAX_ATTEMPTS, Passage, PassageKind, Translation,
    TranslationQueue,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::known;
use crate::database::UnitOfWork;

/// Runs `query` in a transaction of its own.
async fn transact<T>(
    pool: &PgPool,
    query: impl AsyncFnOnce(&mut PgConnection) -> Result<T, sqlx::Error>,
) -> Result<T, StorageError> {
    let work = UnitOfWork::new(pool.clone());
    let value = work.run(query).await?;
    work.commit().await.map_err(StorageError::new)?;
    Ok(value)
}

pub struct PgAcademyTranslations(pub PgPool);

fn course((id, slug): (Uuid, String)) -> CourseRef {
    CourseRef { id, slug }
}

/// `$1` is the course and `$2` the language. `place` sorts lessons before quizzes, and each
/// question before its options.
const PASSAGES: &str = "
    WITH questions AS (
        SELECT q.id, q.prompt, q.explanation,
               ARRAY[2, l.sort_order, q.sort_order] AS place
        FROM lessons l JOIN quizzes z ON z.lesson_id = l.id
        JOIN quiz_questions q ON q.quiz_id = z.id WHERE l.course_id = $1
    ), passages AS (
        SELECT 'course' AS kind, c.id, c.title::text AS title, c.description AS body,
               t.source_hash, ARRAY[0] AS place
        FROM courses c
        LEFT JOIN course_translations t ON t.course_id = c.id AND t.language = $2
        WHERE c.id = $1
        UNION ALL
        SELECT 'lesson', l.id, l.title, l.text_body, t.source_hash, ARRAY[1, l.sort_order]
        FROM lessons l
        LEFT JOIN lesson_translations t ON t.lesson_id = l.id AND t.language = $2
        WHERE l.course_id = $1
        UNION ALL
        SELECT 'question', q.id, q.prompt, q.explanation, t.source_hash, q.place
        FROM questions q
        LEFT JOIN quiz_question_translations t ON t.question_id = q.id AND t.language = $2
        UNION ALL
        SELECT 'option', o.id, o.text, NULL, t.source_hash, q.place || o.sort_order
        FROM questions q JOIN quiz_options o ON o.question_id = q.id
        LEFT JOIN quiz_option_translations t ON t.option_id = o.id AND t.language = $2
    )
    SELECT kind, id, title, body, source_hash FROM passages ORDER BY place, id";

type PassageRow = (String, Uuid, String, Option<String>, Option<String>);

fn passage(row: PassageRow) -> Result<Passage, StorageError> {
    let (kind, id, title, body, translated_from) = row;
    Ok(Passage {
        kind: known(&kind)?,
        id,
        title,
        body,
        translated_from,
    })
}

/// Where translations of one kind of passage are kept.
struct Table {
    kind: PassageKind,
    name: &'static str,
    owner: &'static str,
    title: &'static str,
    body: Option<&'static str>,
}

const TABLES: [Table; 4] = [
    Table {
        kind: PassageKind::Course,
        name: "course_translations",
        owner: "course_id",
        title: "title",
        body: Some("description"),
    },
    Table {
        kind: PassageKind::Lesson,
        name: "lesson_translations",
        owner: "lesson_id",
        title: "title",
        body: Some("text_body"),
    },
    Table {
        kind: PassageKind::Question,
        name: "quiz_question_translations",
        owner: "question_id",
        title: "prompt",
        body: Some("explanation"),
    },
    Table {
        kind: PassageKind::Option,
        name: "quiz_option_translations",
        owner: "option_id",
        title: "text",
        body: None,
    },
];

impl Table {
    /// The names come from [`TABLES`]; every value is bound.
    fn upsert(&self) -> String {
        let Self {
            name, owner, title, ..
        } = self;
        let (body, source, update) = match self.body {
            Some(body) => (
                format!("{body}, "),
                "row.body, ",
                format!("{body} = excluded.{body}, "),
            ),
            None => Default::default(),
        };
        format!(
            "INSERT INTO {name} (id, {owner}, language, {title}, {body}source_hash)
             SELECT gen_random_uuid(), row.id, row.language, row.title, {source}row.source_hash
             FROM unnest($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[])
                  AS row(id, language, title, body, source_hash)
             ON CONFLICT ({owner}, language) DO UPDATE
             SET {title} = excluded.{title}, {update}source_hash = excluded.source_hash"
        )
    }

    async fn save(
        &self,
        db: &mut PgConnection,
        translations: &[Translation],
    ) -> Result<(), sqlx::Error> {
        let rows = || translations.iter().filter(|row| row.kind == self.kind);
        if rows().next().is_none() {
            return Ok(());
        }
        sqlx::query(&self.upsert())
            .bind(rows().map(|row| row.id).collect::<Vec<_>>())
            .bind(rows().map(|row| row.language.as_str()).collect::<Vec<_>>())
            .bind(rows().map(|row| row.title.as_str()).collect::<Vec<_>>())
            .bind(rows().map(|row| row.body.as_deref()).collect::<Vec<_>>())
            .bind(
                rows()
                    .map(|row| row.source_hash.as_str())
                    .collect::<Vec<_>>(),
            )
            .execute(db)
            .await?;
        Ok(())
    }
}

#[async_trait]
impl AcademyTranslations for PgAcademyTranslations {
    async fn courses(&self) -> Result<Vec<CourseRef>, StorageError> {
        let query =
            sqlx::query_as("SELECT id, slug FROM courses ORDER BY level, sort_order, title");
        let rows = transact(&self.0, async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(course).collect())
    }

    async fn find_course(&self, slug: &str) -> Result<Option<CourseRef>, StorageError> {
        let query = sqlx::query_as("SELECT id, slug FROM courses WHERE slug = $1").bind(slug);
        let row = transact(&self.0, async |db| query.fetch_optional(db).await).await?;
        Ok(row.map(course))
    }

    async fn passages(&self, course: Uuid, language: &str) -> Result<Vec<Passage>, StorageError> {
        let query = sqlx::query_as(PASSAGES).bind(course).bind(language);
        let rows = transact(&self.0, async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(passage).collect()
    }

    async fn save(&self, translations: &[Translation]) -> Result<(), StorageError> {
        transact(&self.0, async |db| {
            for table in &TABLES {
                table.save(db, translations).await?;
            }
            Ok(())
        })
        .await
    }
}

pub struct PgTranslationQueue(pub PgPool);

type JobRow = (Uuid, String, String, i32);

fn claimed((id, course_slug, language, attempts): JobRow) -> ClaimedJob {
    ClaimedJob {
        id,
        course_slug,
        language,
        attempts,
    }
}

#[async_trait]
impl TranslationQueue for PgTranslationQueue {
    async fn claim(&self) -> Result<Option<ClaimedJob>, StorageError> {
        let query = sqlx::query_as(
            "UPDATE translation_jobs SET status = 'running', updated_at = $1
             WHERE id = (SELECT id FROM translation_jobs WHERE status = 'pending'
                         ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED)
             RETURNING id, course_slug, language, attempts",
        )
        .bind(Utc::now());
        let row = transact(&self.0, async |db| query.fetch_optional(db).await).await?;
        Ok(row.map(claimed))
    }

    async fn finish(&self, job: Uuid) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE translation_jobs SET status = 'done', error = NULL, updated_at = $2
             WHERE id = $1",
        )
        .bind(job)
        .bind(Utc::now());
        transact(&self.0, async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn fail(&self, job: Uuid, error: &str) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE translation_jobs
             SET attempts = attempts + 1, error = $2, updated_at = $3,
                 status = CASE WHEN attempts + 1 >= $4 THEN 'failed' ELSE 'pending' END
             WHERE id = $1",
        )
        .bind(job)
        // PostgreSQL refuses this character, which would leave the job running forever.
        .bind(error.replace('\0', ""))
        .bind(Utc::now())
        .bind(MAX_ATTEMPTS);
        transact(&self.0, async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn release(&self, job: Uuid) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE translation_jobs SET status = 'pending', updated_at = $2
             WHERE id = $1 AND status = 'running'",
        )
        .bind(job)
        .bind(Utc::now());
        transact(&self.0, async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn release_all(&self) -> Result<u64, StorageError> {
        let query = sqlx::query(
            "UPDATE translation_jobs SET status = 'pending', updated_at = $1
             WHERE status = 'running'",
        )
        .bind(Utc::now());
        let done = transact(&self.0, async |db| query.execute(db).await).await?;
        Ok(done.rows_affected())
    }
}
