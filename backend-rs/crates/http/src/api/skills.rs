//! A learner's mastery of each skill, their weak areas and what to study next.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_adapters::persistence::skills::PgSkillRepository;
use cyberdyne_domain::skills::{Skill, SkillMap, SkillRepository};
use serde::Serialize;

use crate::auth::Authenticated;
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/skills/me", get(mine))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SkillResponse {
    id: String,
    name: String,
    domain: String,
    mastery: i64,
    course_count: usize,
    weak: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SkillMapResponse {
    skills: Vec<SkillResponse>,
    weak_areas: Vec<String>,
    suggestions: Vec<String>,
}

impl From<Skill> for SkillResponse {
    fn from(skill: Skill) -> Self {
        Self {
            id: skill.slug,
            name: skill.name,
            domain: skill.domain,
            mastery: skill.mastery,
            course_count: skill.course_count,
            weak: skill.is_weak,
        }
    }
}

async fn mine(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<SkillMapResponse>, ApiError> {
    let user = caller.into_user()?;
    let repository = PgSkillRepository(state.unit_of_work());
    let map = SkillMap::new(repository.progress(user.user_id).await?);
    Ok(Json(SkillMapResponse {
        skills: map.skills.into_iter().map(SkillResponse::from).collect(),
        weak_areas: map.weak_areas,
        suggestions: map.suggestions,
    }))
}
