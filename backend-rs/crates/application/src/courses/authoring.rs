use std::collections::HashMap;

use chrono::{DateTime, Utc};
use cyberdyne_domain::courses::{
    CategoryRepository, Course, CourseAccess, CourseChanges, CourseDraft, CourseError,
    CourseRepository, CourseSummary, Lesson, LessonChanges, LessonDraft,
};
use uuid::Uuid;

const SOURCE_LANGUAGE: &str = "en";

async fn load(courses: &dyn CourseRepository, slug: &str) -> Result<Course, CourseError> {
    courses
        .get(slug, CourseAccess::EDITOR, SOURCE_LANGUAGE)
        .await
}

/// Loads a course, changes it and saves it.
async fn edit(
    courses: &dyn CourseRepository,
    slug: &str,
    change: impl FnOnce(&mut Course) -> Result<(), CourseError>,
) -> Result<Course, CourseError> {
    let mut course = load(courses, slug).await?;
    change(&mut course)?;
    courses.update(&course).await?;
    Ok(course)
}

pub async fn create_course(
    courses: &dyn CourseRepository,
    draft: CourseDraft,
) -> Result<Course, CourseError> {
    let course = Course::new(draft, Utc::now())?;
    courses.create(&course).await?;
    Ok(course)
}

pub async fn update_course(
    courses: &dyn CourseRepository,
    slug: &str,
    changes: CourseChanges,
) -> Result<Course, CourseError> {
    edit(courses, slug, |course| course.change(changes)).await
}

pub async fn set_published(
    courses: &dyn CourseRepository,
    slug: &str,
    published: bool,
) -> Result<Course, CourseError> {
    let change = |course: &mut Course| {
        if published {
            course.publish(Utc::now());
        } else {
            course.unpublish(Utc::now());
        }
        Ok(())
    };
    edit(courses, slug, change).await
}

/// `None` clears it.
pub async fn set_deadline(
    courses: &dyn CourseRepository,
    slug: &str,
    due_at: Option<DateTime<Utc>>,
) -> Result<Course, CourseError> {
    let change = |course: &mut Course| {
        course.set_deadline(due_at, Utc::now());
        Ok(())
    };
    edit(courses, slug, change).await
}

/// `None` leaves the course uncategorised.
pub async fn set_course_category(
    courses: &dyn CourseRepository,
    categories: &dyn CategoryRepository,
    slug: &str,
    category_id: Option<Uuid>,
) -> Result<Course, CourseError> {
    let mut course = load(courses, slug).await?;
    course.category = match category_id {
        Some(id) => Some(
            categories
                .get(id)
                .await?
                .ok_or(CourseError::CategoryNotFound)?,
        ),
        None => None,
    };
    courses.set_category(course.id, category_id).await?;
    Ok(course)
}

pub async fn delete_course(courses: &dyn CourseRepository, slug: &str) -> Result<(), CourseError> {
    let course = find_one(courses, slug).await?.course;
    Ok(courses.delete(course.id).await?)
}

async fn find_one(
    courses: &dyn CourseRepository,
    slug: &str,
) -> Result<CourseSummary, CourseError> {
    let found = courses.find(&[slug.to_owned()]).await?.pop();
    found.ok_or_else(|| CourseError::NotFound(slug.to_owned()))
}

/// Moves several courses at once, and returns them in the order given.
pub async fn reorder_courses(
    courses: &dyn CourseRepository,
    order: Vec<(String, i32)>,
) -> Result<Vec<CourseSummary>, CourseError> {
    let slugs: Vec<_> = order.iter().map(|(slug, _)| slug.clone()).collect();
    let found = courses.find(&slugs).await?.into_iter();
    let mut by_slug: HashMap<_, _> = found
        .map(|summary| (summary.course.slug.clone(), summary))
        .collect();
    let mut moved = Vec::with_capacity(order.len());
    for (slug, position) in order {
        let mut summary = by_slug.remove(&slug).ok_or(CourseError::NotFound(slug))?;
        summary.course.sort_order = position;
        moved.push(summary);
    }
    let positions: Vec<_> = moved
        .iter()
        .map(|summary| (summary.course.id, summary.course.sort_order))
        .collect();
    courses.set_positions(&positions).await?;
    Ok(moved)
}

pub async fn add_lesson(
    courses: &dyn CourseRepository,
    slug: &str,
    draft: LessonDraft,
) -> Result<Lesson, CourseError> {
    let course = find_one(courses, slug).await?.course;
    let lesson = Lesson::new(course.id, draft, Utc::now())?;
    courses.create_lesson(&lesson).await?;
    Ok(lesson)
}

pub async fn update_lesson(
    courses: &dyn CourseRepository,
    slug: &str,
    lesson_id: Uuid,
    changes: LessonChanges,
) -> Result<Lesson, CourseError> {
    let mut course = load(courses, slug).await?;
    let lesson = course.lesson_mut(lesson_id)?;
    lesson.change(changes, Utc::now())?;
    courses.update_lesson(lesson).await?;
    Ok(lesson.clone())
}

pub async fn delete_lesson(
    courses: &dyn CourseRepository,
    slug: &str,
    lesson_id: Uuid,
) -> Result<(), CourseError> {
    load(courses, slug).await?.lesson_mut(lesson_id)?;
    Ok(courses.delete_lesson(lesson_id).await?)
}

/// Lessons left out keep their position, and ids of other courses are ignored.
pub async fn reorder_lessons(
    courses: &dyn CourseRepository,
    slug: &str,
    order: Vec<(Uuid, i32)>,
) -> Result<Course, CourseError> {
    let mut course = load(courses, slug).await?;
    let mut positions = Vec::new();
    for (id, position) in order {
        if let Ok(lesson) = course.lesson_mut(id) {
            lesson.sort_order = position;
            positions.push((id, position));
        }
    }
    course.lessons.sort_by_key(|lesson| lesson.sort_order);
    courses.set_lesson_positions(&positions).await?;
    Ok(course)
}
