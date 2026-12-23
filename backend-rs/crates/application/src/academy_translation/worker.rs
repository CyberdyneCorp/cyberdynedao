//! Works through the queue of courses to translate, next to the workers of other replicas.

use std::sync::Arc;
use std::time::Duration;

use cyberdyne_domain::academy_translation::{
    AcademyTranslations, ClaimedJob, Report, TranslationError, TranslationQueue,
};
use cyberdyne_domain::ai_chat::llm::ChatModel;
use cyberdyne_domain::storage::StorageError;
use tokio::sync::watch;
use tokio::task::JoinSet;

use super::translate_course;

pub const IDLE: Duration = Duration::from_secs(2);

pub struct Worker {
    pub queue: Arc<dyn TranslationQueue>,
    pub academy: Arc<dyn AcademyTranslations>,
    pub model: Arc<dyn ChatModel>,
    /// How long to wait before looking at an empty queue again.
    pub idle: Duration,
}

/// Resolves when the service shuts down, or nobody is left to announce it.
async fn stopped(stop: &watch::Receiver<bool>) {
    let _ = stop.clone().wait_for(|stop| *stop).await;
}

/// Runs `count` workers until `stop` holds `true`. Unfinished jobs then go back to the queue.
pub async fn run_pool(worker: Worker, count: u32, stop: watch::Receiver<bool>) {
    if count == 0 || !worker.resume_interrupted(&stop).await {
        return;
    }
    let worker = Arc::new(worker);
    let mut pool = JoinSet::new();
    for _ in 0..count {
        let (worker, stop) = (worker.clone(), stop.clone());
        pool.spawn(async move { worker.run(&stop).await });
    }
    while let Some(ended) = pool.join_next().await {
        if let Err(error) = ended {
            tracing::error!(%error, "a translation worker died");
        }
    }
}

impl Worker {
    /// Returns `false` when stopped before the database answered. Must come before any claim of
    /// this process, which it would undo.
    async fn resume_interrupted(&self, stop: &watch::Receiver<bool>) -> bool {
        loop {
            match self.queue.release_all().await {
                Ok(0) => return true,
                Ok(jobs) => {
                    tracing::info!(jobs, "requeued interrupted translation jobs on startup");
                    return true;
                }
                Err(error) => tracing::error!(%error, "cannot reach the translation queue"),
            }
            if self.rest(stop).await {
                return false;
            }
        }
    }

    /// Returns whether the service is shutting down.
    async fn rest(&self, stop: &watch::Receiver<bool>) -> bool {
        tokio::select! {
            () = stopped(stop) => true,
            () = tokio::time::sleep(self.idle) => false,
        }
    }

    async fn run(&self, stop: &watch::Receiver<bool>) {
        while !*stop.borrow() {
            let worked = self.run_once(stop).await.unwrap_or_else(|error| {
                tracing::error!(%error, "translation worker iteration errored; continuing");
                false
            });
            if !worked && self.rest(stop).await {
                return;
            }
        }
    }

    /// Returns `false` when there was nothing to do.
    pub async fn run_once(&self, stop: &watch::Receiver<bool>) -> Result<bool, StorageError> {
        let Some(job) = self.queue.claim().await? else {
            return Ok(false);
        };
        tokio::select! {
            outcome = self.translate(&job) => self.record(&job, outcome).await?,
            () = stopped(stop) => self.queue.release(job.id).await?,
        }
        Ok(true)
    }

    async fn translate(&self, job: &ClaimedJob) -> Result<Report, TranslationError> {
        let slug = &job.course_slug;
        let course = self.academy.find_course(slug).await?;
        let course = course.ok_or_else(|| TranslationError::CourseNotFound(slug.clone()))?;
        let (academy, model) = (&*self.academy, &*self.model);
        translate_course(academy, model, course.id, &[&job.language]).await
    }

    /// A passage left in English keeps the language unavailable, so it counts as a failure.
    async fn record(
        &self,
        job: &ClaimedJob,
        outcome: Result<Report, TranslationError>,
    ) -> Result<(), StorageError> {
        let (course, language) = (&job.course_slug, &job.language);
        let problem = match &outcome {
            Ok(report) => report.problem(),
            Err(error) => Some(error.to_string()),
        };
        if let Some(problem) = problem {
            let attempt = job.attempts + 1;
            tracing::warn!(%course, %language, attempt, %problem, "translation job failed");
            return self.queue.fail(job.id, &problem).await;
        }
        let report = outcome.unwrap_or_default();
        let (translated, skipped) = (report.translated, report.skipped);
        tracing::info!(%course, %language, translated, skipped, "translation job done");
        self.queue.finish(job.id).await
    }
}
