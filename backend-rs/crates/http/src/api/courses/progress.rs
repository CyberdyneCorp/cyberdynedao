use axum::extract::State;
use axum::routing::{get, put};
use axum::{Json, Router};
use cyberdyne_adapters::persistence::courses::{
    PgCourseCertificateRepository, PgCourseProgressRepository,
};
use cyberdyne_application::courses as use_cases;
use cyberdyne_domain::courses::{
    CourseProgress, CourseProgressRepository, LessonStanding, StartedCourse,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{ByLesson, BySlug, learning};
use crate::auth::Person;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/courses/me/progress", get(overview))
        .route("/api/v1/courses/{slug}/progress", get(read))
        .route(
            "/api/v1/courses/{slug}/lessons/{lesson_id}/progress",
            put(record),
        )
}

#[derive(Deserialize)]
struct ProgressRequest {
    percent: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LessonResponse {
    lesson_id: Uuid,
    title: String,
    percent: i32,
    completed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressResponse {
    course_id: Uuid,
    slug: String,
    total_lessons: i64,
    completed_lessons: i64,
    percent: i64,
    completed: bool,
    lessons: Vec<LessonResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OverviewResponse {
    slug: String,
    total_lessons: i64,
    completed_lessons: i64,
    percent: i64,
    completed: bool,
}

impl From<LessonStanding> for LessonResponse {
    fn from(standing: LessonStanding) -> Self {
        Self {
            lesson_id: standing.lesson.id,
            title: standing.lesson.title,
            percent: standing.percent,
            completed: standing.completed,
        }
    }
}

impl From<CourseProgress> for ProgressResponse {
    fn from(progress: CourseProgress) -> Self {
        let completion = progress.completion;
        let lessons = progress.lessons.into_iter();
        Self {
            course_id: progress.course_id,
            slug: progress.slug,
            total_lessons: completion.total,
            completed_lessons: completion.completed,
            percent: completion.percent(),
            completed: completion.is_complete(),
            lessons: lessons.map(LessonResponse::from).collect(),
        }
    }
}

impl From<StartedCourse> for OverviewResponse {
    fn from(course: StartedCourse) -> Self {
        Self {
            slug: course.slug,
            total_lessons: course.completion.total,
            completed_lessons: course.completion.completed,
            percent: course.completion.percent(),
            completed: course.completion.is_complete(),
        }
    }
}

/// Courses the learner has completed a lesson of.
async fn overview(
    State(state): State<AppState>,
    Person(user): Person,
    _: Input,
) -> Result<Json<Vec<OverviewResponse>>, ApiError> {
    let progress = PgCourseProgressRepository(state.unit_of_work());
    let started = progress.started(user.user_id).await?;
    let started = started.into_iter().map(OverviewResponse::from).collect();
    Ok(Json(started))
}

async fn read(
    State(state): State<AppState>,
    Person(user): Person,
    input: Input<BySlug>,
) -> Result<Json<ProgressResponse>, ApiError> {
    let progress = PgCourseProgressRepository(state.unit_of_work());
    let slug = &input.path.slug;
    let progress = use_cases::course_progress(&progress, user.user_id, slug).await?;
    Ok(Json(progress.into()))
}

async fn record(
    State(state): State<AppState>,
    Person(user): Person,
    input: Input<ByLesson, Nothing, ProgressRequest>,
) -> Result<Json<ProgressResponse>, ApiError> {
    let work = state.unit_of_work();
    let progress = PgCourseProgressRepository(work.clone());
    let certificates = PgCourseCertificateRepository(work.clone());
    let ByLesson { slug, lesson_id } = input.path;
    let recorded = learning(&state, &progress, &certificates)
        .set_lesson_progress(user.user_id, &slug, lesson_id, input.body.percent)
        .await?;
    work.commit().await?;
    Ok(Json(recorded.into()))
}
