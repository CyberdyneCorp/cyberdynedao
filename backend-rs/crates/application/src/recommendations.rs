//! Next courses for a learner: rules pick them, and a language model introduces them.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cyberdyne_domain::ai_chat::llm::{ChatModel, ProviderError};
use cyberdyne_domain::analytics::LearnerCounts;
use cyberdyne_domain::recommendations::{Recommendation, Recommendations, SituationReader};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use crate::completion::ask;

const ADVISOR: &str = "You are an encouraging learning advisor for Cyberdyne Academy. Given a \
    learner's progress and a shortlist of recommended courses, write a warm 2-3 sentence intro \
    that motivates them to start the shortlist. Do not invent courses beyond the ones listed, do \
    not ask questions, and do not mention that you are an AI.";

const NOTHING_TO_RECOMMEND: &str =
    "There are no published courses yet - check back soon as the Academy catalogue grows.";

#[derive(Debug, thiserror::Error)]
pub enum RecommendError {
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Each learner's latest recommendations: apps ask at every launch, and a model answers slowly.
pub struct RecommendationsCache {
    lifetime: Duration,
    entries: Mutex<HashMap<Uuid, (Instant, Recommendations)>>,
}

impl RecommendationsCache {
    pub fn new(lifetime: Duration) -> Self {
        Self {
            lifetime,
            entries: Mutex::default(),
        }
    }

    pub fn get(&self, user_id: Uuid, now: Instant) -> Option<Recommendations> {
        let entries = self.entries();
        let (stored, value) = entries.get(&user_id)?;
        self.is_fresh(*stored, now).then(|| value.clone())
    }

    pub fn set(&self, user_id: Uuid, value: Recommendations, now: Instant) {
        let mut entries = self.entries();
        // Learners who do not come back must not accumulate.
        entries.retain(|_, (stored, _)| self.is_fresh(*stored, now));
        entries.insert(user_id, (now, value));
    }

    fn is_fresh(&self, stored: Instant, now: Instant) -> bool {
        now.duration_since(stored) < self.lifetime
    }

    fn entries(&self) -> MutexGuard<'_, HashMap<Uuid, (Instant, Recommendations)>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub async fn recommend(
    reader: &dyn SituationReader,
    model: &dyn ChatModel,
    cache: &RecommendationsCache,
    user_id: Uuid,
    now: Instant,
) -> Result<Recommendations, RecommendError> {
    if let Some(cached) = cache.get(user_id, now) {
        return Ok(cached);
    }
    let situation = reader.situation(user_id).await?;
    let learner = situation.learner.clone();
    let courses = situation.shortlist();
    let summary = if courses.is_empty() {
        NOTHING_TO_RECOMMEND.to_owned()
    } else {
        ask(model, ADVISOR, &introduction_prompt(&learner, &courses)).await?
    };
    let recommendations = Recommendations { summary, courses };
    cache.set(user_id, recommendations.clone(), now);
    Ok(recommendations)
}

fn introduction_prompt(learner: &LearnerCounts, courses: &[Recommendation]) -> String {
    let courses: Vec<_> = courses
        .iter()
        .map(|course| format!("{} ({})", course.title, course.level))
        .collect();
    format!(
        "Learner progress: {} modules completed, {}/{} quizzes passed, {} certificates earned.\n\
         Recommended courses: {}.\n\
         Write the intro.",
        learner.completed_modules,
        learner.quizzes_passed,
        learner.quizzes_attempted,
        learner.certificates,
        courses.join("; "),
    )
}
