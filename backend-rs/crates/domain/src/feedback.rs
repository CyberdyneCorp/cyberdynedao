//! Problem reports and feature requests from learners.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    Problem,
    Feature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum FeedbackStatus {
    New,
    Triaged,
    Closed,
}

/// What a learner sends, with optional references to what they were looking at.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedbackDraft {
    pub kind: FeedbackKind,
    pub message: String,
    pub course_id: Option<String>,
    pub lesson_id: Option<String>,
    pub app_version: Option<String>,
    pub platform: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Feedback {
    pub id: Uuid,
    pub user_id: Uuid,
    pub status: FeedbackStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub details: FeedbackDraft,
}

impl Feedback {
    pub fn new(user_id: Uuid, details: FeedbackDraft, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            status: FeedbackStatus::New,
            created_at: now,
            updated_at: now,
            details,
        }
    }
}

#[async_trait]
pub trait FeedbackRepository: Send + Sync {
    async fn add(&self, feedback: &Feedback) -> Result<(), StorageError>;
    /// Newest first.
    async fn list(
        &self,
        kind: Option<FeedbackKind>,
        status: Option<FeedbackStatus>,
    ) -> Result<Vec<Feedback>, StorageError>;
}
