use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::learning::{PgCatalogueRepository, PgCourseLinks};
use cyberdyne_application::learning as use_cases;
use cyberdyne_domain::learning::{
    CatalogueRepository, EntryKind, LearningModule, LearningPath, LinkedCourse, ModuleChanges,
    PathChanges,
};
use serde::{Deserialize, Serialize};

use super::BySlug;
use crate::auth::Editor;
use crate::http_cache::conditional_json;
use crate::input::{Input, Nothing};
use crate::locale::Locale;
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/learning/modules", get(modules))
        .route("/api/v1/learning/paths", get(paths))
        .route(
            "/api/v1/admin/learning/modules",
            get(all_modules).post(create_module),
        )
        .route(
            "/api/v1/admin/learning/modules/{slug}",
            delete(remove_module).patch(update_module),
        )
        .route(
            "/api/v1/admin/learning/paths",
            get(all_paths).post(create_path),
        )
        .route(
            "/api/v1/admin/learning/paths/{slug}",
            delete(remove_path).patch(update_path),
        )
        .route(
            "/api/v1/admin/learning/paths/{slug}/modules/reorder",
            post(reorder),
        )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateModuleRequest {
    title: String,
    category: String,
    description: String,
    level: String,
    duration: String,
    icon: String,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    course_slugs: Vec<String>,
    slug: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateModuleRequest {
    title: Option<String>,
    category: Option<String>,
    description: Option<String>,
    level: Option<String>,
    duration: Option<String>,
    icon: Option<String>,
    topics: Option<Vec<String>>,
    course_slugs: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreatePathRequest {
    title: String,
    description: String,
    #[serde(default)]
    module_slugs: Vec<String>,
    estimated_time: String,
    icon: String,
    slug: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdatePathRequest {
    title: Option<String>,
    description: Option<String>,
    module_slugs: Option<Vec<String>>,
    estimated_time: Option<String>,
    icon: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReorderRequest {
    module_slugs: Vec<String>,
}

#[derive(Serialize)]
struct CourseResponse {
    slug: String,
    title: String,
    level: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModuleResponse {
    slug: String,
    title: String,
    category: String,
    description: String,
    level: String,
    duration: String,
    icon: String,
    topics: Vec<String>,
    course_slugs: Vec<String>,
    /// Only in lists.
    courses: Vec<CourseResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PathResponse {
    slug: String,
    title: String,
    description: String,
    module_slugs: Vec<String>,
    estimated_time: String,
    icon: String,
}

impl From<CreateModuleRequest> for LearningModule {
    fn from(body: CreateModuleRequest) -> Self {
        Self {
            slug: body.slug.unwrap_or_default(),
            title: body.title,
            category: body.category,
            description: body.description,
            level: body.level,
            duration: body.duration,
            icon: body.icon,
            topics: body.topics,
            course_slugs: body.course_slugs,
        }
    }
}

impl From<UpdateModuleRequest> for ModuleChanges {
    fn from(body: UpdateModuleRequest) -> Self {
        Self {
            title: body.title,
            category: body.category,
            description: body.description,
            level: body.level,
            duration: body.duration,
            icon: body.icon,
            topics: body.topics,
            course_slugs: body.course_slugs,
        }
    }
}

impl From<CreatePathRequest> for LearningPath {
    fn from(body: CreatePathRequest) -> Self {
        Self {
            slug: body.slug.unwrap_or_default(),
            title: body.title,
            description: body.description,
            module_slugs: body.module_slugs,
            estimated_time: body.estimated_time,
            icon: body.icon,
        }
    }
}

impl From<UpdatePathRequest> for PathChanges {
    fn from(body: UpdatePathRequest) -> Self {
        Self {
            title: body.title,
            description: body.description,
            module_slugs: body.module_slugs,
            estimated_time: body.estimated_time,
            icon: body.icon,
        }
    }
}

impl ModuleResponse {
    fn new(module: LearningModule, courses: Vec<LinkedCourse>) -> Self {
        let course = |course: LinkedCourse| CourseResponse {
            slug: course.slug,
            title: course.title,
            level: course.level,
        };
        Self {
            slug: module.slug,
            title: module.title,
            category: module.category,
            description: module.description,
            level: module.level,
            duration: module.duration,
            icon: module.icon,
            topics: module.topics,
            course_slugs: module.course_slugs,
            courses: courses.into_iter().map(course).collect(),
        }
    }
}

impl From<LearningPath> for PathResponse {
    fn from(path: LearningPath) -> Self {
        Self {
            slug: path.slug,
            title: path.title,
            description: path.description,
            module_slugs: path.module_slugs,
            estimated_time: path.estimated_time,
            icon: path.icon,
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgCatalogueRepository, PgCourseLinks) {
    let work = state.unit_of_work();
    let catalogue = PgCatalogueRepository(work.clone());
    let courses = PgCourseLinks(work.clone());
    (work, catalogue, courses)
}

async fn list_modules(state: &AppState, locale: &str) -> Result<Vec<ModuleResponse>, ApiError> {
    let (_, catalogue, courses) = open(state);
    let modules = catalogue.modules(locale).await?;
    let cards = use_cases::course_cards(&courses, &modules, locale).await?;
    let response = |module: LearningModule| {
        let courses = use_cases::linked_courses(&module, &cards);
        ModuleResponse::new(module, courses)
    };
    Ok(modules.into_iter().map(response).collect())
}

async fn list_paths(state: &AppState, locale: &str) -> Result<Vec<PathResponse>, ApiError> {
    let paths = open(state).1.paths(locale).await?;
    Ok(paths.into_iter().map(PathResponse::from).collect())
}

async fn modules(
    State(state): State<AppState>,
    Locale(locale): Locale,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    conditional_json(&headers, &list_modules(&state, locale).await?)
}

async fn paths(
    State(state): State<AppState>,
    Locale(locale): Locale,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    conditional_json(&headers, &list_paths(&state, locale).await?)
}

/// Always in English, for editing.
async fn all_modules(
    State(state): State<AppState>,
    _: Editor,
) -> Result<Json<Vec<ModuleResponse>>, ApiError> {
    Ok(Json(list_modules(&state, "en").await?))
}

/// Always in English, for editing.
async fn all_paths(
    State(state): State<AppState>,
    _: Editor,
) -> Result<Json<Vec<PathResponse>>, ApiError> {
    Ok(Json(list_paths(&state, "en").await?))
}

async fn create_module(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, CreateModuleRequest>,
) -> Result<(StatusCode, Json<ModuleResponse>), ApiError> {
    let (work, catalogue, courses) = open(&state);
    let module = use_cases::create_module(&catalogue, &courses, input.body.into()).await?;
    work.commit().await?;
    let created = ModuleResponse::new(module, Vec::new());
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_module(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, UpdateModuleRequest>,
) -> Result<Json<ModuleResponse>, ApiError> {
    let (work, catalogue, courses) = open(&state);
    let changes = input.body.into();
    let module = use_cases::update_module(&catalogue, &courses, &input.path.slug, changes).await?;
    work.commit().await?;
    Ok(Json(ModuleResponse::new(module, Vec::new())))
}

async fn create_path(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, CreatePathRequest>,
) -> Result<(StatusCode, Json<PathResponse>), ApiError> {
    let (work, catalogue, _) = open(&state);
    let path = use_cases::create_path(&catalogue, input.body.into()).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(path.into())))
}

async fn change_path(
    state: &AppState,
    slug: &str,
    changes: PathChanges,
) -> Result<Json<PathResponse>, ApiError> {
    let (work, catalogue, _) = open(state);
    let path = use_cases::update_path(&catalogue, slug, changes).await?;
    work.commit().await?;
    Ok(Json(path.into()))
}

async fn update_path(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, UpdatePathRequest>,
) -> Result<Json<PathResponse>, ApiError> {
    change_path(&state, &input.path.slug, input.body.into()).await
}

/// The list replaces the path's modules, whatever they were.
async fn reorder(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, ReorderRequest>,
) -> Result<Json<PathResponse>, ApiError> {
    let changes = PathChanges {
        module_slugs: Some(input.body.module_slugs),
        ..PathChanges::default()
    };
    change_path(&state, &input.path.slug, changes).await
}

async fn remove(state: &AppState, kind: EntryKind, slug: &str) -> Result<StatusCode, ApiError> {
    let (work, catalogue, _) = open(state);
    catalogue.delete(kind, slug).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_module(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<StatusCode, ApiError> {
    remove(&state, EntryKind::Module, &input.path.slug).await
}

async fn remove_path(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<StatusCode, ApiError> {
    remove(&state, EntryKind::Path, &input.path.slug).await
}
