//! A learner's badges, awarded the first time they are seen to be deserved.

use chrono::{SubsecRound, Utc};
use cyberdyne_domain::achievements::{AchievementRepository, AchievementStatus, evaluate};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

pub struct Award {
    pub statuses: Vec<AchievementStatus>,
    /// Whether something was recorded.
    pub is_new: bool,
}

pub async fn award(
    repository: &dyn AchievementRepository,
    user_id: Uuid,
) -> Result<Award, StorageError> {
    let metrics = repository.metrics(user_id).await?;
    let earned = repository.earned(user_id).await?;
    // Later reads answer what the database keeps, which is microseconds.
    let now = Utc::now().trunc_subsecs(6);
    let (statuses, newly_earned) = evaluate(&metrics, &earned, now);
    let is_new = !newly_earned.is_empty();
    if is_new {
        repository.record(user_id, &newly_earned, now).await?;
    }
    Ok(Award { statuses, is_new })
}
