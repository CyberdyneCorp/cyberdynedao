use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use cyberdyne_domain::courses::CourseProgressRepository;
use cyberdyne_domain::learning::{CourseLinks, LinkedCourse};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use super::catalogue::translated;
use crate::database::UnitOfWork;
use crate::persistence::courses::PgCourseProgressRepository;

pub struct PgCourseLinks(pub UnitOfWork);

#[async_trait]
impl CourseLinks for PgCourseLinks {
    async fn slugs(&self) -> Result<HashSet<String>, StorageError> {
        let query = sqlx::query_scalar("SELECT slug FROM courses WHERE status = 'published'");
        let slugs: Vec<String> = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(slugs.into_iter().collect())
    }

    async fn cards(&self, locale: &str) -> Result<HashMap<String, LinkedCourse>, StorageError> {
        let query = sqlx::query_as::<_, (String, String, String)>(
            "SELECT c.slug, coalesce(nullif(t.title, ''), c.title), c.level
             FROM courses c
             LEFT JOIN course_translations t ON t.course_id = c.id AND t.language = $1
             WHERE c.status = 'published'",
        )
        .bind(translated(locale));
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let card = |(slug, title, level): (String, String, String)| {
            let key = slug.clone();
            (key, LinkedCourse { slug, title, level })
        };
        Ok(rows.into_iter().map(card).collect())
    }

    async fn percents(&self, user_id: Uuid) -> Result<HashMap<String, i64>, StorageError> {
        let courses = PgCourseProgressRepository(self.0.clone());
        let started = courses.started(user_id).await?.into_iter();
        Ok(started
            .map(|course| (course.slug, course.completion.percent()))
            .collect())
    }
}
