//! Learning paths and modules, learners' way through them, and their certificates.

mod catalogue;
mod certificates;
mod learners;
mod translations;

use axum::Router;
use cyberdyne_domain::learning::LearningError;
use serde::Deserialize;

use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(catalogue::routes())
        .merge(certificates::routes())
        .merge(learners::routes())
        .merge(translations::routes())
}

#[derive(Deserialize)]
struct BySlug {
    slug: String,
}

impl From<LearningError> for ApiError {
    fn from(error: LearningError) -> Self {
        let detail = error.to_string();
        match error {
            LearningError::NotFound { .. }
            | LearningError::TranslationNotFound { .. }
            | LearningError::NotEnrolled { .. }
            | LearningError::CertificateNotFound => Self::not_found(detail),
            LearningError::Duplicate { .. } | LearningError::CertificateNotEligible { .. } => {
                Self::conflict(detail)
            }
            LearningError::Invalid(_) | LearningError::ProgressOutOfRange(_) => {
                Self::unprocessable(detail)
            }
            LearningError::Signer(error) => error.into(),
            LearningError::Storage(error) => error.into(),
        }
    }
}
