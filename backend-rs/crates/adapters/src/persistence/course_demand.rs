use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::course_demand::{CourseRequest, CourseRequestRepository, DemandCluster};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;

use crate::database::UnitOfWork;

pub struct PgCourseRequestRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    topic_key: String,
    topic: String,
    subject: Option<String>,
    count: i64,
    created_at: DateTime<Utc>,
}

#[async_trait]
impl CourseRequestRepository for PgCourseRequestRepository {
    async fn add(&self, request: &CourseRequest) -> Result<(), StorageError> {
        let details = &request.details;
        let query = sqlx::query(
            "INSERT INTO course_requests (id, user_id, topic, topic_key, subject, source,
                                          source_question_text, course_id, lesson_id, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(request.id)
        .bind(request.user_id)
        .bind(&details.topic)
        .bind(&request.topic_key)
        .bind(&details.subject)
        .bind(details.source.to_string())
        .bind(&details.source_question_text)
        .bind(&details.course_id)
        .bind(&details.lesson_id)
        .bind(request.created_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn clusters(&self) -> Result<Vec<DemandCluster>, StorageError> {
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM (
                 SELECT DISTINCT ON (topic_key) topic_key, topic, subject, created_at,
                        count(*) OVER (PARTITION BY topic_key) AS count
                 FROM course_requests ORDER BY topic_key, created_at DESC
             ) latest ORDER BY count DESC, created_at DESC",
        );
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let cluster = |row: Row| DemandCluster {
            topic_key: row.topic_key,
            topic: row.topic,
            subject: row.subject,
            count: row.count,
            last_requested_at: row.created_at,
        };
        Ok(rows.into_iter().map(cluster).collect())
    }
}
