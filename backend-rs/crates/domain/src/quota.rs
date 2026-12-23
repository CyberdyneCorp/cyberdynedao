//! Caps on the features that cost money to serve.
//!
//! Users without Pro stop at a free cap and are shown the paywall. Pro users stop at a higher
//! fair-use cap, or never. The Pro entitlement itself belongs to CyberdyneAuth.

use async_trait::async_trait;
use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuotaMeter {
    /// Chat turns.
    TutorMessages,
    /// Runs of lesson code.
    CodeRuns,
    /// Scan-to-Learn uploads.
    Scans,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaPeriod {
    Daily,
    Monthly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterPolicy {
    pub period: QuotaPeriod,
    pub free_limit: i64,
    /// `None` is unlimited.
    pub pro_limit: Option<i64>,
}

impl QuotaMeter {
    pub const ALL: [Self; 3] = [Self::TutorMessages, Self::CodeRuns, Self::Scans];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TutorMessages => "tutor_messages",
            Self::CodeRuns => "code_runs",
            Self::Scans => "scans",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|meter| meter.as_str() == text)
    }

    pub fn policy(self) -> MeterPolicy {
        let (period, free_limit, pro_limit) = match self {
            Self::TutorMessages => (QuotaPeriod::Monthly, 10, Some(500)),
            Self::CodeRuns => (QuotaPeriod::Daily, 20, None),
            Self::Scans => (QuotaPeriod::Monthly, 5, Some(200)),
        };
        MeterPolicy {
            period,
            free_limit,
            pro_limit,
        }
    }
}

impl QuotaPeriod {
    /// Names the counter for the period containing `now`: `2026-06-15` or `2026-06`.
    pub fn key(self, now: DateTime<Utc>) -> String {
        let format = match self {
            Self::Daily => "%Y-%m-%d",
            Self::Monthly => "%Y-%m",
        };
        now.format(format).to_string()
    }

    /// When the next period starts, in UTC.
    pub fn reset_at(self, now: DateTime<Utc>) -> DateTime<Utc> {
        let today = now.date_naive();
        let next = match self {
            Self::Daily => today.checked_add_days(Days::new(1)),
            Self::Monthly => today
                .with_day(1)
                .and_then(|first| first.checked_add_months(Months::new(1))),
        };
        next.unwrap_or(NaiveDate::MAX)
            .and_time(chrono::NaiveTime::MIN)
            .and_utc()
    }
}

/// Free caps raised or lowered by configuration; `None` keeps the policy's own.
#[derive(Debug, Clone, Copy, Default)]
pub struct FreeLimits {
    pub tutor_messages: Option<i64>,
    pub code_runs: Option<i64>,
    pub scans: Option<i64>,
}

impl FreeLimits {
    pub fn of(&self, meter: QuotaMeter) -> i64 {
        match meter {
            QuotaMeter::TutorMessages => self.tutor_messages,
            QuotaMeter::CodeRuns => self.code_runs,
            QuotaMeter::Scans => self.scans,
        }
        .unwrap_or(meter.policy().free_limit)
    }
}

/// One counter: a user's use of a meter in one period.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UsageBucket {
    pub user_id: Uuid,
    pub meter: QuotaMeter,
    pub period_key: String,
}

impl UsageBucket {
    pub fn at(user_id: Uuid, meter: QuotaMeter, now: DateTime<Utc>) -> Self {
        Self {
            user_id,
            meter,
            period_key: meter.policy().period.key(now),
        }
    }
}

/// An allowed use, already counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotaDecision {
    pub bucket: UsageBucket,
    /// `None` when unlimited, as is `remaining`.
    pub limit: Option<i64>,
    pub remaining: Option<i64>,
    pub reset_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum QuotaError {
    /// The cap was reached; nothing was counted.
    #[error("{} quota of {limit} reached; resets at {reset_at}", meter.as_str())]
    Exceeded {
        meter: QuotaMeter,
        is_pro: bool,
        limit: i64,
        reset_at: DateTime<Utc>,
    },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[async_trait]
pub trait UsageCounters: Send + Sync {
    /// Atomically counts one use and returns the new count, or `None`, counting nothing, when
    /// the count is already at `limit`.
    async fn increment(
        &self,
        bucket: &UsageBucket,
        limit: Option<i64>,
    ) -> Result<Option<i64>, StorageError>;
    /// Takes back one use.
    async fn decrement(&self, bucket: &UsageBucket) -> Result<(), StorageError>;
    /// Clears the counter; whether there was any use to clear.
    async fn reset(&self, bucket: &UsageBucket) -> Result<bool, StorageError>;
}
