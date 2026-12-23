//! A user's recorded meetings, kept by Cyberflies. Calls carry the user's own token, so they
//! only ever reach that user's recordings.

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq)]
pub struct MeetingSummary {
    pub id: String,
    pub headline: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeetingDetail {
    pub id: String,
    pub headline: String,
    pub r#abstract: String,
    pub bullets: Vec<String>,
    pub transcript: String,
    pub status: String,
    pub created_at: String,
    pub word_count: i64,
    pub duration_seconds: Option<f64>,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct MeetingsError(pub String);

#[async_trait]
pub trait Meetings: Send + Sync {
    /// Asks Cyberflies' own agent, which searches the transcripts.
    async fn ask(&self, question: &str, bearer: Option<&str>) -> Result<String, MeetingsError>;
    async fn list(&self, bearer: Option<&str>) -> Result<Vec<MeetingSummary>, MeetingsError>;
    /// `None` when there is no such meeting.
    async fn get(
        &self,
        id: &str,
        bearer: Option<&str>,
    ) -> Result<Option<MeetingDetail>, MeetingsError>;
}
