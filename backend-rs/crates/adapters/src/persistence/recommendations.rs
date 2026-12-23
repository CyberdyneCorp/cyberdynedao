use async_trait::async_trait;
use cyberdyne_domain::analytics::AnalyticsRepository;
use cyberdyne_domain::recommendations::{Candidate, Situation, SituationReader};
use cyberdyne_domain::storage::StorageError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::analytics::PgAnalyticsRepository;
use super::known;
use crate::database::UnitOfWork;

pub struct PgSituationReader(pub PgPool);

#[derive(FromRow)]
struct Row {
    slug: String,
    title: String,
    level: String,
    mandatory: bool,
    sort_order: i32,
}

impl TryFrom<Row> for Candidate {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            level: known(&row.level)?,
            slug: row.slug,
            title: row.title,
            is_mandatory: row.mandatory,
            sort_order: row.sort_order,
        })
    }
}

#[async_trait]
impl SituationReader for PgSituationReader {
    async fn situation(&self, user_id: Uuid) -> Result<Situation, StorageError> {
        let work = UnitOfWork::new(self.0.clone());
        let query = sqlx::query_as::<_, Row>(
            "SELECT slug, title, level, mandatory, sort_order FROM courses
             WHERE status = 'published' ORDER BY level, sort_order, title, slug",
        );
        let rows = work.run(async |db| query.fetch_all(db).await).await?;
        let courses = rows.into_iter().map(Candidate::try_from);
        Ok(Situation {
            courses: courses.collect::<Result<_, _>>()?,
            learner: PgAnalyticsRepository(work).learner(user_id).await?,
        })
    }
}
