//! The course catalogue, its authoring, and learners' progress and certificates.

mod authoring;
mod catalogue;
mod categories;
mod certificates;
mod progress;
mod responses;
mod translations;

use axum::Router;
use cyberdyne_adapters::persistence::courses::{
    PgCourseCertificateRepository, PgCourseProgressRepository,
};
use cyberdyne_application::courses::Learning;
use cyberdyne_domain::courses::CourseError;
use serde::Deserialize;
use uuid::Uuid;

use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .merge(catalogue::routes())
        .merge(categories::routes())
        .merge(progress::routes())
        .merge(certificates::routes())
        .merge(authoring::routes())
        .merge(translations::routes())
}

#[derive(Deserialize)]
struct BySlug {
    slug: String,
}

#[derive(Deserialize)]
struct ByLesson {
    slug: String,
    lesson_id: Uuid,
}

fn learning<'a>(
    state: &'a AppState,
    progress: &'a PgCourseProgressRepository,
    certificates: &'a PgCourseCertificateRepository,
) -> Learning<'a> {
    Learning {
        progress,
        certificates,
        signer: &*state.certificate_signer,
    }
}

impl From<CourseError> for ApiError {
    fn from(error: CourseError) -> Self {
        let detail = error.to_string();
        match error {
            CourseError::NotFound(_)
            | CourseError::LessonNotFound
            | CourseError::CategoryNotFound
            | CourseError::ParentCategoryNotFound
            | CourseError::CertificateNotFound => Self::not_found(detail),
            CourseError::DuplicateSlug(_)
            | CourseError::DuplicateCategorySlug
            | CourseError::CertificateNotEligible { .. } => Self::conflict(detail),
            CourseError::InvalidLevel(_)
            | CourseError::InvalidLessonContent(_)
            | CourseError::ProgressOutOfRange(_) => Self::unprocessable(detail),
            // A blank title passes the contract. Clients have always received a 500 for it.
            CourseError::Invalid(_) | CourseError::Signer(_) => Self::Internal(detail),
            CourseError::Storage(error) => error.into(),
        }
    }
}
