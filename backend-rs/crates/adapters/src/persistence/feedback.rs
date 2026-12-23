use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::feedback::{
    Feedback, FeedbackDraft, FeedbackKind, FeedbackRepository, FeedbackStatus,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use super::known;
use crate::database::UnitOfWork;

pub struct PgFeedbackRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    user_id: Uuid,
    kind: String,
    status: String,
    message: String,
    course_id: Option<String>,
    lesson_id: Option<String>,
    app_version: Option<String>,
    platform: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<Row> for Feedback {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            status: known(&row.status)?,
            created_at: row.created_at,
            updated_at: row.updated_at,
            details: FeedbackDraft {
                kind: known(&row.kind)?,
                message: row.message,
                course_id: row.course_id,
                lesson_id: row.lesson_id,
                app_version: row.app_version,
                platform: row.platform,
            },
        })
    }
}

#[async_trait]
impl FeedbackRepository for PgFeedbackRepository {
    async fn add(&self, feedback: &Feedback) -> Result<(), StorageError> {
        let details = &feedback.details;
        let query = sqlx::query(
            "INSERT INTO feedback (id, user_id, kind, status, message, course_id, lesson_id,
                                   app_version, platform, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(feedback.id)
        .bind(feedback.user_id)
        .bind(details.kind.to_string())
        .bind(feedback.status.to_string())
        .bind(&details.message)
        .bind(&details.course_id)
        .bind(&details.lesson_id)
        .bind(&details.app_version)
        .bind(&details.platform)
        .bind(feedback.created_at)
        .bind(feedback.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn list(
        &self,
        kind: Option<FeedbackKind>,
        status: Option<FeedbackStatus>,
    ) -> Result<Vec<Feedback>, StorageError> {
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM feedback
             WHERE ($1::text IS NULL OR kind = $1) AND ($2::text IS NULL OR status = $2)
             ORDER BY created_at DESC",
        )
        .bind(kind.map(|kind| kind.to_string()))
        .bind(status.map(|status| status.to_string()));
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(Feedback::try_from).collect()
    }
}
