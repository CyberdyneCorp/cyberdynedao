//! What assistants record on behalf of visitors: asks for the team, and missing topics.

use std::sync::Arc;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::toolbox::{DemandRegistry, HandoffDesk};
use cyberdyne_domain::course_demand::{CourseRequest, CourseRequestRepository};
use cyberdyne_domain::leads::{Ask, AskRepository};
use cyberdyne_domain::notifications::AskNotifier;
use cyberdyne_domain::storage::StorageError;
use sqlx::PgPool;

use crate::database::UnitOfWork;
use crate::persistence::course_demand::PgCourseRequestRepository;
use crate::persistence::leads::PgAskRepository;

pub struct PgHandoffDesk {
    pub pool: PgPool,
    pub notifier: Arc<dyn AskNotifier>,
}

#[async_trait]
impl HandoffDesk for PgHandoffDesk {
    async fn submit(&self, ask: &Ask) -> Result<(), StorageError> {
        let work = UnitOfWork::new(self.pool.clone());
        let saved = PgAskRepository(work.clone()).save(ask).await;
        saved.map_err(StorageError::new)?;
        work.commit().await.map_err(StorageError::new)?;
        self.notifier.ask_received(ask).await;
        Ok(())
    }
}

pub struct PgDemandRegistry(pub PgPool);

#[async_trait]
impl DemandRegistry for PgDemandRegistry {
    async fn record(&self, request: &CourseRequest) -> Result<(), StorageError> {
        let work = UnitOfWork::new(self.0.clone());
        PgCourseRequestRepository(work.clone()).add(request).await?;
        work.commit().await.map_err(StorageError::new)
    }
}
