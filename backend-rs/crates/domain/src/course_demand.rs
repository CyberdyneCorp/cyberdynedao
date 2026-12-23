//! Requests for courses that do not exist yet, clustered by topic to rank demand.

use std::sync::LazyLock;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum RequestSource {
    Typed,
    /// A scanned question matched no course.
    Scan,
    /// The chat agent answered something outside the catalogue.
    Agent,
}

#[derive(Debug, Clone)]
pub struct CourseRequestDraft {
    pub topic: String,
    pub source: RequestSource,
    pub subject: Option<String>,
    pub source_question_text: Option<String>,
    pub course_id: Option<String>,
    pub lesson_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CourseRequest {
    pub id: Uuid,
    pub user_id: Uuid,
    pub topic_key: String,
    pub created_at: DateTime<Utc>,
    pub details: CourseRequestDraft,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DemandCluster {
    pub topic_key: String,
    /// Topic and subject as worded in the latest request.
    pub topic: String,
    pub subject: Option<String>,
    pub count: i64,
    pub last_requested_at: DateTime<Utc>,
}

/// The clustering key: lowercase words, without punctuation. Stored, so it must stay stable.
pub fn normalize_topic(topic: &str) -> String {
    #[allow(clippy::unwrap_used, reason = "a constant pattern")]
    static SEPARATORS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\p{L}\p{N}_]+").unwrap());
    SEPARATORS
        .replace_all(&topic.to_lowercase(), " ")
        .trim()
        .to_owned()
}

impl CourseRequest {
    pub fn new(user_id: Uuid, details: CourseRequestDraft, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            topic_key: normalize_topic(&details.topic),
            created_at: now,
            details,
        }
    }
}

#[async_trait]
pub trait CourseRequestRepository: Send + Sync {
    async fn add(&self, request: &CourseRequest) -> Result<(), StorageError>;
    /// Most requested first, then most recent.
    async fn clusters(&self) -> Result<Vec<DemandCluster>, StorageError>;
}

#[cfg(test)]
mod tests {
    use super::normalize_topic;

    #[test]
    fn equivalent_topics_share_a_key() {
        for (topic, key) in [
            ("Linear Algebra: eigenvalues", "linear algebra eigenvalues"),
            (
                "  linear algebra   eigenvalues!! ",
                "linear algebra eigenvalues",
            ),
            ("Eigenvalues?", "eigenvalues"),
            ("snake_case C++/Go", "snake_case c go"),
            ("Álgebra x²", "álgebra x²"),
            // As in Python, a combining mark is not part of a word.
            ("हिन्दी", "ह न द"),
            ("?!", ""),
        ] {
            assert_eq!(normalize_topic(topic), key);
        }
    }
}
