//! A learner's badges, with the progress towards those not earned yet.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::achievements::PgAchievementRepository;
use cyberdyne_application::achievements as use_cases;
use cyberdyne_domain::achievements::AchievementStatus;
use serde::Serialize;

use crate::auth::Authenticated;
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/achievements/me", get(mine))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AchievementResponse {
    id: &'static str,
    key: &'static str,
    title: &'static str,
    description: &'static str,
    icon: &'static str,
    #[serde(with = "wire::optional_timestamp")]
    earned_at: Option<DateTime<Utc>>,
    progress: Progress,
}

#[derive(Serialize)]
struct Progress {
    current: i64,
    target: i64,
}

impl From<AchievementStatus> for AchievementResponse {
    fn from(status: AchievementStatus) -> Self {
        let achievement = status.achievement;
        Self {
            id: achievement.key,
            key: achievement.key,
            title: achievement.title,
            description: achievement.description,
            icon: achievement.icon,
            earned_at: status.earned_at,
            progress: Progress {
                current: status.current,
                target: achievement.target,
            },
        }
    }
}

async fn mine(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<Vec<AchievementResponse>>, ApiError> {
    let user = caller.into_user()?;
    let work = state.unit_of_work();
    let repository = PgAchievementRepository(work.clone());
    let award = use_cases::award(&repository, user.user_id).await?;
    if award.is_new {
        work.commit().await?;
    }
    let statuses = award.statuses.into_iter();
    Ok(Json(statuses.map(AchievementResponse::from).collect()))
}
