#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_application::leads::{self, AskChanges};
use cyberdyne_domain::leads::{
    Ask, AskDraft, AskError, AskEventKind, AskFilter, AskRepository, AskStatus, Captcha,
    CaptchaError,
};
use uuid::Uuid;

const EDITOR: Uuid = Uuid::from_u128(1);

/// Remembers what it was asked to save and list.
#[derive(Default)]
struct InMemory {
    asks: Mutex<HashMap<Uuid, Ask>>,
    listed: Mutex<Option<AskFilter>>,
}

impl InMemory {
    fn holding(ask: &Ask) -> Self {
        let repository = Self::default();
        repository.asks.lock().unwrap().insert(ask.id, ask.clone());
        repository
    }
}

#[async_trait]
impl AskRepository for InMemory {
    async fn save(&self, ask: &Ask) -> Result<(), AskError> {
        self.asks.lock().unwrap().insert(ask.id, ask.clone());
        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<Ask, AskError> {
        let found = self.asks.lock().unwrap().get(&id).cloned();
        found.ok_or(AskError::NotFound(id))
    }

    async fn list(&self, filter: AskFilter) -> Result<(Vec<Ask>, i64), AskError> {
        *self.listed.lock().unwrap() = Some(filter);
        Ok((Vec::new(), 0))
    }
}

/// Accepts only the token "ok", from one address.
struct Guard;

#[async_trait]
impl Captcha for Guard {
    async fn verify(&self, token: &str, remote_ip: Option<&str>) -> Result<(), CaptchaError> {
        assert_eq!(remote_ip, Some("1.2.3.4"));
        match token {
            "ok" => Ok(()),
            _ => Err(CaptchaError("rejected by fake".to_owned())),
        }
    }
}

#[tokio::test]
async fn asks_are_stored_only_past_the_captcha() {
    let repository = InMemory::default();
    let submit = |token| {
        let draft = AskDraft::default();
        leads::submit(&repository, &Guard, token, Some("1.2.3.4"), draft)
    };
    let refused = submit("bad").await.unwrap_err();
    assert_eq!(refused.to_string(), "captcha rejected: rejected by fake");
    assert!(repository.asks.lock().unwrap().is_empty());
    let ask = submit("ok").await.unwrap();
    assert_eq!(repository.get(ask.id).await.unwrap(), ask);
}

#[tokio::test]
async fn listing_bounds_the_page() {
    let repository = InMemory::default();
    for (page, page_size, expected) in [(0, 0, (1, 1)), (3, 1000, (3, 200)), (2, 50, (2, 50))] {
        let filter = AskFilter {
            page,
            page_size,
            ..AskFilter::default()
        };
        leads::list(&repository, filter).await.unwrap();
        let used = repository.listed.lock().unwrap().take().unwrap();
        assert_eq!((used.page, used.page_size), expected);
    }
}

#[tokio::test]
async fn one_update_may_change_everything() {
    let ask = Ask::new(AskDraft::default(), Utc::now());
    let (repository, owner) = (InMemory::holding(&ask), Uuid::from_u128(2));
    let changes = AskChanges {
        status: Some(AskStatus::Triaged),
        note: Some("initial triage".to_owned()),
        owner_user_id: Some(owner),
    };
    let updated = leads::update(&repository, ask.id, EDITOR, changes)
        .await
        .unwrap();
    assert_eq!(updated.status, AskStatus::Triaged);
    assert_eq!(updated.owner_user_id, Some(owner));
    assert_eq!(updated.notes_md, "initial triage");
    let kinds: Vec<_> = updated.events.iter().map(|event| event.kind).collect();
    assert_eq!(
        kinds,
        [
            AskEventKind::Created,
            AskEventKind::NoteAdded,
            AskEventKind::OwnerAssigned,
            AskEventKind::StatusChanged
        ]
    );
    assert_eq!(repository.get(ask.id).await.unwrap(), updated);
}

#[tokio::test]
async fn a_refused_update_stores_nothing() {
    let ask = Ask::new(AskDraft::default(), Utc::now());
    let repository = InMemory::holding(&ask);
    let changes = AskChanges {
        status: Some(AskStatus::New),
        note: Some("lost".to_owned()),
        ..AskChanges::default()
    };
    let refused = leads::update(&repository, ask.id, EDITOR, changes).await;
    assert!(matches!(refused, Err(AskError::Transition(_))));
    assert_eq!(repository.get(ask.id).await.unwrap(), ask);

    let missing = leads::update(&repository, EDITOR, EDITOR, AskChanges::default()).await;
    assert!(matches!(missing, Err(AskError::NotFound(_))));
}
