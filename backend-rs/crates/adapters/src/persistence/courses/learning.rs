use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::courses::{
    Completion, CourseCertificate, CourseCertificateRepository, CourseError, CourseOutline,
    CourseProgressRepository, LessonName, LessonProgress, StartedCourse,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

pub struct PgCourseProgressRepository(pub UnitOfWork);

#[derive(FromRow)]
struct ProgressRow {
    id: Uuid,
    user_id: Uuid,
    course_id: Uuid,
    lesson_id: Uuid,
    percent: i32,
    started_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

impl From<ProgressRow> for LessonProgress {
    fn from(row: ProgressRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            course_id: row.course_id,
            lesson_id: row.lesson_id,
            percent: row.percent,
            started_at: row.started_at,
            completed_at: row.completed_at,
            updated_at: row.updated_at,
        }
    }
}

impl PgCourseProgressRepository {
    async fn lessons_of(&self, id: Uuid, slug: String) -> Result<CourseOutline, StorageError> {
        let query = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, title FROM lessons WHERE course_id = $1
             ORDER BY sort_order, created_at, id",
        )
        .bind(id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let lessons = rows
            .into_iter()
            .map(|(id, title)| LessonName { id, title })
            .collect();
        Ok(CourseOutline { id, slug, lessons })
    }
}

#[async_trait]
impl CourseProgressRepository for PgCourseProgressRepository {
    async fn outline(&self, slug: &str) -> Result<CourseOutline, CourseError> {
        let query =
            sqlx::query_scalar("SELECT id FROM courses WHERE slug = $1 AND status = 'published'")
                .bind(slug);
        let id: Option<Uuid> = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        let id = id.ok_or_else(|| CourseError::NotFound(slug.to_owned()))?;
        Ok(self.lessons_of(id, slug.to_owned()).await?)
    }

    async fn outline_of_lesson(
        &self,
        lesson_id: Uuid,
    ) -> Result<Option<CourseOutline>, StorageError> {
        let query = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT c.id, c.slug FROM courses c JOIN lessons l ON l.course_id = c.id
             WHERE l.id = $1",
        )
        .bind(lesson_id);
        let course = self.0.run(async |db| query.fetch_optional(db).await);
        match course.await? {
            Some((id, slug)) => Ok(Some(self.lessons_of(id, slug).await?)),
            None => Ok(None),
        }
    }

    async fn for_course(
        &self,
        user_id: Uuid,
        course_id: Uuid,
    ) -> Result<Vec<LessonProgress>, StorageError> {
        let query = sqlx::query_as::<_, ProgressRow>(
            "SELECT * FROM lesson_progress WHERE user_id = $1 AND course_id = $2",
        )
        .bind(user_id)
        .bind(course_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(LessonProgress::from).collect())
    }

    async fn started(&self, user_id: Uuid) -> Result<Vec<StartedCourse>, StorageError> {
        // Progress on lessons deleted since does not count.
        let query = sqlx::query_as::<_, (String, i64, i64)>(
            "SELECT c.slug, (SELECT count(*) FROM lessons WHERE course_id = c.id), done.lessons
             FROM (SELECT l.course_id, count(*) AS lessons
                   FROM lesson_progress p
                   JOIN lessons l ON l.id = p.lesson_id AND l.course_id = p.course_id
                   WHERE p.user_id = $1 AND p.percent = 100 AND p.completed_at IS NOT NULL
                   GROUP BY l.course_id) done
             JOIN courses c ON c.id = done.course_id AND c.status = 'published'
             ORDER BY c.level, c.sort_order, c.title, c.slug",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let started = |(slug, total, completed)| StartedCourse {
            slug,
            completion: Completion { total, completed },
        };
        Ok(rows.into_iter().map(started).collect())
    }

    async fn save(&self, progress: &LessonProgress) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO lesson_progress (id, user_id, course_id, lesson_id, percent, started_at,
                                          completed_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (user_id, lesson_id) DO UPDATE
             SET percent = excluded.percent, completed_at = excluded.completed_at,
                 updated_at = excluded.updated_at",
        )
        .bind(progress.id)
        .bind(progress.user_id)
        .bind(progress.course_id)
        .bind(progress.lesson_id)
        .bind(progress.percent)
        .bind(progress.started_at)
        .bind(progress.completed_at)
        .bind(progress.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}

pub struct PgCourseCertificateRepository(pub UnitOfWork);

#[derive(FromRow)]
struct CertificateRow {
    id: Uuid,
    user_id: Uuid,
    course_slug: String,
    issued_at: DateTime<Utc>,
    verification_hash: String,
    signed_payload: String,
}

impl From<CertificateRow> for CourseCertificate {
    fn from(row: CertificateRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            course_slug: row.course_slug,
            issued_at: row.issued_at,
            verification_hash: row.verification_hash,
            signed_payload: row.signed_payload,
        }
    }
}

#[async_trait]
impl CourseCertificateRepository for PgCourseCertificateRepository {
    async fn save(
        &self,
        certificate: CourseCertificate,
    ) -> Result<CourseCertificate, StorageError> {
        let query = sqlx::query(
            "INSERT INTO course_certificates (id, user_id, course_slug, issued_at,
                                              verification_hash, signed_payload)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (user_id, course_slug) DO NOTHING",
        )
        .bind(certificate.id)
        .bind(certificate.user_id)
        .bind(&certificate.course_slug)
        .bind(certificate.issued_at)
        .bind(&certificate.verification_hash)
        .bind(&certificate.signed_payload);
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        if inserted.rows_affected() == 1 {
            return Ok(certificate);
        }
        let earlier = self.of_learner(certificate.user_id, &certificate.course_slug);
        Ok(earlier.await?.unwrap_or(certificate))
    }

    async fn of_learner(
        &self,
        user_id: Uuid,
        course_slug: &str,
    ) -> Result<Option<CourseCertificate>, StorageError> {
        let query = sqlx::query_as::<_, CertificateRow>(
            "SELECT * FROM course_certificates WHERE user_id = $1 AND course_slug = $2",
        )
        .bind(user_id)
        .bind(course_slug);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        Ok(row.await?.map(CourseCertificate::from))
    }

    async fn get(&self, id: Uuid) -> Result<Option<CourseCertificate>, StorageError> {
        let query =
            sqlx::query_as::<_, CertificateRow>("SELECT * FROM course_certificates WHERE id = $1")
                .bind(id);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        Ok(row.await?.map(CourseCertificate::from))
    }
}
