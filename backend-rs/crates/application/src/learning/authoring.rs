use cyberdyne_domain::learning::{
    CatalogueRepository, CourseLinks, EntryKind, EntryTranslation, LearningError, LearningModule,
    LearningPath, ModuleChanges, PathChanges, check_level,
};
use cyberdyne_domain::text::quoted;

/// The languages the catalogue may be translated into.
const TRANSLATIONS: [&str; 3] = ["pt-BR", "es", "fr"];

/// The slug may be empty, to be derived from the title.
pub async fn create_module(
    catalogue: &dyn CatalogueRepository,
    courses: &dyn CourseLinks,
    draft: LearningModule,
) -> Result<LearningModule, LearningError> {
    check_courses(courses, &draft.course_slugs).await?;
    let module = draft.validated()?;
    catalogue.create_module(&module).await?;
    Ok(module)
}

pub async fn update_module(
    catalogue: &dyn CatalogueRepository,
    courses: &dyn CourseLinks,
    slug: &str,
    changes: ModuleChanges,
) -> Result<LearningModule, LearningError> {
    if let Some(level) = &changes.level {
        check_level(level)?;
    }
    if let Some(slugs) = &changes.course_slugs {
        check_courses(courses, slugs).await?;
    }
    catalogue.update_module(slug, changes).await
}

/// The slug may be empty, to be derived from the title.
pub async fn create_path(
    catalogue: &dyn CatalogueRepository,
    draft: LearningPath,
) -> Result<LearningPath, LearningError> {
    check_modules(catalogue, &draft.module_slugs).await?;
    let path = draft.validated()?;
    catalogue.create_path(&path).await?;
    Ok(path)
}

pub async fn update_path(
    catalogue: &dyn CatalogueRepository,
    slug: &str,
    changes: PathChanges,
) -> Result<LearningPath, LearningError> {
    if let Some(slugs) = &changes.module_slugs {
        check_modules(catalogue, slugs).await?;
    }
    catalogue.update_path(slug, changes).await
}

pub async fn save_translation(
    catalogue: &dyn CatalogueRepository,
    kind: EntryKind,
    slug: &str,
    translation: &EntryTranslation,
) -> Result<(), LearningError> {
    check_language(&translation.language)?;
    catalogue.save_translation(kind, slug, translation).await
}

pub async fn delete_translation(
    catalogue: &dyn CatalogueRepository,
    kind: EntryKind,
    slug: &str,
    language: &str,
) -> Result<(), LearningError> {
    check_language(language)?;
    catalogue.delete_translation(kind, slug, language).await
}

async fn check_courses(courses: &dyn CourseLinks, slugs: &[String]) -> Result<(), LearningError> {
    if slugs.is_empty() {
        return Ok(());
    }
    let known = courses.slugs().await?;
    let unknown = slugs.iter().filter(|slug| !known.contains(*slug));
    refuse_unknown("module references unknown course slug(s)", unknown)
}

async fn check_modules(
    catalogue: &dyn CatalogueRepository,
    slugs: &[String],
) -> Result<(), LearningError> {
    let known = catalogue.modules("en").await?;
    let unknown = slugs
        .iter()
        .filter(|slug| !known.iter().any(|module| module.slug == **slug));
    refuse_unknown("path references unknown module slug(s)", unknown)
}

fn refuse_unknown<'a>(
    problem: &str,
    unknown: impl Iterator<Item = &'a String>,
) -> Result<(), LearningError> {
    let unknown: Vec<_> = unknown.map(String::as_str).collect();
    if unknown.is_empty() {
        return Ok(());
    }
    let problem = format!("{problem}: {}", unknown.join(", "));
    Err(LearningError::Invalid(problem))
}

fn check_language(language: &str) -> Result<(), LearningError> {
    if TRANSLATIONS.contains(&language) {
        return Ok(());
    }
    Err(LearningError::Invalid(format!(
        "language must be one of {} (got {})",
        TRANSLATIONS.join(", "),
        quoted(language)
    )))
}
