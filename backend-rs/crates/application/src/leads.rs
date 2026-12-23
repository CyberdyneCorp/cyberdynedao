//! Receiving asks from the public, and triaging them.

use chrono::Utc;
use cyberdyne_domain::leads::{
    Ask, AskDraft, AskError, AskFilter, AskRepository, AskStatus, Captcha,
};
use uuid::Uuid;

const MAX_PAGE_SIZE: i64 = 200;

/// Any combination may be applied at once; each leaves its own event.
#[derive(Debug, Clone, Default)]
pub struct AskChanges {
    pub status: Option<AskStatus>,
    pub note: Option<String>,
    pub owner_user_id: Option<Uuid>,
}

/// Stores an ask from someone who passed the captcha. The caller notifies the team once the
/// ask is committed.
pub async fn submit(
    repository: &dyn AskRepository,
    captcha: &dyn Captcha,
    captcha_token: &str,
    remote_ip: Option<&str>,
    draft: AskDraft,
) -> Result<Ask, AskError> {
    captcha.verify(captcha_token, remote_ip).await?;
    let ask = Ask::new(draft, Utc::now());
    repository.save(&ask).await?;
    Ok(ask)
}

pub async fn list(
    repository: &dyn AskRepository,
    filter: AskFilter,
) -> Result<(Vec<Ask>, i64), AskError> {
    let filter = AskFilter {
        page: filter.page.max(1),
        page_size: filter.page_size.clamp(1, MAX_PAGE_SIZE),
        ..filter
    };
    repository.list(filter).await
}

pub async fn update(
    repository: &dyn AskRepository,
    id: Uuid,
    by: Uuid,
    changes: AskChanges,
) -> Result<Ask, AskError> {
    let mut ask = repository.get(id).await?;
    if let Some(note) = changes.note {
        ask.add_note(&note, by, Utc::now())?;
    }
    if let Some(owner) = changes.owner_user_id {
        ask.assign_owner(owner, by, Utc::now());
    }
    if let Some(status) = changes.status {
        ask.transition_to(status, by, Utc::now())?;
    }
    repository.save(&ask).await?;
    Ok(ask)
}
