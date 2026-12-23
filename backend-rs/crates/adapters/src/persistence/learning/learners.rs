use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::learning::{
    Certificate, Enrollment, LearnerRepository, LearningError, ModuleProgress,
};
use cyberdyne_domain::marketplace::PathEnroller;
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::known;

pub struct PgLearnerRepository(pub UnitOfWork);

#[derive(FromRow)]
struct EnrollmentRow {
    id: Uuid,
    user_id: Uuid,
    path_slug: String,
    started_at: DateTime<Utc>,
    status: String,
    due_at: Option<DateTime<Utc>>,
}

impl TryFrom<EnrollmentRow> for Enrollment {
    type Error = StorageError;

    fn try_from(row: EnrollmentRow) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            path_slug: row.path_slug,
            started_at: row.started_at,
            status: known(&row.status)?,
            due_at: row.due_at,
        })
    }
}

#[derive(FromRow)]
struct ProgressRow {
    id: Uuid,
    user_id: Uuid,
    module_slug: String,
    percent: i32,
    started_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

impl From<ProgressRow> for ModuleProgress {
    fn from(row: ProgressRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            module_slug: row.module_slug,
            percent: row.percent,
            started_at: row.started_at,
            completed_at: row.completed_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
struct CertificateRow {
    id: Uuid,
    user_id: Uuid,
    path_slug: String,
    issued_at: DateTime<Utc>,
    verification_hash: String,
    signed_payload: String,
}

impl From<CertificateRow> for Certificate {
    fn from(row: CertificateRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            path_slug: row.path_slug,
            issued_at: row.issued_at,
            verification_hash: row.verification_hash,
            signed_payload: row.signed_payload,
        }
    }
}

#[async_trait]
impl LearnerRepository for PgLearnerRepository {
    async fn enroll(&self, enrollment: Enrollment) -> Result<Enrollment, StorageError> {
        let query = sqlx::query(
            "INSERT INTO enrollments (id, user_id, path_slug, started_at, status, due_at)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (user_id, path_slug) DO NOTHING",
        )
        .bind(enrollment.id)
        .bind(enrollment.user_id)
        .bind(&enrollment.path_slug)
        .bind(enrollment.started_at)
        .bind(enrollment.status.to_string())
        .bind(enrollment.due_at);
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        if inserted.rows_affected() == 1 {
            return Ok(enrollment);
        }
        // A separate statement, which also sees the row of a request that just won the race.
        let query = sqlx::query_as::<_, EnrollmentRow>(
            "SELECT * FROM enrollments WHERE user_id = $1 AND path_slug = $2",
        )
        .bind(enrollment.user_id)
        .bind(&enrollment.path_slug);
        let earlier = self.0.run(async |db| query.fetch_one(db).await).await?;
        earlier.try_into()
    }

    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError> {
        let query = sqlx::query_as::<_, EnrollmentRow>(
            "SELECT * FROM enrollments WHERE user_id = $1 ORDER BY started_at DESC",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(Enrollment::try_from).collect()
    }

    async fn set_deadline(
        &self,
        user_id: Uuid,
        path_slug: &str,
        due_at: Option<DateTime<Utc>>,
    ) -> Result<Enrollment, LearningError> {
        let query = sqlx::query_as::<_, EnrollmentRow>(
            "UPDATE enrollments SET due_at = $3 WHERE user_id = $1 AND path_slug = $2
             RETURNING *",
        )
        .bind(user_id)
        .bind(path_slug)
        .bind(due_at);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        match row.await? {
            Some(row) => Ok(row.try_into()?),
            None => Err(LearningError::NotEnrolled {
                user_id,
                slug: path_slug.to_owned(),
            }),
        }
    }

    async fn progress(&self, user_id: Uuid) -> Result<Vec<ModuleProgress>, StorageError> {
        let query = sqlx::query_as::<_, ProgressRow>(
            "SELECT * FROM module_progress WHERE user_id = $1 ORDER BY started_at, id",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(ModuleProgress::from).collect())
    }

    async fn save_progress(
        &self,
        progress: ModuleProgress,
    ) -> Result<ModuleProgress, StorageError> {
        let query = sqlx::query_as::<_, ProgressRow>(
            "INSERT INTO module_progress (id, user_id, module_slug, percent, started_at,
                                          completed_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (user_id, module_slug) DO UPDATE
             SET percent = excluded.percent, completed_at = excluded.completed_at,
                 updated_at = excluded.updated_at
             RETURNING *",
        )
        .bind(progress.id)
        .bind(progress.user_id)
        .bind(progress.module_slug)
        .bind(progress.percent)
        .bind(progress.started_at)
        .bind(progress.completed_at)
        .bind(progress.updated_at);
        let row = self.0.run(async |db| query.fetch_one(db).await).await?;
        Ok(row.into())
    }

    async fn save_certificate(&self, certificate: &Certificate) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO certificates (id, user_id, path_slug, issued_at, verification_hash,
                                       signed_payload)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (user_id, path_slug) DO UPDATE
             SET issued_at = excluded.issued_at, verification_hash = excluded.verification_hash,
                 signed_payload = excluded.signed_payload",
        )
        .bind(certificate.id)
        .bind(certificate.user_id)
        .bind(&certificate.path_slug)
        .bind(certificate.issued_at)
        .bind(&certificate.verification_hash)
        .bind(&certificate.signed_payload);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn certificate(&self, id: Uuid) -> Result<Option<Certificate>, StorageError> {
        let query = sqlx::query_as::<_, CertificateRow>("SELECT * FROM certificates WHERE id = $1")
            .bind(id);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        Ok(row.await?.map(Certificate::from))
    }

    async fn certificates(&self, user_id: Uuid) -> Result<Vec<Certificate>, StorageError> {
        let query = sqlx::query_as::<_, CertificateRow>(
            "SELECT c.* FROM certificates c JOIN enrollments e USING (user_id, path_slug)
             WHERE user_id = $1 ORDER BY e.started_at DESC",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(Certificate::from).collect())
    }
}

/// Buyers of a training enrol exactly as learners do by themselves.
#[async_trait]
impl PathEnroller for PgLearnerRepository {
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let enrollment = Enrollment::new(user_id, path_slug, now);
        LearnerRepository::enroll(self, enrollment).await.map(drop)
    }
}
