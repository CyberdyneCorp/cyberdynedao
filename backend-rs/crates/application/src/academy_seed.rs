//! Applying the version-controlled Academy content to the database.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use cyberdyne_domain::academy_seed::{
    AcademyContent, AcademySeedRepository, SeedCategory, category_for, reconcile,
};
use cyberdyne_domain::courses::{Category, CategoryDraft, CourseError};

/// Creates or updates and publishes every course. Returns one line for each.
pub async fn seed_courses(
    repository: &dyn AcademySeedRepository,
    content: &AcademyContent,
    now: DateTime<Utc>,
) -> Result<Vec<String>, CourseError> {
    let slugs: Vec<_> = content.courses.iter().map(|c| c.slug.clone()).collect();
    let mut existing = repository.courses(&slugs).await?;
    let reconciled = content
        .courses
        .iter()
        .map(|seed| reconcile(existing.remove(&seed.slug), seed, now))
        .collect::<Result<Vec<_>, _>>()?;

    let mut quizzes = Vec::new();
    let mut summary = Vec::with_capacity(reconciled.len());
    for (result, seed) in reconciled.iter().zip(&content.courses) {
        let before = quizzes.len();
        quizzes.extend(result.quizzes(seed));
        summary.push(format!(
            "{}: {} (+{} lessons, {} updated, {} total, {} quizzes)",
            seed.slug,
            if result.is_new { "created" } else { "updated" },
            result.added,
            result.matched,
            result.course.lessons.len(),
            quizzes.len() - before,
        ));
    }
    repository.save_courses(&reconciled).await?;
    repository.save_quizzes(&quizzes, now).await?;
    Ok(summary)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Categorised {
    pub categories: usize,
    pub courses: usize,
}

/// Creates the built-in categories and gives one to every course without any. What editors
/// renamed, moved or assigned stays; only the built-in order is restored.
pub async fn seed_categories(
    repository: &dyn AcademySeedRepository,
    content: &AcademyContent,
    now: DateTime<Utc>,
) -> Result<Categorised, CourseError> {
    let mut by_slug: HashMap<_, _> = repository
        .categories()
        .await?
        .into_iter()
        .map(|category| (category.slug.clone(), category))
        .collect();
    for seed in &content.categories {
        let parent = seed.parent.as_ref().and_then(|slug| by_slug.get(slug));
        let parent_id = parent.map(|parent| parent.id);
        let existing = by_slug.get(&seed.slug);
        let category = match existing {
            Some(existing) => Category {
                sort_order: seed.sort_order,
                parent_id: existing.parent_id.or(parent_id),
                ..existing.clone()
            },
            None => Category::new(draft(seed, parent_id), now)?,
        };
        if existing != Some(&category) {
            repository.save_category(&category).await?;
            by_slug.insert(seed.slug.clone(), category);
        }
    }

    let courses = repository.uncategorised_courses().await?;
    let assigned: Vec<_> = courses
        .into_iter()
        .filter_map(|(id, slug)| {
            let category = category_for(&content.category_rules, &slug)?;
            Some((id, by_slug.get(category)?.id))
        })
        .collect();
    repository.categorise(&assigned).await?;
    Ok(Categorised {
        categories: content.categories.len(),
        courses: assigned.len(),
    })
}

fn draft(seed: &SeedCategory, parent_id: Option<uuid::Uuid>) -> CategoryDraft {
    CategoryDraft {
        name: seed.name.clone(),
        slug: Some(seed.slug.clone()),
        icon: seed.icon.clone(),
        sort_order: seed.sort_order,
        parent_id,
    }
}
