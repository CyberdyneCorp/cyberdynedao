//! Charging and clearing metered use.

use chrono::{DateTime, Utc};
use cyberdyne_domain::quota::{
    FreeLimits, QuotaDecision, QuotaError, QuotaMeter, UsageBucket, UsageCounters,
};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

/// Counts one use, or fails without counting when the user's cap is reached.
///
/// Charge and commit before the costly work, so that parallel requests cannot pass the cap
/// together, and give the use back with [`UsageCounters::decrement`] if the work fails.
pub async fn charge(
    counters: &dyn UsageCounters,
    free_limits: &FreeLimits,
    user_id: Uuid,
    meter: QuotaMeter,
    is_pro: bool,
    now: DateTime<Utc>,
) -> Result<QuotaDecision, QuotaError> {
    let policy = meter.policy();
    let limit = if is_pro {
        policy.pro_limit
    } else {
        Some(free_limits.of(meter))
    };
    let bucket = UsageBucket::at(user_id, meter, now);
    let reset_at = policy.period.reset_at(now);
    match (counters.increment(&bucket, limit).await?, limit) {
        (None, Some(limit)) => Err(QuotaError::Exceeded {
            meter,
            is_pro,
            limit,
            reset_at,
        }),
        (used, limit) => Ok(QuotaDecision {
            bucket,
            limit,
            remaining: limit.map(|limit| (limit - used.unwrap_or(0)).max(0)),
            reset_at,
        }),
    }
}

/// Clears the user's current period for one meter, or for all. Returns those that had any use.
pub async fn reset(
    counters: &dyn UsageCounters,
    user_id: Uuid,
    meter: Option<QuotaMeter>,
    now: DateTime<Utc>,
) -> Result<Vec<QuotaMeter>, StorageError> {
    let mut cleared = Vec::new();
    for candidate in QuotaMeter::ALL {
        if meter.is_none_or(|only| only == candidate)
            && counters
                .reset(&UsageBucket::at(user_id, candidate, now))
                .await?
        {
            cleared.push(candidate);
        }
    }
    Ok(cleared)
}
