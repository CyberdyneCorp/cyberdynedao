//! Learning paths: ordered modules, a learner's way through them, and the certificate at the end.

mod catalogue;
mod gating;
mod learner;

pub use catalogue::*;
pub use gating::*;
pub use learner::*;

use strum::Display;
use uuid::Uuid;

use crate::certificates::SignerUnavailable;
use crate::storage::StorageError;
use crate::text::quoted;

/// The two kinds of catalogue entry. Their translations work alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[strum(serialize_all = "lowercase")]
pub enum EntryKind {
    Module,
    Path,
}

#[derive(Debug, thiserror::Error)]
pub enum LearningError {
    #[error("no learning {kind} with slug={}", quoted(slug))]
    NotFound { kind: EntryKind, slug: String },
    #[error("learning {kind} {} already exists", quoted(slug))]
    Duplicate { kind: EntryKind, slug: String },
    #[error("no {} translation for {kind} {}", quoted(language), quoted(slug))]
    TranslationNotFound {
        kind: EntryKind,
        slug: String,
        language: String,
    },
    #[error("{0}")]
    Invalid(String),
    #[error("user {user_id} is not enrolled in {}", quoted(slug))]
    NotEnrolled { user_id: Uuid, slug: String },
    #[error("percent must be 0..100, got {0}")]
    ProgressOutOfRange(i32),
    #[error("user {user_id} hasn't completed every module in path {slug}")]
    CertificateNotEligible { user_id: Uuid, slug: String },
    #[error("certificate not found")]
    CertificateNotFound,
    #[error(transparent)]
    Signer(#[from] SignerUnavailable),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl LearningError {
    pub fn not_found(kind: EntryKind, slug: &str) -> Self {
        let slug = slug.to_owned();
        Self::NotFound { kind, slug }
    }
}
