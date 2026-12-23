use async_trait::async_trait;
use cyberdyne_domain::ai_chat::toolbox::CatalogReader;
use cyberdyne_domain::blog::{BlogError, BlogRepository, Post, PostFilter};
use cyberdyne_domain::content::{ContentRepository, Project};
use cyberdyne_domain::course_finder::{CatalogEntry, CatalogTexts};
use cyberdyne_domain::courses::{
    Course, CourseAccess, CourseError, CourseFilter, CourseLevel, CourseRepository, CourseSummary,
};
use cyberdyne_domain::learning::{CatalogueRepository, LearningModule, LearningPath};
use cyberdyne_domain::marketplace::{MarketplaceError, MarketplaceRepository, Product};
use cyberdyne_domain::quizzes::{Quiz, QuizError, QuizRepository};
use cyberdyne_domain::storage::StorageError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::blog::PgBlogRepository;
use crate::persistence::content::PgContentRepository;
use crate::persistence::courses::PgCourseRepository;
use crate::persistence::learning::PgCatalogueRepository;
use crate::persistence::marketplace::PgMarketplaceRepository;
use crate::persistence::quizzes::PgQuizRepository;

const ENGLISH: &str = "en";
const PUBLISHED: CourseAccess = CourseAccess {
    include_drafts: false,
    first_lesson_only: false,
};
const BLOG_PAGE: i64 = 10;

/// Published content.
#[derive(Clone)]
pub struct PgCatalog(pub PgPool);

/// A published course, with one of its lessons unless it has none.
#[derive(FromRow)]
struct TextRow {
    slug: String,
    title: String,
    description: String,
    lesson_id: Option<Uuid>,
    lesson_title: Option<String>,
}

impl PgCatalog {
    fn work(&self) -> UnitOfWork {
        UnitOfWork::new(self.0.clone())
    }
}

#[async_trait]
impl CatalogReader for PgCatalog {
    async fn projects(&self) -> Result<Vec<Project>, StorageError> {
        let projects = PgContentRepository(self.work()).projects().await;
        projects.map_err(StorageError::new)
    }

    async fn module(&self, slug: &str) -> Result<Option<LearningModule>, StorageError> {
        let modules = PgCatalogueRepository(self.work()).modules(ENGLISH).await?;
        Ok(modules.into_iter().find(|module| module.slug == slug))
    }

    async fn paths(&self) -> Result<Vec<LearningPath>, StorageError> {
        PgCatalogueRepository(self.work()).paths(ENGLISH).await
    }

    async fn product(&self, slug: &str) -> Result<Option<Product>, StorageError> {
        match PgMarketplaceRepository(self.work()).get_product(slug).await {
            Ok(product) => Ok(Some(product)),
            Err(MarketplaceError::ProductNotFound(_)) => Ok(None),
            Err(error) => Err(StorageError::new(error)),
        }
    }

    async fn courses(
        &self,
        level: Option<CourseLevel>,
    ) -> Result<Vec<CourseSummary>, StorageError> {
        let filter = CourseFilter {
            level,
            include_drafts: false,
            locale: ENGLISH,
            limit: None,
            offset: 0,
        };
        PgCourseRepository(self.work()).list(filter).await
    }

    async fn course(&self, slug: &str) -> Result<Option<Course>, StorageError> {
        let courses = PgCourseRepository(self.work());
        match courses.get(slug, PUBLISHED, ENGLISH).await {
            Ok(course) => Ok(Some(course)),
            Err(CourseError::NotFound(_)) => Ok(None),
            Err(error) => Err(StorageError::new(error)),
        }
    }

    async fn quiz(&self, lesson_id: Uuid) -> Result<Option<Quiz>, StorageError> {
        let quizzes = PgQuizRepository(self.work());
        match quizzes.get(lesson_id, ENGLISH).await {
            Ok(quiz) => Ok(Some(quiz)),
            Err(QuizError::NotFound) => Ok(None),
            Err(error) => Err(StorageError::new(error)),
        }
    }

    async fn blog_posts(
        &self,
        category: Option<&str>,
        tag: Option<&str>,
    ) -> Result<(Vec<Post>, i64), StorageError> {
        let given = |text: Option<&str>| text.filter(|text| !text.is_empty()).map(str::to_owned);
        let filter = PostFilter {
            category: given(category),
            tag: given(tag),
            include_drafts: false,
            page: 1,
            page_size: BLOG_PAGE,
        };
        let posts = PgBlogRepository(self.work()).list(filter).await;
        posts.map_err(StorageError::new)
    }

    async fn blog_post(&self, slug: &str) -> Result<Option<Post>, StorageError> {
        match PgBlogRepository(self.work()).get(slug, false).await {
            Ok(post) => Ok(Some(post)),
            Err(BlogError::NotFound) => Ok(None),
            Err(error) => Err(StorageError::new(error)),
        }
    }
}

#[async_trait]
impl CatalogTexts for PgCatalog {
    /// One query for the whole catalogue: reading course by course would take thousands.
    async fn entries(&self) -> Result<Vec<CatalogEntry>, StorageError> {
        let rows: Vec<TextRow> = sqlx::query_as(
            "SELECT c.slug, c.title, c.description, l.id AS lesson_id, l.title AS lesson_title
             FROM courses c LEFT JOIN lessons l ON l.course_id = c.id
             WHERE c.status = 'published'
             ORDER BY c.level, c.sort_order, c.title, c.slug, l.sort_order",
        )
        .fetch_all(&self.0)
        .await
        .map_err(StorageError::new)?;
        let mut entries: Vec<CatalogEntry> = Vec::new();
        for row in rows {
            if entries
                .last()
                .is_none_or(|last| last.course_slug != row.slug)
            {
                let text = format!("{}. {}", row.title, row.description);
                entries.push(CatalogEntry {
                    course_slug: row.slug.clone(),
                    lesson_id: None,
                    text: text.trim().to_owned(),
                });
            }
            if let (Some(id), Some(title)) = (row.lesson_id, row.lesson_title) {
                entries.push(CatalogEntry {
                    course_slug: row.slug,
                    lesson_id: Some(id),
                    text: format!("{} — {title}", row.title),
                });
            }
        }
        Ok(entries)
    }
}
