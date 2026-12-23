//! Study streaks and activity counts.

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::activity::{ActivityRepository, LearnerStats, local_day};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

/// The offsets in use around the world, in minutes: UTC-12 to UTC+14.
const MIN_OFFSET: i64 = -12 * 60;
const MAX_OFFSET: i64 = 14 * 60;

/// `offset_minutes` is how far the learner's clock is ahead of UTC, which decides their days.
pub async fn stats(
    repository: &dyn ActivityRepository,
    user_id: Uuid,
    offset_minutes: i64,
    now: DateTime<Utc>,
) -> Result<LearnerStats, StorageError> {
    let offset = TimeDelta::minutes(offset_minutes.clamp(MIN_OFFSET, MAX_OFFSET));
    let events = repository.of_learner(user_id).await?;
    Ok(LearnerStats::of(&events, local_day(now, offset), offset))
}
