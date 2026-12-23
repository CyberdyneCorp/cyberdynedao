use chrono::Utc;
use cyberdyne_domain::courses::{
    Category, CategoryChanges, CategoryDraft, CategoryRepository, CourseError,
};
use uuid::Uuid;

pub async fn create_category(
    categories: &dyn CategoryRepository,
    draft: CategoryDraft,
) -> Result<Category, CourseError> {
    if let Some(parent) = draft.parent_id {
        check_parent(categories, parent, CourseError::ParentCategoryNotFound).await?;
    }
    let category = Category::new(draft, Utc::now())?;
    categories.create(&category).await?;
    Ok(category)
}

pub async fn update_category(
    categories: &dyn CategoryRepository,
    id: Uuid,
    changes: CategoryChanges,
) -> Result<Category, CourseError> {
    let mut category = categories
        .get(id)
        .await?
        .ok_or(CourseError::CategoryNotFound)?;
    let parent = changes.parent_id.flatten();
    category.change(changes)?;
    if let Some(parent) = parent {
        if parent == id {
            return Err(CourseError::Invalid("a category cannot be its own parent"));
        }
        check_parent(categories, parent, CourseError::CategoryNotFound).await?;
    }
    categories.update(&category).await?;
    Ok(category)
}

async fn check_parent(
    categories: &dyn CategoryRepository,
    id: Uuid,
    missing: CourseError,
) -> Result<(), CourseError> {
    let parent = categories.get(id).await?.ok_or(missing)?;
    if parent.parent_id.is_some() {
        let problem = "parent must be a top-level category (max one level of nesting)";
        return Err(CourseError::Invalid(problem));
    }
    Ok(())
}
