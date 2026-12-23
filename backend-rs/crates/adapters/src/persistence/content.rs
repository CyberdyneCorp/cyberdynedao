use async_trait::async_trait;
use cyberdyne_domain::content::{
    AboutPage, ContactIntro, ContactMethod, ContentError, ContentRepository, Project,
    ResourceGroup, ServiceSection, ServicesIntro, TeamMember,
};
use serde::de::DeserializeOwned;
use sqlx::types::Json;

use crate::database::UnitOfWork;

pub struct PgContentRepository(pub UnitOfWork);

impl PgContentRepository {
    /// Reads whole rows as documents, whose fields are named like the columns.
    async fn documents<T>(&self, query: &'static str) -> Result<Vec<T>, ContentError>
    where
        T: DeserializeOwned + Send + Unpin + 'static,
    {
        let query = sqlx::query_scalar::<_, Json<T>>(query);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(|row| row.0).collect())
    }

    async fn page<T>(&self, slug: &str, name: &'static str) -> Result<T, ContentError>
    where
        T: DeserializeOwned + Send + Unpin + 'static,
    {
        let query =
            sqlx::query_scalar::<_, Json<T>>("SELECT payload FROM content_pages WHERE slug = $1")
                .bind(slug);
        let page = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        page.map(|page| page.0).ok_or(ContentError::NotSeeded(name))
    }
}

#[async_trait]
impl ContentRepository for PgContentRepository {
    async fn team(&self) -> Result<Vec<TeamMember>, ContentError> {
        self.documents("SELECT to_json(t) FROM team_members t ORDER BY sort_order, id")
            .await
    }

    async fn projects(&self) -> Result<Vec<Project>, ContentError> {
        let mut projects: Vec<Project> = self
            .documents("SELECT to_json(t) FROM projects t ORDER BY sort_order, id")
            .await?;
        for project in &mut projects {
            project
                .extra_features
                .take_if(|features| features.is_empty());
        }
        Ok(projects)
    }

    async fn service_sections(&self) -> Result<Vec<ServiceSection>, ContentError> {
        self.documents("SELECT to_json(t) FROM service_sections t ORDER BY sort_order, id")
            .await
    }

    async fn contact_methods(&self) -> Result<Vec<ContactMethod>, ContentError> {
        self.documents("SELECT to_json(t) FROM contact_methods t ORDER BY sort_order, id")
            .await
    }

    async fn resource_groups(&self) -> Result<Vec<ResourceGroup>, ContentError> {
        self.documents("SELECT to_json(t) FROM resource_groups t ORDER BY sort_order, id")
            .await
    }

    async fn about_page(&self) -> Result<AboutPage, ContentError> {
        self.page("cyberdyne", "cyberdyne page").await
    }

    async fn services_intro(&self) -> Result<ServicesIntro, ContentError> {
        self.page("services-meta", "services-meta").await
    }

    async fn contact_intro(&self) -> Result<ContactIntro, ContentError> {
        self.page("contact-meta", "contact-meta").await
    }
}
