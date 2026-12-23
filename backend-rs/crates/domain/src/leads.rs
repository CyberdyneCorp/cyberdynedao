//! Asks: messages from prospects, triaged by the team. Every change leaves an event.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Display, EnumString, Serialize, Deserialize,
)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AskChannel {
    #[default]
    ContactForm,
    MarketplaceServiceInquiry,
    ChatAgentHandoff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AskStatus {
    New,
    Triaged,
    InProgress,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AskEventKind {
    Created,
    StatusChanged,
    NoteAdded,
    OwnerAssigned,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AskEvent {
    pub id: Uuid,
    pub kind: AskEventKind,
    pub by_user_id: Option<Uuid>,
    pub payload: Value,
    pub at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    pub id: Uuid,
    pub channel: AskChannel,
    pub name: String,
    pub email: String,
    pub body: String,
    pub product_slug: Option<String>,
    pub source_url: Option<String>,
    pub status: AskStatus,
    pub owner_user_id: Option<Uuid>,
    pub notes_md: String,
    pub created_at: DateTime<Utc>,
    /// Oldest first. Lists leave it empty.
    pub events: Vec<AskEvent>,
}

#[derive(Debug, Clone, Default)]
pub struct AskDraft {
    pub channel: AskChannel,
    pub name: String,
    pub email: String,
    pub body: String,
    pub product_slug: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AskFilter {
    pub status: Option<AskStatus>,
    pub channel: Option<String>,
    /// Case-insensitive substring of the name, email or body.
    pub query: Option<String>,
    pub page: i64,
    pub page_size: i64,
}

/// Why a captcha token was not accepted.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct CaptchaError(pub String);

#[derive(Debug, thiserror::Error)]
pub enum AskError {
    #[error("no ask with id={0}")]
    NotFound(Uuid),
    #[error("{0}")]
    Transition(String),
    #[error("captcha rejected: {0}")]
    Captcha(#[from] CaptchaError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl AskStatus {
    pub fn can_become(self, target: Self) -> bool {
        use AskStatus::{Closed, InProgress, New, Triaged};
        matches!(
            (self, target),
            (New, Triaged | InProgress | Closed)
                | (Triaged, InProgress | Closed)
                | (InProgress, Closed | Triaged)
                | (Closed, InProgress)
        )
    }
}

impl Ask {
    pub fn new(draft: AskDraft, now: DateTime<Utc>) -> Self {
        let created = json!({
            "channel": draft.channel.to_string(),
            "source_url": draft.source_url,
        });
        let mut ask = Self {
            id: Uuid::new_v4(),
            channel: draft.channel,
            name: draft.name.trim().to_owned(),
            email: draft.email.trim().to_owned(),
            body: draft.body.trim().to_owned(),
            product_slug: draft.product_slug,
            source_url: draft.source_url,
            status: AskStatus::New,
            owner_user_id: None,
            notes_md: String::new(),
            created_at: now,
            events: Vec::new(),
        };
        ask.record(AskEventKind::Created, None, created, now);
        ask
    }

    pub fn transition_to(
        &mut self,
        target: AskStatus,
        by: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), AskError> {
        let current = self.status;
        if target == current {
            return Err(AskError::Transition(format!("already {current}")));
        }
        if !current.can_become(target) {
            let problem = format!("cannot transition {current} -> {target}");
            return Err(AskError::Transition(problem));
        }
        self.status = target;
        let change = json!({ "from": current.to_string(), "to": target.to_string() });
        self.record(AskEventKind::StatusChanged, Some(by), change, now);
        Ok(())
    }

    pub fn add_note(&mut self, text: &str, by: Uuid, now: DateTime<Utc>) -> Result<(), AskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(AskError::Transition("note text cannot be empty".to_owned()));
        }
        self.notes_md = if self.notes_md.is_empty() {
            text.to_owned()
        } else {
            format!("{}\n\n---\n\n{text}", self.notes_md.trim_end())
        };
        self.record(
            AskEventKind::NoteAdded,
            Some(by),
            json!({ "text": text }),
            now,
        );
        Ok(())
    }

    pub fn assign_owner(&mut self, owner: Uuid, by: Uuid, now: DateTime<Utc>) {
        self.owner_user_id = Some(owner);
        let assignment = json!({ "owner_user_id": owner });
        self.record(AskEventKind::OwnerAssigned, Some(by), assignment, now);
    }

    fn record(&mut self, kind: AskEventKind, by: Option<Uuid>, payload: Value, at: DateTime<Utc>) {
        self.events.push(AskEvent {
            id: Uuid::new_v4(),
            kind,
            by_user_id: by,
            payload,
            at,
        });
    }
}

#[async_trait]
pub trait AskRepository: Send + Sync {
    /// Inserts the ask, or updates its status, owner and notes. Adds the events it lacks.
    async fn save(&self, ask: &Ask) -> Result<(), AskError>;
    async fn get(&self, id: Uuid) -> Result<Ask, AskError>;
    /// One page, newest first, and the total.
    async fn list(&self, filter: AskFilter) -> Result<(Vec<Ask>, i64), AskError>;
}

#[async_trait]
pub trait Captcha: Send + Sync {
    async fn verify(&self, token: &str, remote_ip: Option<&str>) -> Result<(), CaptchaError>;
}
