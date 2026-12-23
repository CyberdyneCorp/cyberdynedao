use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use chrono::{DateTime, SecondsFormat, Utc};
use cyberdyne_domain::quizzes::{LastAttempt, QuizCatalogue, QuizFilter, QuizPage, QuizSummary};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::database::UnitOfWork;

/// Reads the courses context's tables too, and writes none.
pub struct PgQuizCatalogue(pub UnitOfWork);

/// Part of cursors, which clients hold on to; no slug contains it.
const SEPARATOR: char = '\0';

#[derive(FromRow)]
struct Row {
    quiz_id: Uuid,
    lesson_id: Uuid,
    lesson_title: String,
    course_slug: String,
    course_title: String,
    category_slug: Option<String>,
    passing_score: i32,
    question_count: i64,
    last_submitted: Option<DateTime<Utc>>,
    score: Option<i32>,
    passed: Option<bool>,
    attempt_number: Option<i32>,
    submitted_at: Option<DateTime<Utc>>,
}

impl Row {
    fn last_attempt(&self) -> Option<LastAttempt> {
        Some(LastAttempt {
            score: self.score?,
            passed: self.passed?,
            attempt_number: self.attempt_number?,
            submitted_at: self.submitted_at?,
        })
    }

    /// Where the next page starts, in the order of the view.
    fn cursor(&self) -> String {
        let key = match self.last_submitted {
            Some(at) => at.to_rfc3339_opts(SecondsFormat::Micros, false),
            None => self.course_slug.clone(),
        };
        URL_SAFE.encode(format!("{key}{SEPARATOR}{}", self.quiz_id))
    }
}

impl From<Row> for QuizSummary {
    fn from(row: Row) -> Self {
        Self {
            last_attempt: row.last_attempt(),
            quiz_id: row.quiz_id,
            lesson_id: row.lesson_id,
            lesson_title: row.lesson_title,
            course_slug: row.course_slug,
            course_title: row.course_title,
            category_slug: row.category_slug,
            passing_score: row.passing_score,
            question_count: row.question_count,
        }
    }
}

/// An unreadable cursor is ignored, which restarts from the first page.
fn decode_cursor(cursor: &str) -> Option<(String, Uuid)> {
    let text = String::from_utf8(URL_SAFE.decode(cursor).ok()?).ok()?;
    let (key, quiz) = text.split_once(SEPARATOR)?;
    Some((key.to_owned(), Uuid::parse_str(quiz).ok()?))
}

fn decode_attempt_cursor(cursor: &str) -> Option<(DateTime<Utc>, Uuid)> {
    let (at, quiz) = decode_cursor(cursor)?;
    Some((DateTime::parse_from_rfc3339(&at).ok()?.to_utc(), quiz))
}

const COLUMNS: &str = "q.id AS quiz_id, q.lesson_id, q.passing_score, l.title AS lesson_title,
    c.slug AS course_slug, c.title AS course_title, category.slug AS category_slug";

const TABLES: &str = "quizzes q
    JOIN lessons l ON l.id = q.lesson_id
    JOIN courses c ON c.id = l.course_id
    LEFT JOIN categories category ON category.id = c.category_id";

const FILTER: &str = "c.status = 'published'
    AND ($2::text IS NULL OR c.slug = $2)
    AND ($3::text IS NULL OR category.slug = $3)";

/// Adds each quiz's size and the learner's latest attempt, for the rows of the page only.
fn with_details(page: &str, order: &str) -> String {
    format!(
        "WITH page AS ({page})
         SELECT page.*, last.score, last.passed, last.attempt_number, last.submitted_at,
                (SELECT count(*) FROM quiz_questions WHERE quiz_id = page.quiz_id)
                  AS question_count
         FROM page LEFT JOIN LATERAL (
             SELECT score, passed, attempt_number, submitted_at FROM quiz_attempts a
             WHERE a.user_id = $1 AND a.quiz_id = page.quiz_id
             ORDER BY attempt_number DESC, submitted_at DESC LIMIT 1) last ON true
         ORDER BY {order}"
    )
}

impl PgQuizCatalogue {
    async fn by_course(
        &self,
        user_id: Uuid,
        filter: &QuizFilter,
    ) -> Result<Vec<Row>, StorageError> {
        let page = format!(
            "SELECT {COLUMNS}, NULL::timestamptz AS last_submitted FROM {TABLES}
             WHERE {FILTER} AND ($4::text IS NULL OR (c.slug, q.id) > ($4, $5))
             ORDER BY c.slug, q.id LIMIT $6"
        );
        let sql = with_details(&page, "course_slug, quiz_id");
        let (slug, quiz) = filter.cursor.as_deref().and_then(decode_cursor).unzip();
        let query = sqlx::query_as::<_, Row>(&sql)
            .bind(user_id)
            .bind(&filter.course_slug)
            .bind(&filter.category_slug)
            .bind(slug)
            .bind(quiz)
            .bind(filter.limit + 1);
        self.0.run(async |db| query.fetch_all(db).await).await
    }

    async fn by_submission(
        &self,
        user_id: Uuid,
        filter: &QuizFilter,
    ) -> Result<Vec<Row>, StorageError> {
        let page = format!(
            "SELECT {COLUMNS}, latest.last_submitted FROM {TABLES}
             JOIN (SELECT quiz_id, max(submitted_at) AS last_submitted FROM quiz_attempts
                   WHERE user_id = $1 GROUP BY quiz_id) latest ON latest.quiz_id = q.id
             WHERE {FILTER}
               AND ($4::timestamptz IS NULL OR (latest.last_submitted, q.id) < ($4, $5))
             ORDER BY latest.last_submitted DESC, q.id DESC LIMIT $6"
        );
        let sql = with_details(&page, "last_submitted DESC, quiz_id DESC");
        let cursor = filter.cursor.as_deref().and_then(decode_attempt_cursor);
        let (at, quiz) = cursor.unzip();
        let query = sqlx::query_as::<_, Row>(&sql)
            .bind(user_id)
            .bind(&filter.course_slug)
            .bind(&filter.category_slug)
            .bind(at)
            .bind(quiz)
            .bind(filter.limit + 1);
        self.0.run(async |db| query.fetch_all(db).await).await
    }
}

#[async_trait]
impl QuizCatalogue for PgQuizCatalogue {
    async fn list(&self, user_id: Uuid, filter: QuizFilter) -> Result<QuizPage, StorageError> {
        let mut rows = if filter.attempted {
            self.by_submission(user_id, &filter).await?
        } else {
            self.by_course(user_id, &filter).await?
        };
        // One extra row tells whether another page follows.
        let has_more = rows.len() as i64 > filter.limit;
        rows.truncate(filter.limit as usize);
        let next_cursor = rows.last().filter(|_| has_more).map(Row::cursor);
        Ok(QuizPage {
            items: rows.into_iter().map(QuizSummary::from).collect(),
            next_cursor,
        })
    }
}
