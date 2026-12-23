use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::CourseError;
use crate::storage::StorageError;
use crate::text::{non_blank, slugify};
use crate::text_enum;

/// The largest page of the catalogue a caller may ask for.
pub const MAX_PAGE: i64 = 200;

text_enum!(CourseLevel {
    Beginner = "Beginner",
    Intermediate = "Intermediate",
    Advanced = "Advanced",
});

text_enum!(CourseStatus {
    Draft = "draft",
    Published = "published",
});

text_enum!(LessonType {
    Video = "video",
    Pdf = "pdf",
    Presentation = "presentation",
    Text = "text",
    Quiz = "quiz",
    Code = "code",
});

impl LessonType {
    /// The content is an asset elsewhere; a text body is only its companion.
    pub fn is_url_backed(self) -> bool {
        matches!(self, Self::Video | Self::Pdf | Self::Presentation)
    }
}

pub fn parse_level(text: &str) -> Result<CourseLevel, CourseError> {
    CourseLevel::parse(text).ok_or_else(|| CourseError::InvalidLevel(text.to_owned()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lesson {
    pub id: Uuid,
    pub course_id: Uuid,
    pub title: String,
    pub lesson_type: LessonType,
    pub sort_order: i32,
    pub content_url: Option<String>,
    /// Markdown.
    pub text_body: Option<String>,
    /// Shown as written, such as `10 min`.
    pub duration: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct LessonDraft {
    pub title: String,
    pub lesson_type: LessonType,
    pub content_url: Option<String>,
    pub text_body: Option<String>,
    pub duration: Option<String>,
    pub sort_order: i32,
}

/// `None` leaves a field as it is; blank text clears it.
#[derive(Debug, Clone, Default)]
pub struct LessonChanges {
    pub title: Option<String>,
    pub content_url: Option<String>,
    pub text_body: Option<String>,
    pub duration: Option<String>,
    pub sort_order: Option<i32>,
}

impl Lesson {
    pub fn new(
        course_id: Uuid,
        draft: LessonDraft,
        now: DateTime<Utc>,
    ) -> Result<Self, CourseError> {
        let lesson = Self {
            id: Uuid::new_v4(),
            course_id,
            title: required(&draft.title, EMPTY_TITLE)?,
            lesson_type: draft.lesson_type,
            sort_order: draft.sort_order,
            content_url: non_blank(draft.content_url),
            text_body: non_blank(draft.text_body),
            duration: non_blank(draft.duration),
            created_at: now,
            updated_at: Some(now),
        };
        lesson.validate()?;
        Ok(lesson)
    }

    pub fn change(
        &mut self,
        changes: LessonChanges,
        now: DateTime<Utc>,
    ) -> Result<(), CourseError> {
        if let Some(title) = changes.title {
            self.title = required(&title, EMPTY_TITLE)?;
        }
        if changes.content_url.is_some() {
            self.content_url = non_blank(changes.content_url);
        }
        if changes.text_body.is_some() {
            self.text_body = non_blank(changes.text_body);
        }
        if changes.duration.is_some() {
            self.duration = non_blank(changes.duration);
        }
        self.sort_order = changes.sort_order.unwrap_or(self.sort_order);
        self.validate()?;
        self.updated_at = Some(now);
        Ok(())
    }

    fn validate(&self) -> Result<(), CourseError> {
        let kind = self.lesson_type;
        let problem = if kind.is_url_backed() && self.content_url.is_none() {
            format!("{} lesson requires a content_url", kind.as_str())
        } else if kind == LessonType::Text && self.text_body.is_none() {
            "text lesson requires a text_body".to_owned()
        } else {
            return Ok(());
        };
        Err(CourseError::InvalidLessonContent(problem))
    }
}

/// A topic courses are browsed by. One without a parent is a group; there is no third level.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub icon: String,
    pub sort_order: i32,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct CategoryDraft {
    pub name: String,
    pub slug: Option<String>,
    pub icon: String,
    pub sort_order: i32,
    pub parent_id: Option<Uuid>,
}

/// `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
pub struct CategoryChanges {
    pub name: Option<String>,
    pub icon: Option<String>,
    pub sort_order: Option<i32>,
    /// `Some(None)` moves the category to the top level.
    pub parent_id: Option<Option<Uuid>>,
}

impl Category {
    pub fn new(draft: CategoryDraft, now: DateTime<Utc>) -> Result<Self, CourseError> {
        let name = required(&draft.name, EMPTY_NAME)?;
        Ok(Self {
            id: Uuid::new_v4(),
            slug: slug_or(draft.slug, &name)?,
            name,
            icon: draft.icon.trim().to_owned(),
            sort_order: draft.sort_order,
            parent_id: draft.parent_id,
            created_at: now,
        })
    }

    /// The parent is checked by the caller, who can look it up.
    pub fn change(&mut self, changes: CategoryChanges) -> Result<(), CourseError> {
        if let Some(name) = changes.name {
            self.name = required(&name, EMPTY_NAME)?;
        }
        if let Some(icon) = changes.icon {
            self.icon = icon.trim().to_owned();
        }
        self.sort_order = changes.sort_order.unwrap_or(self.sort_order);
        self.parent_id = changes.parent_id.unwrap_or(self.parent_id);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub level: CourseLevel,
    pub status: CourseStatus,
    pub mandatory: bool,
    /// Position within its level.
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    /// When it was first published; unpublishing keeps it.
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub due_at: Option<DateTime<Utc>>,
    pub category: Option<Category>,
    /// In order. Empty in a [`CourseSummary`].
    pub lessons: Vec<Lesson>,
}

/// A course read without its lessons.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseSummary {
    pub course: Course,
    pub lesson_count: i64,
}

#[derive(Debug, Clone)]
pub struct CourseDraft {
    pub title: String,
    pub description: String,
    pub level: CourseLevel,
    /// Derived from the title when absent.
    pub slug: Option<String>,
    pub mandatory: bool,
    pub sort_order: i32,
}

/// `None` leaves a field as it is. The slug and level are fixed: links depend on them.
#[derive(Debug, Clone, Default)]
pub struct CourseChanges {
    pub title: Option<String>,
    pub description: Option<String>,
    pub mandatory: Option<bool>,
    pub sort_order: Option<i32>,
}

impl Course {
    /// Starts as a draft without lessons.
    pub fn new(draft: CourseDraft, now: DateTime<Utc>) -> Result<Self, CourseError> {
        let title = required(&draft.title, EMPTY_TITLE)?;
        Ok(Self {
            id: Uuid::new_v4(),
            slug: slug_or(draft.slug, &title)?,
            title,
            description: draft.description.trim().to_owned(),
            level: draft.level,
            status: CourseStatus::Draft,
            mandatory: draft.mandatory,
            sort_order: draft.sort_order,
            created_at: now,
            published_at: None,
            updated_at: None,
            due_at: None,
            category: None,
            lessons: Vec::new(),
        })
    }

    pub fn change(&mut self, changes: CourseChanges) -> Result<(), CourseError> {
        if let Some(title) = changes.title {
            self.title = required(&title, EMPTY_TITLE)?;
        }
        if let Some(description) = changes.description {
            self.description = description.trim().to_owned();
        }
        self.mandatory = changes.mandatory.unwrap_or(self.mandatory);
        self.sort_order = changes.sort_order.unwrap_or(self.sort_order);
        Ok(())
    }

    pub fn publish(&mut self, now: DateTime<Utc>) {
        self.status = CourseStatus::Published;
        self.published_at.get_or_insert(now);
        self.updated_at = Some(now);
    }

    pub fn unpublish(&mut self, now: DateTime<Utc>) {
        self.status = CourseStatus::Draft;
        self.updated_at = Some(now);
    }

    pub fn set_deadline(&mut self, due_at: Option<DateTime<Utc>>, now: DateTime<Utc>) {
        self.due_at = due_at;
        self.updated_at = Some(now);
    }

    pub fn lesson_mut(&mut self, id: Uuid) -> Result<&mut Lesson, CourseError> {
        self.lessons
            .iter_mut()
            .find(|lesson| lesson.id == id)
            .ok_or(CourseError::LessonNotFound)
    }
}

const EMPTY_TITLE: &str = "title cannot be empty";
const EMPTY_NAME: &str = "name cannot be empty";

fn required(text: &str, problem: &'static str) -> Result<String, CourseError> {
    match text.trim() {
        "" => Err(CourseError::Invalid(problem)),
        text => Ok(text.to_owned()),
    }
}

fn slug_or(slug: Option<String>, name: &str) -> Result<String, CourseError> {
    let slug = slugify(
        slug.as_deref()
            .filter(|slug| !slug.is_empty())
            .unwrap_or(name),
    );
    if slug.is_empty() {
        return Err(CourseError::Invalid("slug normalises to empty"));
    }
    Ok(slug)
}

#[derive(Debug, Clone, Default)]
pub struct CourseFilter<'a> {
    pub level: Option<CourseLevel>,
    pub include_drafts: bool,
    /// Translations replace the English text field by field, where there are any.
    pub locale: &'a str,
    /// `None` reads everything.
    pub limit: Option<i64>,
    pub offset: i64,
}

/// How much of a course a caller may read.
#[derive(Debug, Clone, Copy)]
pub struct CourseAccess {
    pub include_drafts: bool,
    /// Only the first lesson carries its content; the others keep their title, type and
    /// duration, so that the syllabus still shows.
    pub first_lesson_only: bool,
}

impl CourseAccess {
    pub const EDITOR: Self = Self {
        include_drafts: true,
        first_lesson_only: false,
    };
}

#[async_trait]
pub trait CourseRepository: Send + Sync {
    /// Ordered by level, position, then English title. Reads no lesson content.
    async fn list(&self, filter: CourseFilter<'_>) -> Result<Vec<CourseSummary>, StorageError>;
    /// In English and in no particular order, drafts included. Unknown slugs are left out.
    async fn find(&self, slugs: &[String]) -> Result<Vec<CourseSummary>, StorageError>;
    async fn get(
        &self,
        slug: &str,
        access: CourseAccess,
        locale: &str,
    ) -> Result<Course, CourseError>;
    /// The English title, drafts included.
    async fn title(&self, slug: &str) -> Result<Option<String>, StorageError>;
    /// Without the draft's lessons, of which it has none.
    async fn create(&self, course: &Course) -> Result<(), CourseError>;
    /// Everything but the lessons and the category.
    async fn update(&self, course: &Course) -> Result<(), StorageError>;
    async fn set_category(&self, id: Uuid, category_id: Option<Uuid>) -> Result<(), StorageError>;
    async fn set_positions(&self, positions: &[(Uuid, i32)]) -> Result<(), StorageError>;
    async fn delete(&self, id: Uuid) -> Result<(), StorageError>;

    async fn create_lesson(&self, lesson: &Lesson) -> Result<(), StorageError>;
    async fn update_lesson(&self, lesson: &Lesson) -> Result<(), StorageError>;
    async fn set_lesson_positions(&self, positions: &[(Uuid, i32)]) -> Result<(), StorageError>;
    async fn delete_lesson(&self, id: Uuid) -> Result<(), StorageError>;
}

#[async_trait]
pub trait CategoryRepository: Send + Sync {
    /// Ordered by position, then name.
    async fn list(&self) -> Result<Vec<Category>, StorageError>;
    async fn get(&self, id: Uuid) -> Result<Option<Category>, StorageError>;
    async fn create(&self, category: &Category) -> Result<(), CourseError>;
    async fn update(&self, category: &Category) -> Result<(), StorageError>;
    /// Its courses become uncategorised and its children move to the top level.
    async fn delete(&self, id: Uuid) -> Result<(), StorageError>;
}
