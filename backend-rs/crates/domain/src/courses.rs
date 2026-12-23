//! Courses: admin-authored lessons, grouped into categories, with learner progress and
//! completion certificates.

mod catalogue;
mod certificate;
mod progress;

pub use catalogue::*;
pub use certificate::*;
pub use progress::*;

use uuid::Uuid;

use crate::certificates::SignerUnavailable;
use crate::storage::StorageError;
use crate::text::quoted;

#[derive(Debug, thiserror::Error)]
pub enum CourseError {
    #[error("course not found")]
    NotFound(String),
    #[error("lesson not found")]
    LessonNotFound,
    #[error("category not found")]
    CategoryNotFound,
    #[error("parent category not found")]
    ParentCategoryNotFound,
    #[error("certificate not found")]
    CertificateNotFound,
    #[error("slug already exists: {0}")]
    DuplicateSlug(String),
    #[error("category slug already exists")]
    DuplicateCategorySlug,
    #[error(
        "level must be one of ['Beginner', 'Intermediate', 'Advanced'], got {}",
        quoted(.0)
    )]
    InvalidLevel(String),
    /// The content does not suit the lesson's type.
    #[error("{0}")]
    InvalidLessonContent(String),
    #[error("{0}")]
    Invalid(&'static str),
    #[error("percent must be 0..100, got {0}")]
    ProgressOutOfRange(i32),
    #[error("user {user_id} hasn't completed every lesson in course {slug}")]
    CertificateNotEligible { user_id: Uuid, slug: String },
    #[error(transparent)]
    Signer(#[from] SignerUnavailable),
    #[error(transparent)]
    Storage(#[from] StorageError),
}
