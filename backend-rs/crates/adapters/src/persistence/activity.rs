use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::activity::{ActivityEvent, ActivityRepository};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use super::known;
use crate::database::UnitOfWork;

pub struct PgActivityRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    user_id: Uuid,
    kind: String,
    r#ref: Option<String>,
    occurred_at: DateTime<Utc>,
}

impl TryFrom<Row> for ActivityEvent {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            kind: known(&row.kind)?,
            reference: row.r#ref,
            occurred_at: row.occurred_at,
        })
    }
}

#[async_trait]
impl ActivityRepository for PgActivityRepository {
    async fn record(&self, event: &ActivityEvent) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO activity_events (id, user_id, kind, ref, occurred_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(event.id)
        .bind(event.user_id)
        .bind(event.kind.to_string())
        .bind(&event.reference)
        .bind(event.occurred_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn of_learner(&self, user_id: Uuid) -> Result<Vec<ActivityEvent>, StorageError> {
        let query = sqlx::query_as::<_, Row>("SELECT * FROM activity_events WHERE user_id = $1")
            .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(ActivityEvent::try_from).collect()
    }
}
