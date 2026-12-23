use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::courses::{
    Category, Course, CourseAccess, CourseError, CourseFilter, CourseLevel, CourseRepository,
    CourseSummary, Lesson,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::known;

pub struct PgCourseRepository(pub UnitOfWork);

/// The language of the base rows, which have no translations.
const SOURCE_LANGUAGE: &str = "en";

/// Counts lessons without reading them. `$1` is the language.
const SELECT_COURSES: &str = "
    SELECT c.id, c.slug, coalesce(nullif(t.title, ''), c.title) AS title,
           coalesce(nullif(t.description, ''), c.description) AS description,
           c.level, c.status, c.mandatory, c.sort_order, c.created_at, c.published_at,
           c.updated_at, c.due_at, coalesce(n.lessons, 0) AS lesson_count,
           g.id AS category_id, g.slug AS category_slug, g.name AS category_name,
           g.icon AS category_icon, g.sort_order AS category_sort_order,
           g.parent_id AS category_parent_id, g.created_at AS category_created_at
    FROM courses c
    LEFT JOIN course_translations t ON t.course_id = c.id AND t.language = $1
    LEFT JOIN categories g ON g.id = c.category_id
    LEFT JOIN (SELECT course_id, count(*) AS lessons FROM lessons GROUP BY course_id) n
           ON n.course_id = c.id";

#[derive(FromRow)]
struct CourseRow {
    id: Uuid,
    slug: String,
    title: String,
    description: String,
    level: String,
    status: String,
    mandatory: bool,
    sort_order: i32,
    created_at: DateTime<Utc>,
    published_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    lesson_count: i64,
    #[sqlx(flatten)]
    category: CategoryColumns,
}

/// All null for a course without a category.
#[derive(FromRow)]
struct CategoryColumns {
    category_id: Option<Uuid>,
    category_slug: Option<String>,
    category_name: Option<String>,
    category_icon: Option<String>,
    category_sort_order: Option<i32>,
    category_parent_id: Option<Uuid>,
    category_created_at: Option<DateTime<Utc>>,
}

impl CategoryColumns {
    fn into_category(self) -> Option<Category> {
        Some(Category {
            id: self.category_id?,
            slug: self.category_slug?,
            name: self.category_name?,
            icon: self.category_icon?,
            sort_order: self.category_sort_order?,
            parent_id: self.category_parent_id,
            created_at: self.category_created_at?,
        })
    }
}

impl TryFrom<CourseRow> for CourseSummary {
    type Error = StorageError;

    fn try_from(row: CourseRow) -> Result<Self, StorageError> {
        let course = Course {
            id: row.id,
            slug: row.slug,
            title: row.title,
            description: row.description,
            level: known(&row.level)?,
            status: known(&row.status)?,
            mandatory: row.mandatory,
            sort_order: row.sort_order,
            created_at: row.created_at,
            published_at: row.published_at,
            updated_at: row.updated_at,
            due_at: row.due_at,
            category: row.category.into_category(),
            lessons: Vec::new(),
        };
        Ok(Self {
            course,
            lesson_count: row.lesson_count,
        })
    }
}

#[derive(FromRow)]
pub(in crate::persistence) struct LessonRow {
    id: Uuid,
    course_id: Uuid,
    title: String,
    lesson_type: String,
    sort_order: i32,
    content_url: Option<String>,
    text_body: Option<String>,
    duration: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<LessonRow> for Lesson {
    type Error = StorageError;

    fn try_from(row: LessonRow) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            course_id: row.course_id,
            title: row.title,
            lesson_type: known(&row.lesson_type)?,
            sort_order: row.sort_order,
            content_url: row.content_url,
            text_body: row.text_body,
            duration: row.duration,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

fn summaries(rows: Vec<CourseRow>) -> Result<Vec<CourseSummary>, StorageError> {
    rows.into_iter().map(CourseSummary::try_from).collect()
}

/// `None` when nothing needs translating.
fn translated(locale: &str) -> Option<&str> {
    Some(locale).filter(|locale| *locale != SOURCE_LANGUAGE)
}

async fn select_lessons(
    db: &mut PgConnection,
    course_id: Uuid,
    language: Option<&str>,
    first_only: bool,
) -> Result<Vec<LessonRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, course_id, title, lesson_type, sort_order, duration, created_at, updated_at,
                CASE WHEN readable THEN content_url END AS content_url,
                CASE WHEN readable THEN text_body END AS text_body
         FROM (SELECT l.id, l.course_id, coalesce(nullif(t.title, ''), l.title) AS title,
                      l.lesson_type, l.sort_order, l.duration, l.created_at, l.updated_at,
                      l.content_url, coalesce(nullif(t.text_body, ''), l.text_body) AS text_body,
                      NOT $3 OR row_number() OVER (ORDER BY l.sort_order, l.created_at, l.id) = 1
                          AS readable
               FROM lessons l
               LEFT JOIN lesson_translations t ON t.lesson_id = l.id AND t.language = $2
               WHERE l.course_id = $1) lesson
         ORDER BY sort_order, created_at, id",
    )
    .bind(course_id)
    .bind(language)
    .bind(first_only)
    .fetch_all(db)
    .await
}

impl PgCourseRepository {
    async fn move_rows(&self, sql: &str, positions: &[(Uuid, i32)]) -> Result<(), StorageError> {
        let (ids, positions): (Vec<_>, Vec<_>) = positions.iter().copied().unzip();
        let query = sqlx::query(sql).bind(ids).bind(positions);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn delete_row(&self, sql: &str, id: Uuid) -> Result<(), StorageError> {
        let query = sqlx::query(sql).bind(id);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}

#[async_trait]
impl CourseRepository for PgCourseRepository {
    async fn list(&self, filter: CourseFilter<'_>) -> Result<Vec<CourseSummary>, StorageError> {
        let sql = format!(
            "{SELECT_COURSES}
             WHERE ($2 OR c.status = 'published') AND ($3::text IS NULL OR c.level = $3)
             ORDER BY c.level, c.sort_order, c.title, c.slug LIMIT $4 OFFSET $5"
        );
        let query = sqlx::query_as(&sql)
            .bind(translated(filter.locale))
            .bind(filter.include_drafts)
            .bind(filter.level.map(CourseLevel::as_str))
            .bind(filter.limit)
            .bind(filter.offset);
        summaries(self.0.run(async |db| query.fetch_all(db).await).await?)
    }

    async fn find(&self, slugs: &[String]) -> Result<Vec<CourseSummary>, StorageError> {
        let sql = format!("{SELECT_COURSES} WHERE c.slug = ANY($2)");
        let query = sqlx::query_as(&sql).bind(None::<&str>).bind(slugs);
        summaries(self.0.run(async |db| query.fetch_all(db).await).await?)
    }

    async fn get(
        &self,
        slug: &str,
        access: CourseAccess,
        locale: &str,
    ) -> Result<Course, CourseError> {
        let language = translated(locale);
        let sql = format!("{SELECT_COURSES} WHERE c.slug = $2 AND ($3 OR c.status = 'published')");
        let query = sqlx::query_as::<_, CourseRow>(&sql)
            .bind(language)
            .bind(slug)
            .bind(access.include_drafts);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        let row = row.await?;
        let row = row.ok_or_else(|| CourseError::NotFound(slug.to_owned()))?;
        let mut course = CourseSummary::try_from(row)?.course;
        let first_only = access.first_lesson_only;
        let lessons = self
            .0
            .run(async |db| select_lessons(db, course.id, language, first_only).await)
            .await?;
        course.lessons = lessons
            .into_iter()
            .map(Lesson::try_from)
            .collect::<Result<_, _>>()?;
        Ok(course)
    }

    async fn title(&self, slug: &str) -> Result<Option<String>, StorageError> {
        let query = sqlx::query_scalar("SELECT title FROM courses WHERE slug = $1").bind(slug);
        self.0.run(async |db| query.fetch_optional(db).await).await
    }

    async fn create(&self, course: &Course) -> Result<(), CourseError> {
        let query = sqlx::query(
            "INSERT INTO courses (id, slug, title, description, level, status, mandatory,
                                  sort_order, created_at, published_at, updated_at, due_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(course.id)
        .bind(&course.slug)
        .bind(&course.title)
        .bind(&course.description)
        .bind(course.level.as_str())
        .bind(course.status.as_str())
        .bind(course.mandatory)
        .bind(course.sort_order)
        .bind(course.created_at)
        .bind(course.published_at)
        .bind(course.updated_at)
        .bind(course.due_at);
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        match inserted.rows_affected() {
            0 => Err(CourseError::DuplicateSlug(course.slug.clone())),
            _ => Ok(()),
        }
    }

    async fn update(&self, course: &Course) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE courses SET title = $2, description = $3, status = $4, mandatory = $5,
                    sort_order = $6, published_at = $7, updated_at = $8, due_at = $9
             WHERE id = $1",
        )
        .bind(course.id)
        .bind(&course.title)
        .bind(&course.description)
        .bind(course.status.as_str())
        .bind(course.mandatory)
        .bind(course.sort_order)
        .bind(course.published_at)
        .bind(course.updated_at)
        .bind(course.due_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn set_category(&self, id: Uuid, category_id: Option<Uuid>) -> Result<(), StorageError> {
        let query = sqlx::query("UPDATE courses SET category_id = $2 WHERE id = $1")
            .bind(id)
            .bind(category_id);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn set_positions(&self, positions: &[(Uuid, i32)]) -> Result<(), StorageError> {
        let sql = "UPDATE courses SET sort_order = moved.position
                   FROM unnest($1::uuid[], $2::int[]) AS moved (id, position)
                   WHERE courses.id = moved.id";
        self.move_rows(sql, positions).await
    }

    async fn delete(&self, id: Uuid) -> Result<(), StorageError> {
        self.delete_row("DELETE FROM courses WHERE id = $1", id)
            .await
    }

    async fn create_lesson(&self, lesson: &Lesson) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO lessons (id, course_id, title, lesson_type, content_url, text_body,
                                  duration, sort_order, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(lesson.id)
        .bind(lesson.course_id)
        .bind(&lesson.title)
        .bind(lesson.lesson_type.as_str())
        .bind(&lesson.content_url)
        .bind(&lesson.text_body)
        .bind(&lesson.duration)
        .bind(lesson.sort_order)
        .bind(lesson.created_at)
        .bind(lesson.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn update_lesson(&self, lesson: &Lesson) -> Result<(), StorageError> {
        let query = sqlx::query(
            "UPDATE lessons SET title = $2, content_url = $3, text_body = $4, duration = $5,
                    sort_order = $6, updated_at = $7
             WHERE id = $1",
        )
        .bind(lesson.id)
        .bind(&lesson.title)
        .bind(&lesson.content_url)
        .bind(&lesson.text_body)
        .bind(&lesson.duration)
        .bind(lesson.sort_order)
        .bind(lesson.updated_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn set_lesson_positions(&self, positions: &[(Uuid, i32)]) -> Result<(), StorageError> {
        let sql = "UPDATE lessons SET sort_order = moved.position
                   FROM unnest($1::uuid[], $2::int[]) AS moved (id, position)
                   WHERE lessons.id = moved.id";
        self.move_rows(sql, positions).await
    }

    async fn delete_lesson(&self, id: Uuid) -> Result<(), StorageError> {
        self.delete_row("DELETE FROM lessons WHERE id = $1", id)
            .await
    }
}
