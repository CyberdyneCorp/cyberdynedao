use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use cyberdyne_adapters::persistence::courses::PgCategoryRepository;
use cyberdyne_application::courses as use_cases;
use cyberdyne_domain::courses::{CategoryChanges, CategoryDraft, CategoryRepository, CourseError};
use serde::Deserialize;
use uuid::Uuid;

use super::responses::CategoryResponse;
use crate::auth::Editor;
use crate::http_cache::conditional_json;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/categories", get(list))
        .route("/api/v1/admin/categories", post(create))
        .route(
            "/api/v1/admin/categories/{category_id}",
            patch(update).delete(remove),
        )
}

#[derive(Deserialize)]
struct ById {
    category_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRequest {
    name: String,
    slug: Option<String>,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    sort_order: i32,
    parent_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateRequest {
    name: Option<String>,
    icon: Option<String>,
    sort_order: Option<i32>,
    #[serde(default, deserialize_with = "wire::present")]
    parent_id: Option<Option<Uuid>>,
}

/// Unlike elsewhere, invalid text is the caller's fault here.
fn refused(error: CourseError) -> ApiError {
    match error {
        CourseError::Invalid(problem) => ApiError::unprocessable(problem),
        error => error.into(),
    }
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    _: Input,
) -> Result<Response, ApiError> {
    let categories = PgCategoryRepository(state.unit_of_work()).list().await?;
    let categories: Vec<_> = categories.into_iter().map(CategoryResponse::from).collect();
    conditional_json(&headers, &categories)
}

async fn create(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, CreateRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), ApiError> {
    let work = state.unit_of_work();
    let categories = PgCategoryRepository(work.clone());
    let body = input.body;
    let draft = CategoryDraft {
        name: body.name,
        slug: body.slug,
        icon: body.icon,
        sort_order: body.sort_order,
        parent_id: body.parent_id,
    };
    let created = use_cases::create_category(&categories, draft).await;
    let created = created.map_err(refused)?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(created.into())))
}

async fn update(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ById, Nothing, UpdateRequest>,
) -> Result<Json<CategoryResponse>, ApiError> {
    let work = state.unit_of_work();
    let categories = PgCategoryRepository(work.clone());
    let body = input.body;
    let changes = CategoryChanges {
        name: body.name,
        icon: body.icon,
        sort_order: body.sort_order,
        parent_id: body.parent_id,
    };
    let updated = use_cases::update_category(&categories, input.path.category_id, changes).await;
    let updated = updated.map_err(refused)?;
    work.commit().await?;
    Ok(Json(updated.into()))
}

async fn remove(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ById>,
) -> Result<StatusCode, ApiError> {
    let work = state.unit_of_work();
    let categories = PgCategoryRepository(work.clone());
    categories.delete(input.path.category_id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
