//! Blog posts: drafted by an editor, then published once.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use strum::{Display, EnumString};
use uuid::Uuid;

use crate::storage::StorageError;

const MAX_EXCERPT: usize = 280;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, Serialize)]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub body_md: String,
    pub excerpt: String,
    pub category_slug: Option<String>,
    pub author_user_id: Option<Uuid>,
    pub status: PostStatus,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// What an editor supplies.
#[derive(Debug, Clone, Default)]
pub struct PostDraft {
    pub title: String,
    pub body_md: String,
    /// Empty means the first paragraph of the body.
    pub excerpt: String,
    /// Absent or empty means derived from the title.
    pub slug: Option<String>,
    pub category_slug: Option<String>,
    pub author_user_id: Option<Uuid>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PostFilter {
    pub category: Option<String>,
    /// Applied within the page: neither the page's bounds nor the total account for it.
    pub tag: Option<String>,
    pub include_drafts: bool,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum BlogError {
    #[error("post not found")]
    NotFound,
    #[error("slug already exists: {0}")]
    DuplicateSlug(String),
    #[error("already published: {0}")]
    AlreadyPublished(String),
    #[error("{0}")]
    Invalid(&'static str),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Lowercase ASCII letters and digits, with a hyphen for each run of anything else.
pub fn normalize_slug(text: &str) -> String {
    text.to_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The first paragraph that is not a heading, cut at a word boundary.
fn first_paragraph(body: &str, max_chars: usize) -> String {
    let paragraph = body
        .split("\n\n")
        .map(str::trim)
        .find(|paragraph| !paragraph.is_empty() && !paragraph.starts_with('#'))
        .unwrap_or_default();
    let Some((end, _)) = paragraph.char_indices().nth(max_chars) else {
        return paragraph.to_owned();
    };
    let cut = &paragraph[..end];
    let whole_words = cut.rsplit_once(' ').map_or(cut, |(words, _)| words);
    format!("{whole_words}…")
}

impl Post {
    pub fn new(draft: PostDraft, now: DateTime<Utc>) -> Result<Self, BlogError> {
        let (title, body_md) = (draft.title.trim(), draft.body_md.trim());
        if title.is_empty() {
            return Err(BlogError::Invalid("title cannot be empty"));
        }
        if body_md.is_empty() {
            return Err(BlogError::Invalid("body_md cannot be empty"));
        }
        let slug = normalize_slug(
            draft
                .slug
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or(title),
        );
        if slug.is_empty() {
            return Err(BlogError::Invalid("slug normalises to empty"));
        }
        let excerpt = match draft.excerpt.trim() {
            "" => first_paragraph(body_md, MAX_EXCERPT),
            excerpt => excerpt.to_owned(),
        };
        Ok(Self {
            id: Uuid::new_v4(),
            slug,
            title: title.to_owned(),
            body_md: body_md.to_owned(),
            excerpt,
            category_slug: draft.category_slug,
            author_user_id: draft.author_user_id,
            status: PostStatus::Draft,
            tags: draft
                .tags
                .iter()
                .map(|tag| tag.trim().to_owned())
                .filter(|tag| !tag.is_empty())
                .collect(),
            created_at: now,
            published_at: None,
            updated_at: None,
        })
    }

    pub fn publish(&mut self, now: DateTime<Utc>) -> Result<(), BlogError> {
        if self.status == PostStatus::Published {
            return Err(BlogError::AlreadyPublished(self.slug.clone()));
        }
        self.status = PostStatus::Published;
        self.published_at = Some(now);
        self.updated_at = Some(now);
        Ok(())
    }
}

#[async_trait]
pub trait BlogRepository: Send + Sync {
    async fn create(&self, post: &Post) -> Result<(), BlogError>;
    async fn update(&self, post: &Post) -> Result<(), BlogError>;
    async fn get(&self, slug: &str, include_drafts: bool) -> Result<Post, BlogError>;
    /// One page, latest publication first and drafts last, and the total.
    async fn list(&self, filter: PostFilter) -> Result<(Vec<Post>, i64), BlogError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpts_skip_headings_and_end_at_a_word() {
        assert_eq!(
            first_paragraph("# Heading\n\nReal first.", 280),
            "Real first."
        );
        assert_eq!(first_paragraph(&"word ".repeat(100), 18), "word word word…");
        assert_eq!(first_paragraph("éééé", 2), "éé…");
        assert_eq!(first_paragraph("\n\n\n", 280), "");
    }
}
