//! Bulk reads and writes for the Academy seed. Rows go as arrays, a batch per statement.

mod quizzes;

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::academy_seed::{
    AcademySeedRepository, LessonWrite, ReconciledCourse, SeedQuiz,
};
use cyberdyne_domain::courses::{Category, CategoryRepository, Course, CourseRepository, Lesson};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use super::courses::{LessonRow, PgCategoryRepository, PgCourseRepository};
use crate::database::UnitOfWork;

/// Bounds the memory one statement takes; lesson bodies are the largest rows.
const BATCH: usize = 1000;

pub struct PgAcademySeedRepository(pub UnitOfWork);

impl PgAcademySeedRepository {
    async fn upsert_courses(&self, courses: &[ReconciledCourse]) -> Result<(), StorageError> {
        let column = |read: fn(&Course) -> &str| -> Vec<&str> {
            courses.iter().map(|c| read(&c.course)).collect()
        };
        let ids: Vec<_> = courses.iter().map(|c| c.course.id).collect();
        let created: Vec<_> = courses.iter().map(|c| c.course.created_at).collect();
        let published: Vec<_> = courses.iter().map(|c| c.course.published_at).collect();
        let updated: Vec<_> = courses.iter().map(|c| c.course.updated_at).collect();
        let query = sqlx::query(
            "INSERT INTO courses (id, slug, title, description, level, status, created_at,
                                  published_at, updated_at)
             SELECT * FROM unnest($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[],
                                  $6::text[], $7::timestamptz[], $8::timestamptz[],
                                  $9::timestamptz[])
             ON CONFLICT (id) DO UPDATE
             SET description = excluded.description, status = excluded.status,
                 published_at = excluded.published_at, updated_at = excluded.updated_at",
        )
        .bind(ids)
        .bind(column(|course| &course.slug))
        .bind(column(|course| &course.title))
        .bind(column(|course| &course.description))
        .bind(column(|course| course.level.as_str()))
        .bind(column(|course| course.status.as_str()))
        .bind(created)
        .bind(published)
        .bind(updated);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn upsert_lessons(&self, lessons: &[&Lesson]) -> Result<(), StorageError> {
        let text = |read: fn(&Lesson) -> Option<&str>| -> Vec<Option<&str>> {
            lessons.iter().map(|lesson| read(lesson)).collect()
        };
        let query = sqlx::query(
            "INSERT INTO lessons (id, course_id, title, lesson_type, content_url, text_body,
                                  duration, sort_order, created_at, updated_at)
             SELECT * FROM unnest($1::uuid[], $2::uuid[], $3::text[], $4::text[], $5::text[],
                                  $6::text[], $7::text[], $8::int[], $9::timestamptz[],
                                  $10::timestamptz[])
             ON CONFLICT (id) DO UPDATE
             SET content_url = excluded.content_url, text_body = excluded.text_body,
                 duration = excluded.duration, sort_order = excluded.sort_order,
                 updated_at = excluded.updated_at",
        )
        .bind(lessons.iter().map(|l| l.id).collect::<Vec<_>>())
        .bind(lessons.iter().map(|l| l.course_id).collect::<Vec<_>>())
        .bind(text(|lesson| Some(&lesson.title)))
        .bind(text(|lesson| Some(lesson.lesson_type.as_str())))
        .bind(text(|lesson| lesson.content_url.as_deref()))
        .bind(text(|lesson| lesson.text_body.as_deref()))
        .bind(text(|lesson| lesson.duration.as_deref()))
        .bind(lessons.iter().map(|l| l.sort_order).collect::<Vec<_>>())
        .bind(lessons.iter().map(|l| l.created_at).collect::<Vec<_>>())
        .bind(lessons.iter().map(|l| l.updated_at).collect::<Vec<_>>());
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn touch_lessons(&self, lessons: &[&Lesson]) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE lessons SET updated_at = touched.at
             FROM unnest($1::uuid[], $2::timestamptz[]) AS touched (id, at)
             WHERE lessons.id = touched.id",
        )
        .bind(lessons.iter().map(|l| l.id).collect::<Vec<_>>())
        .bind(lessons.iter().map(|l| l.updated_at).collect::<Vec<_>>());
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}

#[async_trait]
impl AcademySeedRepository for PgAcademySeedRepository {
    async fn courses(&self, slugs: &[String]) -> Result<HashMap<String, Course>, StorageError> {
        let found = PgCourseRepository(self.0.clone()).find(slugs).await?;
        let ids: Vec<_> = found.iter().map(|summary| summary.course.id).collect();
        let query = sqlx::query_as::<_, LessonRow>(
            "SELECT * FROM lessons WHERE course_id = ANY($1) ORDER BY sort_order, created_at, id",
        )
        .bind(ids);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let mut lessons: HashMap<Uuid, Vec<Lesson>> = HashMap::new();
        for row in rows {
            let lesson = Lesson::try_from(row)?;
            lessons.entry(lesson.course_id).or_default().push(lesson);
        }
        let complete = found.into_iter().map(|summary| {
            let mut course = summary.course;
            course.lessons = lessons.remove(&course.id).unwrap_or_default();
            (course.slug.clone(), course)
        });
        Ok(complete.collect())
    }

    async fn save_courses(&self, courses: &[ReconciledCourse]) -> Result<(), StorageError> {
        self.upsert_courses(courses).await?;
        let lessons = courses
            .iter()
            .flat_map(|course| course.course.lessons.iter().zip(&course.writes));
        let (mut written, mut touched) = (Vec::new(), Vec::new());
        for (lesson, write) in lessons {
            match write {
                LessonWrite::Insert | LessonWrite::Update => written.push(lesson),
                LessonWrite::Touch => touched.push(lesson),
                LessonWrite::Nothing => {}
            }
        }
        for batch in written.chunks(BATCH) {
            self.upsert_lessons(batch).await?;
        }
        self.touch_lessons(&touched).await
    }

    async fn save_quizzes(
        &self,
        quizzes: &[(Uuid, &SeedQuiz)],
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        quizzes::save(&self.0, quizzes, now).await
    }

    async fn categories(&self) -> Result<Vec<Category>, StorageError> {
        PgCategoryRepository(self.0.clone()).list().await
    }

    async fn save_category(&self, category: &Category) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO categories (id, slug, name, icon, sort_order, parent_id, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (id) DO UPDATE
             SET sort_order = excluded.sort_order, parent_id = excluded.parent_id",
        )
        .bind(category.id)
        .bind(&category.slug)
        .bind(&category.name)
        .bind(&category.icon)
        .bind(category.sort_order)
        .bind(category.parent_id)
        .bind(category.created_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn uncategorised_courses(&self) -> Result<Vec<(Uuid, String)>, StorageError> {
        let query = sqlx::query_as("SELECT id, slug FROM courses WHERE category_id IS NULL");
        self.0.run(async |db| query.fetch_all(db).await).await
    }

    async fn categorise(&self, courses: &[(Uuid, Uuid)]) -> Result<(), StorageError> {
        let (courses, categories): (Vec<_>, Vec<_>) = courses.iter().copied().unzip();
        let query = sqlx::query(
            "UPDATE courses SET category_id = assigned.category
             FROM unnest($1::uuid[], $2::uuid[]) AS assigned (course, category)
             WHERE courses.id = assigned.course",
        )
        .bind(courses)
        .bind(categories);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}
