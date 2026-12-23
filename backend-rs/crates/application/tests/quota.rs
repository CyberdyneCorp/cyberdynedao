#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_application::quota;
use cyberdyne_domain::quota::{
    FreeLimits, QuotaDecision, QuotaError, QuotaMeter, UsageBucket, UsageCounters,
};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

const USER: Uuid = Uuid::from_u128(7);

#[derive(Default)]
struct Counters(Mutex<HashMap<UsageBucket, i64>>);

#[async_trait]
impl UsageCounters for Counters {
    async fn increment(
        &self,
        bucket: &UsageBucket,
        limit: Option<i64>,
    ) -> Result<Option<i64>, StorageError> {
        let mut counts = self.0.lock().unwrap();
        let count = counts.entry(bucket.clone()).or_default();
        if limit.is_some_and(|limit| *count >= limit) {
            return Ok(None);
        }
        *count += 1;
        Ok(Some(*count))
    }

    async fn decrement(&self, bucket: &UsageBucket) -> Result<(), StorageError> {
        *self.0.lock().unwrap().entry(bucket.clone()).or_default() -= 1;
        Ok(())
    }

    async fn reset(&self, bucket: &UsageBucket) -> Result<bool, StorageError> {
        let removed = self.0.lock().unwrap().remove(bucket);
        Ok(removed.is_some_and(|count| count > 0))
    }
}

impl Counters {
    fn with(meter: QuotaMeter, count: i64) -> Self {
        let counters = Self::default();
        let bucket = UsageBucket::at(USER, meter, now());
        counters.0.lock().unwrap().insert(bucket, count);
        counters
    }

    fn count(&self, meter: QuotaMeter) -> i64 {
        let bucket = UsageBucket::at(USER, meter, now());
        self.0
            .lock()
            .unwrap()
            .get(&bucket)
            .copied()
            .unwrap_or_default()
    }

    async fn charge(&self, meter: QuotaMeter, is_pro: bool) -> Result<QuotaDecision, QuotaError> {
        self.charge_with(FreeLimits::default(), meter, is_pro).await
    }

    async fn charge_with(
        &self,
        limits: FreeLimits,
        meter: QuotaMeter,
        is_pro: bool,
    ) -> Result<QuotaDecision, QuotaError> {
        quota::charge(self, &limits, USER, meter, is_pro, now()).await
    }
}

fn now() -> DateTime<Utc> {
    "2026-06-15T12:00:00Z".parse().unwrap()
}

/// Whether the user had Pro, the cap, and the reset time.
fn refusal(result: Result<QuotaDecision, QuotaError>) -> (bool, i64, String) {
    match result {
        Err(QuotaError::Exceeded {
            is_pro,
            limit,
            reset_at,
            ..
        }) => (is_pro, limit, reset_at.to_rfc3339()),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[tokio::test]
async fn free_users_stop_at_the_cap() {
    let counters = Counters::default();
    for used in 1..=10 {
        let decision = counters
            .charge(QuotaMeter::TutorMessages, false)
            .await
            .unwrap();
        assert_eq!(decision.limit, Some(10));
        assert_eq!(decision.remaining, Some(10 - used));
    }
    let blocked = counters.charge(QuotaMeter::TutorMessages, false).await;
    assert_eq!(
        refusal(blocked),
        (false, 10, "2026-07-01T00:00:00+00:00".to_owned())
    );
}

#[tokio::test]
async fn a_refused_use_is_not_counted() {
    let counters = Counters::with(QuotaMeter::Scans, 5);
    refusal(counters.charge(QuotaMeter::Scans, false).await);
    assert_eq!(counters.count(QuotaMeter::Scans), 5);
}

#[tokio::test]
async fn pro_users_stop_at_the_fair_use_cap() {
    let counters = Counters::with(QuotaMeter::TutorMessages, 500);
    let (is_pro, limit, _) = refusal(counters.charge(QuotaMeter::TutorMessages, true).await);
    assert_eq!((is_pro, limit), (true, 500));
}

#[tokio::test]
async fn pro_users_run_code_without_limit_but_counted() {
    let counters = Counters::with(QuotaMeter::CodeRuns, 10_000);
    let decision = counters.charge(QuotaMeter::CodeRuns, true).await.unwrap();
    assert_eq!((decision.limit, decision.remaining), (None, None));
    assert_eq!(counters.count(QuotaMeter::CodeRuns), 10_001);
}

#[tokio::test]
async fn free_code_runs_reset_daily() {
    let counters = Counters::with(QuotaMeter::CodeRuns, 20);
    let (_, limit, reset) = refusal(counters.charge(QuotaMeter::CodeRuns, false).await);
    assert_eq!((limit, reset.as_str()), (20, "2026-06-16T00:00:00+00:00"));
}

#[tokio::test]
async fn configuration_overrides_the_free_cap() {
    let limits = FreeLimits {
        tutor_messages: Some(3),
        ..FreeLimits::default()
    };
    let counters = Counters::with(QuotaMeter::TutorMessages, 2);
    let charge = || counters.charge_with(limits, QuotaMeter::TutorMessages, false);
    assert_eq!(charge().await.unwrap().remaining, Some(0));
    assert_eq!(refusal(charge().await).1, 3);
    let scans = counters.charge_with(limits, QuotaMeter::Scans, false).await;
    assert_eq!(scans.unwrap().limit, Some(5));
}

#[tokio::test]
async fn a_reset_meter_is_usable_again() {
    let counters = Counters::with(QuotaMeter::TutorMessages, 10);
    refusal(counters.charge(QuotaMeter::TutorMessages, false).await);
    let meter = Some(QuotaMeter::TutorMessages);
    let cleared = quota::reset(&counters, USER, meter, now()).await.unwrap();
    assert_eq!(cleared, [QuotaMeter::TutorMessages]);
    let decision = counters.charge(QuotaMeter::TutorMessages, false).await;
    assert_eq!(decision.unwrap().remaining, Some(9));
}

#[tokio::test]
async fn resetting_all_meters_reports_only_the_used_ones() {
    let counters = Counters::with(QuotaMeter::TutorMessages, 1);
    let cleared = quota::reset(&counters, USER, None, now()).await.unwrap();
    assert_eq!(cleared, [QuotaMeter::TutorMessages]);
    let again = quota::reset(&counters, USER, None, now()).await.unwrap();
    assert!(again.is_empty());
}
