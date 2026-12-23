#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use async_trait::async_trait;
use chrono::{TimeDelta, Utc};
use cyberdyne_application::activity;
use cyberdyne_domain::activity::{ActivityEvent, ActivityKind, ActivityRepository};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

struct Fixed(Vec<ActivityEvent>);

#[async_trait]
impl ActivityRepository for Fixed {
    async fn record(&self, _: &ActivityEvent) -> Result<(), StorageError> {
        unreachable!("not used here")
    }

    async fn of_learner(&self, _: Uuid) -> Result<Vec<ActivityEvent>, StorageError> {
        Ok(self.0.clone())
    }
}

#[tokio::test]
async fn impossible_offsets_are_brought_into_range() {
    let (user, now) = (Uuid::from_u128(1), Utc::now());
    let event = ActivityEvent::new(user, ActivityKind::CodeRun, None, now);
    for (offset, hours) in [(i64::MAX, 14), (i64::MIN, -12), (60, 1)] {
        let repository = Fixed(vec![event.clone()]);
        let stats = activity::stats(&repository, user, offset, now)
            .await
            .unwrap();
        let today = (now + TimeDelta::hours(hours)).date_naive();
        assert_eq!(
            (stats.last_active_on, stats.streaks.current),
            (Some(today), 1)
        );
    }
}
