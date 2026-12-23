use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::courses::{PgCategoryRepository, PgCourseRepository};
use cyberdyne_application::courses as use_cases;
use cyberdyne_domain::courses::{
    CourseChanges, CourseDraft, CourseError, LessonChanges, LessonDraft, LessonType, parse_level,
};
use serde::Deserialize;
use uuid::Uuid;

use super::responses::{DetailResponse, LessonResponse, SummaryResponse};
use super::{ByLesson, BySlug};
use crate::auth::Editor;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

const COURSES: &str = "/api/v1/admin/courses";

pub fn routes() -> Router<AppState> {
    let courses = Router::new()
        .route("/", post(create))
        .route("/reorder", post(reorder))
        .route("/{slug}", patch(update).delete(remove))
        .route("/{slug}/publish", post(publish))
        .route("/{slug}/unpublish", post(unpublish))
        .route("/{slug}/category", put(set_category))
        .route("/{slug}/deadline", put(set_deadline))
        .route("/{slug}/lessons", post(add_lesson))
        .route("/{slug}/lessons/reorder", post(reorder_lessons))
        .route(
            "/{slug}/lessons/{lesson_id}",
            patch(update_lesson).delete(remove_lesson),
        );
    Router::new().nest(COURSES, courses)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRequest {
    title: String,
    #[serde(default)]
    description: String,
    level: String,
    slug: Option<String>,
    #[serde(default)]
    mandatory: bool,
    #[serde(default)]
    sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateRequest {
    title: Option<String>,
    description: Option<String>,
    mandatory: Option<bool>,
    sort_order: Option<i32>,
}

#[derive(Deserialize)]
struct ReorderRequest {
    #[serde(deserialize_with = "wire::pairs")]
    order: Vec<(String, i32)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CategoryRequest {
    category_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeadlineRequest {
    due_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateLessonRequest {
    title: String,
    lesson_type: String,
    content_url: Option<String>,
    text_body: Option<String>,
    duration: Option<String>,
    #[serde(default)]
    sort_order: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateLessonRequest {
    title: Option<String>,
    content_url: Option<String>,
    text_body: Option<String>,
    duration: Option<String>,
    sort_order: Option<i32>,
}

#[derive(Deserialize)]
struct ReorderLessonsRequest {
    #[serde(deserialize_with = "wire::pairs")]
    order: Vec<(Uuid, i32)>,
}

type Detail = Result<Json<DetailResponse>, ApiError>;

fn open(state: &AppState) -> (UnitOfWork, PgCourseRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgCourseRepository(work))
}

async fn create(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, CreateRequest>,
) -> Result<(StatusCode, Json<DetailResponse>), ApiError> {
    let (work, courses) = open(&state);
    let body = input.body;
    let draft = CourseDraft {
        title: body.title,
        description: body.description,
        level: parse_level(&body.level)?,
        slug: body.slug,
        mandatory: body.mandatory,
        sort_order: body.sort_order,
    };
    let course = use_cases::create_course(&courses, draft).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(course.into())))
}

async fn update(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, UpdateRequest>,
) -> Detail {
    let (work, courses) = open(&state);
    let body = input.body;
    let changes = CourseChanges {
        title: body.title,
        description: body.description,
        mandatory: body.mandatory,
        sort_order: body.sort_order,
    };
    let course = use_cases::update_course(&courses, &input.path.slug, changes).await?;
    work.commit().await?;
    Ok(Json(course.into()))
}

async fn publish(state: State<AppState>, _: Editor, input: Input<BySlug>) -> Detail {
    set_published(state, input, true).await
}

async fn unpublish(state: State<AppState>, _: Editor, input: Input<BySlug>) -> Detail {
    set_published(state, input, false).await
}

async fn set_published(
    State(state): State<AppState>,
    input: Input<BySlug>,
    published: bool,
) -> Detail {
    let (work, courses) = open(&state);
    let course = use_cases::set_published(&courses, &input.path.slug, published).await?;
    work.commit().await?;
    Ok(Json(course.into()))
}

async fn set_category(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, CategoryRequest>,
) -> Detail {
    let (work, courses) = open(&state);
    let categories = PgCategoryRepository(work.clone());
    let category_id = input.body.category_id;
    let course =
        use_cases::set_course_category(&courses, &categories, &input.path.slug, category_id)
            .await?;
    work.commit().await?;
    Ok(Json(course.into()))
}

async fn set_deadline(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, DeadlineRequest>,
) -> Detail {
    let (work, courses) = open(&state);
    let course = use_cases::set_deadline(&courses, &input.path.slug, input.body.due_at).await?;
    work.commit().await?;
    Ok(Json(course.into()))
}

async fn remove(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<StatusCode, ApiError> {
    let (work, courses) = open(&state);
    use_cases::delete_course(&courses, &input.path.slug).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reorder(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Nothing, ReorderRequest>,
) -> Result<Json<Vec<SummaryResponse>>, ApiError> {
    let (work, courses) = open(&state);
    let moved = use_cases::reorder_courses(&courses, input.body.order).await;
    let moved = moved.map_err(|error| match error {
        // Here the path does not say which one.
        CourseError::NotFound(slug) => ApiError::not_found(format!("course not found: {slug}")),
        error => error.into(),
    })?;
    work.commit().await?;
    let now = Utc::now();
    let moved = moved.into_iter();
    let moved = moved.map(|course| SummaryResponse::new(course, true, now));
    Ok(Json(moved.collect()))
}

async fn add_lesson(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, CreateLessonRequest>,
) -> Result<(StatusCode, Json<LessonResponse>), ApiError> {
    let (work, courses) = open(&state);
    let body = input.body;
    let lesson_type = LessonType::parse(&body.lesson_type)
        .ok_or_else(|| ApiError::Internal(format!("lesson type {:?}", body.lesson_type)))?;
    let draft = LessonDraft {
        title: body.title,
        lesson_type,
        content_url: body.content_url,
        text_body: body.text_body,
        duration: body.duration,
        sort_order: body.sort_order,
    };
    let lesson = use_cases::add_lesson(&courses, &input.path.slug, draft).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(lesson.into())))
}

async fn update_lesson(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLesson, Nothing, UpdateLessonRequest>,
) -> Result<Json<LessonResponse>, ApiError> {
    let (work, courses) = open(&state);
    let ByLesson { slug, lesson_id } = input.path;
    let body = input.body;
    let changes = LessonChanges {
        title: body.title,
        content_url: body.content_url,
        text_body: body.text_body,
        duration: body.duration,
        sort_order: body.sort_order,
    };
    let lesson = use_cases::update_lesson(&courses, &slug, lesson_id, changes).await?;
    work.commit().await?;
    Ok(Json(lesson.into()))
}

async fn remove_lesson(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLesson>,
) -> Result<StatusCode, ApiError> {
    let (work, courses) = open(&state);
    let ByLesson { slug, lesson_id } = input.path;
    use_cases::delete_lesson(&courses, &slug, lesson_id).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reorder_lessons(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug, Nothing, ReorderLessonsRequest>,
) -> Detail {
    let (work, courses) = open(&state);
    let order = input.body.order;
    let course = use_cases::reorder_lessons(&courses, &input.path.slug, order).await?;
    work.commit().await?;
    Ok(Json(course.into()))
}
