use async_trait::async_trait;
use cyberdyne_domain::quota::{UsageBucket, UsageCounters};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use crate::database::UnitOfWork;

pub struct PgUsageCounters(pub UnitOfWork);

#[async_trait]
impl UsageCounters for PgUsageCounters {
    async fn increment(
        &self,
        bucket: &UsageBucket,
        limit: Option<i64>,
    ) -> Result<Option<i64>, StorageError> {
        // One statement, so parallel requests cannot both take the last use.
        let query = sqlx::query_scalar::<_, i32>(
            "INSERT INTO usage_counters (id, user_id, meter, period_key, count)
             SELECT $1, $2, $3, $4, 1 WHERE $5::bigint IS NULL OR $5 > 0
             ON CONFLICT (user_id, meter, period_key)
             DO UPDATE SET count = usage_counters.count + 1
             WHERE $5 IS NULL OR usage_counters.count < $5
             RETURNING count",
        )
        .bind(Uuid::new_v4())
        .bind(bucket.user_id)
        .bind(bucket.meter.as_str())
        .bind(&bucket.period_key)
        .bind(limit);
        let count = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        Ok(count.map(i64::from))
    }

    async fn decrement(&self, bucket: &UsageBucket) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE usage_counters SET count = count - 1
             WHERE user_id = $1 AND meter = $2 AND period_key = $3 AND count > 0",
        )
        .bind(bucket.user_id)
        .bind(bucket.meter.as_str())
        .bind(&bucket.period_key);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn reset(&self, bucket: &UsageBucket) -> Result<bool, StorageError> {
        let query = sqlx::query_scalar::<_, i32>(
            "DELETE FROM usage_counters
             WHERE user_id = $1 AND meter = $2 AND period_key = $3 RETURNING count",
        )
        .bind(bucket.user_id)
        .bind(bucket.meter.as_str())
        .bind(&bucket.period_key);
        let cleared = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        // A use that was given back leaves a zero behind.
        Ok(cleared.is_some_and(|count| count > 0))
    }
}
