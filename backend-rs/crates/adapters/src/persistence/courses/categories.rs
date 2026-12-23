use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::courses::{Category, CategoryRepository, CourseError};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

pub struct PgCategoryRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    slug: String,
    name: String,
    icon: String,
    sort_order: i32,
    parent_id: Option<Uuid>,
    created_at: DateTime<Utc>,
}

impl From<Row> for Category {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            name: row.name,
            icon: row.icon,
            sort_order: row.sort_order,
            parent_id: row.parent_id,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl CategoryRepository for PgCategoryRepository {
    async fn list(&self) -> Result<Vec<Category>, StorageError> {
        let query =
            sqlx::query_as::<_, Row>("SELECT * FROM categories ORDER BY sort_order, name, id");
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(Category::from).collect())
    }

    async fn get(&self, id: Uuid) -> Result<Option<Category>, StorageError> {
        let query = sqlx::query_as::<_, Row>("SELECT * FROM categories WHERE id = $1").bind(id);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        Ok(row.map(Category::from))
    }

    async fn create(&self, category: &Category) -> Result<(), CourseError> {
        let query = sqlx::query(
            "INSERT INTO categories (id, slug, name, icon, sort_order, parent_id, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(category.id)
        .bind(&category.slug)
        .bind(&category.name)
        .bind(&category.icon)
        .bind(category.sort_order)
        .bind(category.parent_id)
        .bind(category.created_at);
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        match inserted.rows_affected() {
            0 => Err(CourseError::DuplicateCategorySlug),
            _ => Ok(()),
        }
    }

    async fn update(&self, category: &Category) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE categories SET name = $2, icon = $3, sort_order = $4, parent_id = $5
             WHERE id = $1",
        )
        .bind(category.id)
        .bind(&category.name)
        .bind(&category.icon)
        .bind(category.sort_order)
        .bind(category.parent_id);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), StorageError> {
        let query = sqlx::query("DELETE FROM categories WHERE id = $1").bind(id);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}
