use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::course_translations::{
    CourseTranslationRepository, TranslatedCounts, TranslationCoverage, TranslationJob,
};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use crate::database::UnitOfWork;

pub struct PgCourseTranslationRepository(pub UnitOfWork);

#[async_trait]
impl CourseTranslationRepository for PgCourseTranslationRepository {
    async fn coverage(&self, slug: &str) -> Result<Option<TranslationCoverage>, StorageError> {
        let query = sqlx::query_as::<_, (Uuid, i64, i64)>(
            "SELECT c.id, (SELECT count(*) FROM lessons WHERE course_id = c.id),
                    (SELECT count(*) FROM quiz_questions q JOIN quizzes z ON z.id = q.quiz_id
                     JOIN lessons l ON l.id = z.lesson_id WHERE l.course_id = c.id)
             FROM courses c WHERE c.slug = $1",
        )
        .bind(slug);
        let totals = self.0.run(async |db| query.fetch_optional(db).await);
        let Some((course_id, lessons, questions)) = totals.await? else {
            return Ok(None);
        };
        let query = sqlx::query_as::<_, (String, i64, i64)>(
            "SELECT c.language,
                    (SELECT count(*) FROM lesson_translations t JOIN lessons l ON l.id = t.lesson_id
                     WHERE l.course_id = c.course_id AND t.language = c.language),
                    (SELECT count(*) FROM quiz_question_translations t
                     JOIN quiz_questions q ON q.id = t.question_id
                     JOIN quizzes z ON z.id = q.quiz_id JOIN lessons l ON l.id = z.lesson_id
                     WHERE l.course_id = c.course_id AND t.language = c.language)
             FROM course_translations c WHERE c.course_id = $1",
        )
        .bind(course_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let translated = |(language, lessons, questions)| {
            let counts = TranslatedCounts { lessons, questions };
            (language, counts)
        };
        Ok(Some(TranslationCoverage {
            lessons,
            questions,
            translated: rows.into_iter().map(translated).collect(),
        }))
    }

    async fn jobs(&self, slug: &str) -> Result<Vec<TranslationJob>, StorageError> {
        let query = sqlx::query_as::<_, (String, String, i32, Option<String>, DateTime<Utc>)>(
            "SELECT language, status, attempts, error, updated_at FROM translation_jobs
             WHERE course_slug = $1 ORDER BY language",
        )
        .bind(slug);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let job = |(language, status, attempts, error, updated_at)| TranslationJob {
            language,
            status,
            attempts,
            error,
            updated_at,
        };
        Ok(rows.into_iter().map(job).collect())
    }

    async fn enqueue(
        &self,
        slug: &str,
        language: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO translation_jobs (id, course_slug, language, status, attempts,
                                           created_at, updated_at)
             VALUES ($1, $2, $3, 'pending', 0, $4, $4)
             ON CONFLICT (course_slug, language) DO UPDATE
             SET status = 'pending', attempts = 0, error = NULL, updated_at = excluded.updated_at",
        )
        .bind(Uuid::new_v4())
        .bind(slug)
        .bind(language)
        .bind(now);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}
