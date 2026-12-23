//! What a learner marked as a favorite, and what they opened lately. Private to them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize, Deserialize)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum BookmarkKind {
    Course,
    Lesson,
    Note,
}

/// A favorite or a recent view. A user has at most one of each per item.
#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: BookmarkKind,
    /// Slug or id of the item.
    pub reference: String,
    /// When it was added, or last viewed.
    pub at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum BookmarkError {
    #[error("favorite {0} not found")]
    FavoriteNotFound(Uuid),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Bookmark {
    pub fn new(user_id: Uuid, kind: BookmarkKind, reference: String, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            kind,
            reference,
            at: now,
        }
    }
}

#[async_trait]
pub trait BookmarkRepository: Send + Sync {
    /// Returns the favorite the user already had for the item, if any.
    async fn add_favorite(&self, favorite: Bookmark) -> Result<Bookmark, BookmarkError>;
    /// Newest first.
    async fn list_favorites(&self, user_id: Uuid) -> Result<Vec<Bookmark>, BookmarkError>;
    /// Someone else's favorite is reported as missing.
    async fn remove_favorite(&self, user_id: Uuid, id: Uuid) -> Result<(), BookmarkError>;
    /// Viewing an item again moves its entry to the new time.
    async fn record_view(&self, view: Bookmark) -> Result<Bookmark, BookmarkError>;
    /// Newest first.
    async fn list_recent(&self, user_id: Uuid, limit: i64) -> Result<Vec<Bookmark>, BookmarkError>;
}
