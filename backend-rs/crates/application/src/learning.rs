//! Learning paths: authoring the catalogue, and learners' way through it.

mod authoring;
mod learner;

pub use authoring::*;
pub use learner::*;

use std::collections::HashMap;

use cyberdyne_domain::learning::{CourseLinks, LearningModule, LinkedCourse};
use cyberdyne_domain::storage::StorageError;

/// The published ones of a module's courses.
pub fn linked_courses(
    module: &LearningModule,
    cards: &HashMap<String, LinkedCourse>,
) -> Vec<LinkedCourse> {
    let slugs = module.course_slugs.iter();
    slugs.filter_map(|slug| cards.get(slug).cloned()).collect()
}

/// The cards for all of `modules`, read only when some module bundles a course.
pub async fn course_cards(
    courses: &dyn CourseLinks,
    modules: &[LearningModule],
    locale: &str,
) -> Result<HashMap<String, LinkedCourse>, StorageError> {
    if modules.iter().all(|module| module.course_slugs.is_empty()) {
        return Ok(HashMap::new());
    }
    courses.cards(locale).await
}
