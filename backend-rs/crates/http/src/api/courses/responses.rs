use chrono::{DateTime, Utc};
use cyberdyne_domain::courses::{Category, Course, CourseSummary, Lesson};
use cyberdyne_domain::deadlines;
use serde::Serialize;
use uuid::Uuid;

use crate::wire;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryResponse {
    id: Uuid,
    slug: String,
    name: String,
    icon: String,
    sort_order: i32,
    parent_id: Option<Uuid>,
}

impl From<Category> for CategoryResponse {
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            slug: category.slug,
            name: category.name,
            icon: category.icon,
            sort_order: category.sort_order,
            parent_id: category.parent_id,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryResponse {
    id: Uuid,
    slug: String,
    title: String,
    description: String,
    level: &'static str,
    status: &'static str,
    mandatory: bool,
    sort_order: i32,
    lesson_count: i64,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    published_at: Option<DateTime<Utc>>,
    #[serde(with = "wire::optional_timestamp")]
    due_at: Option<DateTime<Utc>>,
    deadline_status: &'static str,
    days_remaining: Option<i64>,
    category: Option<CategoryResponse>,
}

impl SummaryResponse {
    /// Which courses are mandatory, and by when, is only for members to know.
    pub fn new(summary: CourseSummary, is_member: bool, now: DateTime<Utc>) -> Self {
        let CourseSummary {
            course,
            lesson_count,
        } = summary;
        let due_at = course.due_at.filter(|_| is_member);
        Self {
            id: course.id,
            slug: course.slug,
            title: course.title,
            description: course.description,
            level: course.level.as_str(),
            status: course.status.as_str(),
            mandatory: course.mandatory && is_member,
            sort_order: course.sort_order,
            lesson_count,
            created_at: course.created_at,
            published_at: course.published_at,
            due_at,
            deadline_status: deadlines::status(due_at, now).as_str(),
            days_remaining: deadlines::days_remaining(due_at, now),
            category: course.category.map(CategoryResponse::from),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonResponse {
    id: Uuid,
    course_id: Uuid,
    title: String,
    lesson_type: &'static str,
    sort_order: i32,
    content_url: Option<String>,
    text_body: Option<String>,
    duration: Option<String>,
}

impl From<Lesson> for LessonResponse {
    fn from(lesson: Lesson) -> Self {
        Self {
            id: lesson.id,
            course_id: lesson.course_id,
            title: lesson.title,
            lesson_type: lesson.lesson_type.as_str(),
            sort_order: lesson.sort_order,
            content_url: lesson.content_url,
            text_body: lesson.text_body,
            duration: lesson.duration,
        }
    }
}

#[derive(Serialize)]
pub struct DetailResponse {
    #[serde(flatten)]
    summary: SummaryResponse,
    lessons: Vec<LessonResponse>,
}

impl DetailResponse {
    pub fn new(mut course: Course, is_member: bool) -> Self {
        let lessons = std::mem::take(&mut course.lessons);
        let summary = CourseSummary {
            course,
            lesson_count: lessons.len() as i64,
        };
        Self {
            summary: SummaryResponse::new(summary, is_member, Utc::now()),
            lessons: lessons.into_iter().map(LessonResponse::from).collect(),
        }
    }
}

/// As authors see it.
impl From<Course> for DetailResponse {
    fn from(course: Course) -> Self {
        Self::new(course, true)
    }
}
