mod catalogue;

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::quizzes::{
    Answers, Question, QuestionOption, Quiz, QuizAttempt, QuizError, QuizRepository,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use super::json_text;
use crate::database::UnitOfWork;

pub use catalogue::PgQuizCatalogue;

pub struct PgQuizRepository(pub UnitOfWork);

#[derive(FromRow)]
struct QuestionRow {
    id: Uuid,
    prompt: String,
    explanation: String,
}

#[derive(FromRow)]
struct OptionRow {
    id: Uuid,
    question_id: Uuid,
    text: String,
    is_correct: bool,
}

#[derive(FromRow)]
struct AttemptRow {
    id: Uuid,
    user_id: Uuid,
    quiz_id: Uuid,
    lesson_id: Uuid,
    score: i32,
    passed: bool,
    attempt_number: i32,
    answers: Json<Answers>,
    submitted_at: DateTime<Utc>,
}

impl From<AttemptRow> for QuizAttempt {
    fn from(row: AttemptRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            quiz_id: row.quiz_id,
            lesson_id: row.lesson_id,
            score: row.score,
            passed: row.passed,
            attempt_number: row.attempt_number,
            answers: row.answers.0,
            submitted_at: row.submitted_at,
        }
    }
}

#[async_trait]
impl QuizRepository for PgQuizRepository {
    async fn get(&self, lesson_id: Uuid, language: &str) -> Result<Quiz, QuizError> {
        let query = sqlx::query_as("SELECT id, passing_score FROM quizzes WHERE lesson_id = $1")
            .bind(lesson_id);
        let found = self.0.run(async |db| query.fetch_optional(db).await);
        let (id, passing_score) = found.await?.ok_or(QuizError::NotFound)?;
        Ok(Quiz {
            id,
            lesson_id,
            passing_score,
            questions: self.questions(id, language).await?,
        })
    }

    async fn save(&self, mut quiz: Quiz) -> Result<Quiz, QuizError> {
        let query = sqlx::query_scalar(
            "INSERT INTO quizzes (id, lesson_id, passing_score, created_at, updated_at)
             VALUES ($1, $2, $3, now(), now())
             ON CONFLICT (lesson_id) DO UPDATE
             SET passing_score = excluded.passing_score, updated_at = excluded.updated_at
             RETURNING id",
        )
        .bind(quiz.id)
        .bind(quiz.lesson_id)
        .bind(quiz.passing_score);
        let saved = self
            .0
            .run(async |db| match query.fetch_one(db).await {
                Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => Ok(None),
                saved => saved.map(Some),
            })
            .await?;
        quiz.id = saved.ok_or(QuizError::LessonNotFound(quiz.lesson_id))?;
        self.adopt_stored_ids(&mut quiz).await?;
        self.save_questions(&quiz).await?;
        self.save_options(&quiz).await?;
        Ok(quiz)
    }

    async fn delete(&self, lesson_id: Uuid) -> Result<(), QuizError> {
        // Questions, options, translations and attempts go with it.
        let query = sqlx::query("DELETE FROM quizzes WHERE lesson_id = $1").bind(lesson_id);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        match deleted.rows_affected() {
            0 => Err(QuizError::NotFound),
            _ => Ok(()),
        }
    }

    async fn add_attempt(&self, attempt: &QuizAttempt) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO quiz_attempts (id, user_id, quiz_id, lesson_id, score, passed,
                                        attempt_number, answers, submitted_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8::json, $9)",
        )
        .bind(attempt.id)
        .bind(attempt.user_id)
        .bind(attempt.quiz_id)
        .bind(attempt.lesson_id)
        .bind(attempt.score)
        .bind(attempt.passed)
        .bind(attempt.attempt_number)
        .bind(json_text(&attempt.answers))
        .bind(attempt.submitted_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn count_attempts(&self, user_id: Uuid, quiz_id: Uuid) -> Result<i32, StorageError> {
        let query = sqlx::query_scalar(
            "SELECT count(*)::integer FROM quiz_attempts WHERE user_id = $1 AND quiz_id = $2",
        )
        .bind(user_id)
        .bind(quiz_id);
        self.0.run(async |db| query.fetch_one(db).await).await
    }

    async fn attempts(
        &self,
        user_id: Uuid,
        lesson_id: Uuid,
    ) -> Result<Vec<QuizAttempt>, QuizError> {
        let quiz = sqlx::query_scalar::<_, Uuid>("SELECT id FROM quizzes WHERE lesson_id = $1")
            .bind(lesson_id);
        let quiz = self.0.run(async |db| quiz.fetch_optional(db).await);
        let quiz_id = quiz.await?.ok_or(QuizError::NotFound)?;
        let query = sqlx::query_as::<_, AttemptRow>(
            "SELECT * FROM quiz_attempts WHERE user_id = $1 AND quiz_id = $2
             ORDER BY attempt_number, submitted_at",
        )
        .bind(user_id)
        .bind(quiz_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(QuizAttempt::from).collect())
    }
}

impl PgQuizRepository {
    async fn questions(
        &self,
        quiz_id: Uuid,
        language: &str,
    ) -> Result<Vec<Question>, StorageError> {
        let questions = sqlx::query_as::<_, QuestionRow>(
            "SELECT q.id, coalesce(nullif(t.prompt, ''), q.prompt) AS prompt,
                    coalesce(nullif(t.explanation, ''), q.explanation) AS explanation
             FROM quiz_questions q
             LEFT JOIN quiz_question_translations t
               ON t.question_id = q.id AND t.language = $2 AND $2 <> 'en'
             WHERE q.quiz_id = $1 ORDER BY q.sort_order, q.id",
        )
        .bind(quiz_id)
        .bind(language);
        let options = sqlx::query_as::<_, OptionRow>(
            "SELECT o.id, o.question_id, coalesce(nullif(t.text, ''), o.text) AS text, o.is_correct
             FROM quiz_options o
             JOIN quiz_questions q ON q.id = o.question_id
             LEFT JOIN quiz_option_translations t
               ON t.option_id = o.id AND t.language = $2 AND $2 <> 'en'
             WHERE q.quiz_id = $1 ORDER BY o.sort_order, o.id",
        )
        .bind(quiz_id)
        .bind(language);
        let questions = self.0.run(async |db| questions.fetch_all(db).await).await?;
        let options = self.0.run(async |db| options.fetch_all(db).await).await?;

        let mut by_question: HashMap<Uuid, Vec<QuestionOption>> = HashMap::new();
        for row in options {
            by_question
                .entry(row.question_id)
                .or_default()
                .push(QuestionOption {
                    id: row.id,
                    text: row.text,
                    is_correct: row.is_correct,
                });
        }
        let question = |row: QuestionRow| Question {
            options: by_question.remove(&row.id).unwrap_or_default(),
            id: row.id,
            prompt: row.prompt,
            explanation: row.explanation,
        };
        Ok(questions.into_iter().map(question).collect())
    }

    /// Gives questions and options the ids of those stored at the same position.
    async fn adopt_stored_ids(&self, quiz: &mut Quiz) -> Result<(), StorageError> {
        let stored = self.questions(quiz.id, "en").await?;
        for (question, stored) in quiz.questions.iter_mut().zip(stored) {
            question.id = stored.id;
            for (option, stored) in question.options.iter_mut().zip(stored.options) {
                option.id = stored.id;
            }
        }
        Ok(())
    }

    async fn save_questions(&self, quiz: &Quiz) -> Result<(), StorageError> {
        let column = |text: fn(&Question) -> &str| quiz.questions.iter().map(text).collect();
        let ids: Vec<Uuid> = quiz.questions.iter().map(|question| question.id).collect();
        let prompts: Vec<&str> = column(|question| &question.prompt);
        let explanations: Vec<&str> = column(|question| &question.explanation);
        let removal =
            sqlx::query("DELETE FROM quiz_questions WHERE quiz_id = $1 AND id <> ALL($2)")
                .bind(quiz.id)
                .bind(&ids);
        let query = sqlx::query(
            "INSERT INTO quiz_questions (id, quiz_id, prompt, explanation, sort_order)
             SELECT id, $1, prompt, explanation, position - 1
             FROM unnest($2::uuid[], $3::text[], $4::text[])
                  WITH ORDINALITY AS new (id, prompt, explanation, position)
             ON CONFLICT (id) DO UPDATE
             SET prompt = excluded.prompt, explanation = excluded.explanation,
                 sort_order = excluded.sort_order",
        )
        .bind(quiz.id)
        .bind(&ids)
        .bind(prompts)
        .bind(explanations);
        self.0.run(async |db| removal.execute(db).await).await?;
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn save_options(&self, quiz: &Quiz) -> Result<(), StorageError> {
        let mut rows = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for question in &quiz.questions {
            for (position, option) in (0_i32..).zip(&question.options) {
                rows.0.push(option.id);
                rows.1.push(question.id);
                rows.2.push(option.text.as_str());
                rows.3.push(option.is_correct);
                rows.4.push(position);
            }
        }
        let (ids, questions, texts, correct, positions) = rows;
        let removal =
            sqlx::query("DELETE FROM quiz_options WHERE question_id = ANY($1) AND id <> ALL($2)")
                .bind(&questions)
                .bind(&ids);
        let query = sqlx::query(
            "INSERT INTO quiz_options (id, question_id, text, is_correct, sort_order)
             SELECT * FROM unnest($1::uuid[], $2::uuid[], $3::text[], $4::bool[], $5::int[])
             ON CONFLICT (id) DO UPDATE
             SET text = excluded.text, is_correct = excluded.is_correct,
                 sort_order = excluded.sort_order",
        )
        .bind(&ids)
        .bind(&questions)
        .bind(texts)
        .bind(correct)
        .bind(positions);
        self.0.run(async |db| removal.execute(db).await).await?;
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }
}
