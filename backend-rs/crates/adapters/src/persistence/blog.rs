use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::blog::{BlogError, BlogRepository, Post, PostFilter};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use super::{json_text, known};
use crate::database::UnitOfWork;

pub struct PgBlogRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    slug: String,
    title: String,
    body_md: String,
    excerpt: String,
    category_slug: Option<String>,
    author_user_id: Option<Uuid>,
    status: String,
    tags: Json<Vec<String>>,
    created_at: DateTime<Utc>,
    published_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<Row> for Post {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            slug: row.slug,
            title: row.title,
            body_md: row.body_md,
            excerpt: row.excerpt,
            category_slug: row.category_slug,
            author_user_id: row.author_user_id,
            status: known(&row.status)?,
            tags: row.tags.0,
            created_at: row.created_at,
            published_at: row.published_at,
            updated_at: row.updated_at,
        })
    }
}

#[async_trait]
impl BlogRepository for PgBlogRepository {
    async fn create(&self, post: &Post) -> Result<(), BlogError> {
        let query = sqlx::query(
            "INSERT INTO blog_posts (id, slug, title, body_md, excerpt, category_slug,
                                     author_user_id, status, tags, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::json, $10)",
        )
        .bind(post.id)
        .bind(&post.slug)
        .bind(&post.title)
        .bind(&post.body_md)
        .bind(&post.excerpt)
        .bind(&post.category_slug)
        .bind(post.author_user_id)
        .bind(post.status.to_string())
        .bind(json_text(&post.tags))
        .bind(post.created_at);
        let inserted = self
            .0
            .run(async |db| match query.execute(db).await {
                Ok(_) => Ok(true),
                // An unknown category is reported as a duplicate slug too: clients know that answer.
                Err(sqlx::Error::Database(error))
                    if error.is_unique_violation() || error.is_foreign_key_violation() =>
                {
                    Ok(false)
                }
                Err(error) => Err(error),
            })
            .await?;
        if !inserted {
            return Err(BlogError::DuplicateSlug(post.slug.clone()));
        }
        Ok(())
    }

    async fn update(&self, post: &Post) -> Result<(), BlogError> {
        let query = sqlx::query(
            "UPDATE blog_posts SET title = $2, body_md = $3, excerpt = $4, category_slug = $5,
                    author_user_id = $6, status = $7, tags = $8::json, published_at = $9, updated_at = $10
             WHERE id = $1",
        )
        .bind(post.id)
        .bind(&post.title)
        .bind(&post.body_md)
        .bind(&post.excerpt)
        .bind(&post.category_slug)
        .bind(post.author_user_id)
        .bind(post.status.to_string())
        .bind(json_text(&post.tags))
        .bind(post.published_at)
        .bind(post.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn get(&self, slug: &str, include_drafts: bool) -> Result<Post, BlogError> {
        let query = sqlx::query_as::<_, Row>(
            "SELECT * FROM blog_posts WHERE slug = $1 AND ($2 OR status = 'published')",
        )
        .bind(slug)
        .bind(include_drafts);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        Ok(row.ok_or(BlogError::NotFound)?.try_into()?)
    }

    async fn list(&self, filter: PostFilter) -> Result<(Vec<Post>, i64), BlogError> {
        let category = filter.category.filter(|slug| !slug.is_empty());
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM blog_posts
             WHERE ($1 OR status = 'published') AND ($2::text IS NULL OR category_slug = $2)",
        )
        .bind(filter.include_drafts)
        .bind(&category);
        let page = sqlx::query_as::<_, Row>(
            "SELECT * FROM blog_posts
             WHERE ($1 OR status = 'published') AND ($2::text IS NULL OR category_slug = $2)
             ORDER BY published_at DESC NULLS LAST, created_at DESC
             OFFSET $3 LIMIT $4",
        )
        .bind(filter.include_drafts)
        .bind(&category)
        .bind((filter.page - 1).saturating_mul(filter.page_size))
        .bind(filter.page_size);
        let total = self.0.run(async |db| count.fetch_one(db).await).await?;
        let rows = self.0.run(async |db| page.fetch_all(db).await).await?;

        let mut posts = rows
            .into_iter()
            .map(Post::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(tag) = filter.tag.filter(|tag| !tag.is_empty()) {
            posts.retain(|post| post.tags.contains(&tag));
        }
        Ok((posts, total))
    }
}
