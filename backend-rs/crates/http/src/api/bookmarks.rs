//! The caller's favorites and recently viewed items.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::bookmarks::PgBookmarkRepository;
use cyberdyne_domain::bookmarks::{Bookmark, BookmarkError, BookmarkKind, BookmarkRepository};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Authenticated;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/me/favorites", get(list_favorites).post(add))
        .route("/api/v1/me/favorites/{favorite_id}", delete(remove))
        .route("/api/v1/me/recent", get(list_recent).post(record))
}

#[derive(Deserialize)]
struct Item {
    #[serde(rename = "type")]
    kind: BookmarkKind,
    #[serde(rename = "ref")]
    reference: String,
}

#[derive(Deserialize)]
struct ById {
    favorite_id: Uuid,
}

#[derive(Deserialize)]
struct Recent {
    limit: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FavoriteResponse {
    id: Uuid,
    #[serde(rename = "type")]
    kind: BookmarkKind,
    #[serde(rename = "ref")]
    reference: String,
    #[serde(with = "wire::timestamp")]
    added_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecentResponse {
    id: Uuid,
    #[serde(rename = "type")]
    kind: BookmarkKind,
    #[serde(rename = "ref")]
    reference: String,
    #[serde(with = "wire::timestamp")]
    viewed_at: DateTime<Utc>,
}

impl From<Bookmark> for FavoriteResponse {
    fn from(favorite: Bookmark) -> Self {
        Self {
            id: favorite.id,
            kind: favorite.kind,
            reference: favorite.reference,
            added_at: favorite.at,
        }
    }
}

impl From<Bookmark> for RecentResponse {
    fn from(view: Bookmark) -> Self {
        Self {
            id: view.id,
            kind: view.kind,
            reference: view.reference,
            viewed_at: view.at,
        }
    }
}

impl From<BookmarkError> for ApiError {
    fn from(error: BookmarkError) -> Self {
        match error {
            BookmarkError::FavoriteNotFound(_) => Self::not_found(error.to_string()),
            BookmarkError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgBookmarkRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgBookmarkRepository(work))
}

async fn list_favorites(
    State(state): State<AppState>,
    caller: Authenticated,
) -> Result<Json<Vec<FavoriteResponse>>, ApiError> {
    let user = caller.into_user()?;
    let favorites = open(&state).1.list_favorites(user.user_id).await?;
    Ok(Json(favorites.into_iter().map(Into::into).collect()))
}

async fn add(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, Item>,
) -> Result<(StatusCode, Json<FavoriteResponse>), ApiError> {
    let user = caller.into_user()?;
    let Item { kind, reference } = input.body;
    let favorite = Bookmark::new(user.user_id, kind, reference, Utc::now());
    let (work, repository) = open(&state);
    let favorite = repository.add_favorite(favorite).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(favorite.into())))
}

async fn remove(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ById>,
) -> Result<StatusCode, ApiError> {
    let user = caller.into_user()?;
    let (work, repository) = open(&state);
    let id = input.path.favorite_id;
    repository.remove_favorite(user.user_id, id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_recent(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Recent>,
) -> Result<Json<Vec<RecentResponse>>, ApiError> {
    let user = caller.into_user()?;
    let limit = input.query.limit.unwrap_or(20);
    let views = open(&state).1.list_recent(user.user_id, limit).await?;
    Ok(Json(views.into_iter().map(Into::into).collect()))
}

async fn record(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Nothing, Item>,
) -> Result<(StatusCode, Json<RecentResponse>), ApiError> {
    let user = caller.into_user()?;
    let Item { kind, reference } = input.body;
    let view = Bookmark::new(user.user_id, kind, reference, Utc::now());
    let (work, repository) = open(&state);
    let view = repository.record_view(view).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(view.into())))
}
