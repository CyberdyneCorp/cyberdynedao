//! Conversations with a language model: sessions, messages, and the ports that serve them.

pub mod attachments;
pub mod llm;
pub mod toolbox;

use async_trait::async_trait;
use chrono::{DateTime, DurationRound, TimeDelta, Utc};
use serde_json::Value;
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;
use attachments::{AttachmentRef, ExtractionError};
use llm::{LlmResponse, ProviderError, ToolCall};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum ChatRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub id: Uuid,
    pub session_id: Uuid,
    pub role: ChatRole,
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    /// Set on `Tool` messages: the call they answer.
    pub tool_call_id: Option<String>,
    pub tokens_in: i64,
    pub tokens_out: i64,
    pub model: Option<String>,
    pub attachments: Vec<AttachmentRef>,
    /// See [`LlmResponse::provider_output`]. Never stored.
    pub provider_output: Vec<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatSession {
    pub id: Uuid,
    /// `None` for anonymous visitors.
    pub user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    #[error("no chat session with id={0}")]
    SessionNotFound(Uuid),
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Extraction(#[from] ExtractionError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Position of a message in its session: history is ordered by this pair.
pub type MessageKey = (DateTime<Utc>, Uuid);

impl ChatSession {
    pub fn new(user_id: Option<Uuid>, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            created_at: to_microseconds(now),
        }
    }

    /// A user's session is theirs alone. An anonymous one has no owner, so its unguessable id
    /// is the key. A refusal reads like a missing session, so it does not confirm the id.
    pub fn ensure_opens_for(&self, caller: Option<Uuid>) -> Result<(), ChatError> {
        if self.user_id.is_some() && self.user_id != caller {
            return Err(ChatError::SessionNotFound(self.id));
        }
        Ok(())
    }
}

impl ChatMessage {
    fn new(session_id: Uuid, role: ChatRole, content: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            session_id,
            role,
            content,
            tool_calls: Vec::new(),
            tool_call_id: None,
            tokens_in: 0,
            tokens_out: 0,
            model: None,
            attachments: Vec::new(),
            provider_output: Vec::new(),
            created_at: to_microseconds(Utc::now()),
        }
    }

    pub fn user(session_id: Uuid, content: &str, attachments: Vec<AttachmentRef>) -> Self {
        Self {
            attachments,
            ..Self::new(session_id, ChatRole::User, content.to_owned())
        }
    }

    pub fn assistant(session_id: Uuid, response: LlmResponse) -> Self {
        Self {
            tool_calls: response.tool_calls,
            tokens_in: response.tokens_in,
            tokens_out: response.tokens_out,
            model: Some(response.model),
            provider_output: response.provider_output,
            ..Self::new(session_id, ChatRole::Assistant, response.content)
        }
    }

    pub fn tool(session_id: Uuid, call_id: &str, content: String) -> Self {
        Self {
            tool_call_id: Some(call_id.to_owned()),
            ..Self::new(session_id, ChatRole::Tool, content)
        }
    }

    pub fn key(&self) -> MessageKey {
        (self.created_at, self.id)
    }

    /// Messages of one turn can be created within the same microsecond, but must stay in order.
    pub fn placed_after(mut self, previous: Option<&ChatMessage>) -> Self {
        if let Some(previous) = previous.filter(|previous| self.created_at <= previous.created_at) {
            self.created_at = previous.created_at + TimeDelta::microseconds(1);
        }
        self
    }
}

/// The database keeps microseconds, so a message must read back as it was returned.
fn to_microseconds(moment: DateTime<Utc>) -> DateTime<Utc> {
    moment
        .duration_trunc(TimeDelta::microseconds(1))
        .unwrap_or(moment)
}

/// Every call is complete on its own: nothing stays open while a model is thinking.
#[async_trait]
pub trait ChatRepository: Send + Sync {
    async fn save_session(&self, session: &ChatSession) -> Result<(), ChatError>;

    /// Fails with [`ChatError::SessionNotFound`].
    async fn get_session(&self, id: Uuid) -> Result<ChatSession, ChatError>;

    /// Stores the messages, all or none.
    async fn append(&self, messages: &[ChatMessage]) -> Result<(), ChatError>;

    /// Oldest first. A limit keeps the newest messages, of those older than `before`.
    async fn list_messages(
        &self,
        session_id: Uuid,
        limit: Option<i64>,
        before: Option<MessageKey>,
    ) -> Result<Vec<ChatMessage>, ChatError>;
}
