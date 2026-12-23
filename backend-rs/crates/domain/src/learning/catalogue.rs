use std::collections::{HashMap, HashSet};

use async_trait::async_trait;

use super::{EntryKind, LearningError};
use crate::storage::StorageError;
use crate::text::{quoted, slugify};

/// In increasing order.
pub const LEVELS: [&str; 3] = ["Beginner", "Intermediate", "Advanced"];

/// A course bundled by a module, as shown to readers.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkedCourse {
    pub slug: String,
    pub title: String,
    pub level: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LearningModule {
    pub slug: String,
    pub title: String,
    pub category: String,
    pub description: String,
    /// One of [`LEVELS`], though older rows may hold anything.
    pub level: String,
    /// Shown as written, such as `1h 30min`.
    pub duration: String,
    pub icon: String,
    pub topics: Vec<String>,
    /// When there are any, completing the module means completing these courses, and what
    /// learners report themselves is ignored.
    pub course_slugs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LearningPath {
    pub slug: String,
    pub title: String,
    pub description: String,
    /// In order. May name modules deleted since.
    pub module_slugs: Vec<String>,
    pub estimated_time: String,
    pub icon: String,
}

/// `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
pub struct ModuleChanges {
    pub title: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub level: Option<String>,
    pub duration: Option<String>,
    pub icon: Option<String>,
    pub topics: Option<Vec<String>>,
    pub course_slugs: Option<Vec<String>>,
}

/// `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
pub struct PathChanges {
    pub title: Option<String>,
    pub description: Option<String>,
    pub module_slugs: Option<Vec<String>>,
    pub estimated_time: Option<String>,
    pub icon: Option<String>,
}

/// The text of a module or path in a language other than English. Readers get the English
/// text for whatever is empty.
#[derive(Debug, Clone, PartialEq)]
pub struct EntryTranslation {
    pub language: String,
    pub title: String,
    pub description: String,
}

impl LearningModule {
    /// Checks the level and settles the slug, which comes from the title when it is empty.
    pub fn validated(mut self) -> Result<Self, LearningError> {
        check_level(&self.level)?;
        self.slug = settled_slug(EntryKind::Module, &self.slug, &self.title)?;
        Ok(self)
    }
}

impl LearningPath {
    /// Settles the slug, which comes from the title when it is empty.
    pub fn validated(mut self) -> Result<Self, LearningError> {
        self.slug = settled_slug(EntryKind::Path, &self.slug, &self.title)?;
        Ok(self)
    }
}

pub fn check_level(level: &str) -> Result<(), LearningError> {
    if LEVELS.contains(&level) {
        return Ok(());
    }
    Err(LearningError::Invalid(format!(
        "level must be one of ('Beginner', 'Intermediate', 'Advanced'), got {}",
        quoted(level)
    )))
}

fn settled_slug(kind: EntryKind, slug: &str, title: &str) -> Result<String, LearningError> {
    let settled = slugify(if slug.is_empty() { title } else { slug });
    if settled.is_empty() {
        let problem = format!("{kind} slug/title must be non-empty");
        return Err(LearningError::Invalid(problem));
    }
    Ok(settled)
}

/// Lists come in display order.
#[async_trait]
pub trait CatalogueRepository: Send + Sync {
    async fn modules(&self, locale: &str) -> Result<Vec<LearningModule>, StorageError>;
    async fn paths(&self, locale: &str) -> Result<Vec<LearningPath>, StorageError>;
    /// In English.
    async fn path(&self, slug: &str) -> Result<LearningPath, LearningError>;
    /// Goes last in display order.
    async fn create_module(&self, module: &LearningModule) -> Result<(), LearningError>;
    /// Goes last in display order.
    async fn create_path(&self, path: &LearningPath) -> Result<(), LearningError>;
    async fn update_module(
        &self,
        slug: &str,
        changes: ModuleChanges,
    ) -> Result<LearningModule, LearningError>;
    async fn update_path(
        &self,
        slug: &str,
        changes: PathChanges,
    ) -> Result<LearningPath, LearningError>;
    /// Paths keep naming a deleted module, and learners keep their enrolment in a deleted path.
    async fn delete(&self, kind: EntryKind, slug: &str) -> Result<(), LearningError>;

    /// Ordered by language.
    async fn translations(
        &self,
        kind: EntryKind,
        slug: &str,
    ) -> Result<Vec<EntryTranslation>, LearningError>;
    async fn save_translation(
        &self,
        kind: EntryKind,
        slug: &str,
        translation: &EntryTranslation,
    ) -> Result<(), LearningError>;
    async fn delete_translation(
        &self,
        kind: EntryKind,
        slug: &str,
        language: &str,
    ) -> Result<(), LearningError>;
}

/// What modules need to know of courses. Drafts do not exist here, not even for editors: they
/// can be neither linked, nor shown, nor completed.
#[async_trait]
pub trait CourseLinks: Send + Sync {
    async fn slugs(&self) -> Result<HashSet<String>, StorageError>;
    /// By slug.
    async fn cards(&self, locale: &str) -> Result<HashMap<String, LinkedCourse>, StorageError>;
    /// By slug. Courses without progress may be left out.
    async fn percents(&self, user_id: uuid::Uuid) -> Result<HashMap<String, i64>, StorageError>;
}
