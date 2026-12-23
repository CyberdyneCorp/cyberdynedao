use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::achievements::{AchievementRepository, LearnerMetrics};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

pub struct PgAchievementRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Metrics {
    course_certificates: i64,
    path_certificates: i64,
    quizzes_passed: i64,
    perfect_quizzes: i64,
    modules_completed: i64,
}

#[async_trait]
impl AchievementRepository for PgAchievementRepository {
    async fn metrics(&self, user_id: Uuid) -> Result<LearnerMetrics, StorageError> {
        let query = sqlx::query_as::<_, Metrics>(
            "SELECT
               (SELECT count(*) FROM course_certificates WHERE user_id = $1) AS course_certificates,
               (SELECT count(*) FROM certificates WHERE user_id = $1) AS path_certificates,
               (SELECT count(DISTINCT quiz_id) FROM quiz_attempts
                WHERE user_id = $1 AND passed) AS quizzes_passed,
               (SELECT count(DISTINCT quiz_id) FROM quiz_attempts
                WHERE user_id = $1 AND score = 100) AS perfect_quizzes,
               (SELECT count(*) FROM module_progress
                WHERE user_id = $1 AND percent = 100) AS modules_completed",
        )
        .bind(user_id);
        let row = self.0.run(async |db| query.fetch_one(db).await).await?;
        Ok(LearnerMetrics {
            // Finishing a course always earns its certificate.
            courses_completed: row.course_certificates,
            quizzes_passed: row.quizzes_passed,
            perfect_quizzes: row.perfect_quizzes,
            certificates_earned: row.course_certificates + row.path_certificates,
            modules_completed: row.modules_completed,
        })
    }

    async fn earned(&self, user_id: Uuid) -> Result<HashMap<String, DateTime<Utc>>, StorageError> {
        let query =
            sqlx::query_as("SELECT key, earned_at FROM user_achievements WHERE user_id = $1")
                .bind(user_id);
        let rows: Vec<_> = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().collect())
    }

    async fn record(
        &self,
        user_id: Uuid,
        keys: &[&str],
        earned_at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO user_achievements (id, user_id, key, earned_at)
             SELECT gen_random_uuid(), $1, key, $3 FROM unnest($2::text[]) AS key
             ON CONFLICT (user_id, key) DO NOTHING",
        )
        .bind(user_id)
        .bind(keys)
        .bind(earned_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}
