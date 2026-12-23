//! Paging backwards through a session.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use chrono::DateTime;
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository, MessageKey};
use cyberdyne_domain::text::iso_timestamp;
use uuid::Uuid;

const MAX_PAGE: i64 = 200;

pub struct HistoryPage {
    /// Oldest first.
    pub messages: Vec<ChatMessage>,
    /// Continues with older messages.
    pub next_cursor: Option<String>,
}

/// Without a limit, the whole history.
pub async fn history(
    repository: &dyn ChatRepository,
    session_id: Uuid,
    caller: Option<Uuid>,
    limit: Option<i64>,
    before: Option<&str>,
) -> Result<HistoryPage, ChatError> {
    let session = repository.get_session(session_id).await?;
    session.ensure_opens_for(caller)?;
    let Some(limit) = limit else {
        let messages = repository.list_messages(session_id, None, None).await?;
        return Ok(HistoryPage {
            messages,
            next_cursor: None,
        });
    };
    let limit = limit.clamp(1, MAX_PAGE);
    // One extra message tells whether older ones remain.
    let mut messages = repository
        .list_messages(session_id, Some(limit + 1), before.and_then(decode))
        .await?;
    let extra = messages.len().saturating_sub(limit as usize);
    messages.drain(..extra);
    let next_cursor = messages
        .first()
        .filter(|_| extra > 0)
        .map(|oldest| encode(oldest.key()));
    Ok(HistoryPage {
        messages,
        next_cursor,
    })
}

fn encode((created_at, id): MessageKey) -> String {
    URL_SAFE.encode(format!("{}\0{id}", iso_timestamp(&created_at)))
}

/// An unreadable cursor is ignored, which restarts from the newest message.
fn decode(cursor: &str) -> Option<MessageKey> {
    let raw = String::from_utf8(URL_SAFE.decode(cursor).ok()?).ok()?;
    let (created_at, id) = raw.split_once('\0')?;
    let created_at = DateTime::parse_from_rfc3339(created_at).ok()?;
    Some((created_at.to_utc(), Uuid::parse_str(id).ok()?))
}
