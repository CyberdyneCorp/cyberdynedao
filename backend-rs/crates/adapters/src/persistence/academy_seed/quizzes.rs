use std::collections::HashMap;

use chrono::{DateTime, Utc};
use cyberdyne_domain::academy_seed::{SeedOption, SeedQuestion, SeedQuiz};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use super::BATCH;
use crate::database::UnitOfWork;

#[derive(FromRow, Clone, PartialEq)]
struct Question {
    id: Uuid,
    quiz_id: Uuid,
    prompt: String,
    explanation: String,
    sort_order: i32,
}

#[derive(FromRow, Clone, PartialEq)]
struct Choice {
    id: Uuid,
    question_id: Uuid,
    text: String,
    is_correct: bool,
    sort_order: i32,
}

/// Rows as stored, grouped by parent and in order.
#[derive(Default)]
struct Stored {
    quizzes: HashMap<Uuid, Uuid>,
    questions: HashMap<Uuid, Vec<Question>>,
    options: HashMap<Uuid, Vec<Choice>>,
}

/// What must change to store the seed. Unchanged rows are not in it.
#[derive(Default)]
struct Plan {
    /// Id, lesson and passing score.
    quizzes: Vec<(Uuid, Uuid, i32)>,
    questions: Vec<Question>,
    options: Vec<Choice>,
    /// Deleting a question deletes its options.
    surplus_questions: Vec<Uuid>,
    surplus_options: Vec<Uuid>,
}

pub(super) async fn save(
    work: &UnitOfWork,
    quizzes: &[(Uuid, &SeedQuiz)],
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let lessons: Vec<_> = quizzes.iter().map(|(lesson, _)| *lesson).collect();
    let stored = load(work, &lessons).await?;
    let mut plan = Plan::default();
    for (lesson, quiz) in quizzes {
        plan.quiz(&stored, *lesson, quiz);
    }
    plan.apply(work, now).await
}

async fn load(work: &UnitOfWork, lessons: &[Uuid]) -> Result<Stored, StorageError> {
    let query = sqlx::query_as("SELECT lesson_id, id FROM quizzes WHERE lesson_id = ANY($1)");
    let query = query.bind(lessons);
    let quizzes: Vec<(Uuid, Uuid)> = work.run(async |db| query.fetch_all(db).await).await?;

    let ids: Vec<_> = quizzes.iter().map(|(_, id)| *id).collect();
    let query = sqlx::query_as::<_, Question>(
        "SELECT * FROM quiz_questions WHERE quiz_id = ANY($1) ORDER BY sort_order, id",
    );
    let query = query.bind(ids);
    let questions = work.run(async |db| query.fetch_all(db).await).await?;

    let ids: Vec<_> = questions.iter().map(|question| question.id).collect();
    let query = sqlx::query_as::<_, Choice>(
        "SELECT * FROM quiz_options WHERE question_id = ANY($1) ORDER BY sort_order, id",
    );
    let query = query.bind(ids);
    let options = work.run(async |db| query.fetch_all(db).await).await?;

    let mut stored = Stored {
        quizzes: quizzes.into_iter().collect(),
        ..Stored::default()
    };
    for row in questions {
        stored.questions.entry(row.quiz_id).or_default().push(row);
    }
    for row in options {
        stored.options.entry(row.question_id).or_default().push(row);
    }
    Ok(stored)
}

impl Plan {
    fn quiz(&mut self, stored: &Stored, lesson: Uuid, seed: &SeedQuiz) {
        let id = stored.quizzes.get(&lesson).copied();
        let id = id.unwrap_or_else(Uuid::new_v4);
        self.quizzes.push((id, lesson, seed.passing_score));
        let existing = stored.questions.get(&id).map_or(&[][..], Vec::as_slice);
        for (position, seed) in seed.questions.iter().enumerate() {
            self.question(stored, id, position, seed, existing.get(position));
        }
        let surplus = existing.iter().skip(seed.questions.len());
        self.surplus_questions.extend(surplus.map(|row| row.id));
    }

    fn question(
        &mut self,
        stored: &Stored,
        quiz_id: Uuid,
        position: usize,
        seed: &SeedQuestion,
        existing: Option<&Question>,
    ) {
        let row = Question {
            id: existing.map_or_else(Uuid::new_v4, |row| row.id),
            quiz_id,
            prompt: seed.prompt.trim().to_owned(),
            explanation: seed.explanation.trim().to_owned(),
            sort_order: position as i32,
        };
        let options = stored.options.get(&row.id).map_or(&[][..], Vec::as_slice);
        for (position, seed) in seed.options.iter().enumerate() {
            self.option(row.id, position, seed, options.get(position));
        }
        let surplus = options.iter().skip(seed.options.len());
        self.surplus_options.extend(surplus.map(|row| row.id));
        if existing != Some(&row) {
            self.questions.push(row);
        }
    }

    fn option(
        &mut self,
        question_id: Uuid,
        position: usize,
        seed: &SeedOption,
        existing: Option<&Choice>,
    ) {
        let row = Choice {
            id: existing.map_or_else(Uuid::new_v4, |row| row.id),
            question_id,
            text: seed.text.trim().to_owned(),
            is_correct: seed.is_correct,
            sort_order: position as i32,
        };
        if existing != Some(&row) {
            self.options.push(row);
        }
    }

    async fn apply(self, work: &UnitOfWork, now: DateTime<Utc>) -> Result<(), StorageError> {
        delete(
            work,
            "DELETE FROM quiz_questions WHERE id = ANY($1)",
            &self.surplus_questions,
        )
        .await?;
        delete(
            work,
            "DELETE FROM quiz_options WHERE id = ANY($1)",
            &self.surplus_options,
        )
        .await?;
        write_quizzes(work, &self.quizzes, now).await?;
        for batch in self.questions.chunks(BATCH) {
            write_questions(work, batch).await?;
        }
        for batch in self.options.chunks(BATCH) {
            write_options(work, batch).await?;
        }
        Ok(())
    }
}

async fn delete(work: &UnitOfWork, sql: &str, ids: &[Uuid]) -> Result<(), StorageError> {
    let query = sqlx::query(sql).bind(ids);
    work.run(async |db| query.execute(db).await).await?;
    Ok(())
}

async fn write_quizzes(
    work: &UnitOfWork,
    quizzes: &[(Uuid, Uuid, i32)],
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let query = sqlx::query(
        "INSERT INTO quizzes (id, lesson_id, passing_score, created_at, updated_at)
         SELECT id, lesson, score, $4, $4
         FROM unnest($1::uuid[], $2::uuid[], $3::int[]) AS quiz (id, lesson, score)
         ON CONFLICT (id) DO UPDATE
         SET passing_score = excluded.passing_score, updated_at = excluded.updated_at",
    )
    .bind(quizzes.iter().map(|quiz| quiz.0).collect::<Vec<_>>())
    .bind(quizzes.iter().map(|quiz| quiz.1).collect::<Vec<_>>())
    .bind(quizzes.iter().map(|quiz| quiz.2).collect::<Vec<_>>())
    .bind(now);
    work.run(async |db| query.execute(db).await).await?;
    Ok(())
}

async fn write_questions(work: &UnitOfWork, rows: &[Question]) -> Result<(), StorageError> {
    let query = sqlx::query(
        "INSERT INTO quiz_questions (id, quiz_id, prompt, explanation, sort_order)
         SELECT * FROM unnest($1::uuid[], $2::uuid[], $3::text[], $4::text[], $5::int[])
         ON CONFLICT (id) DO UPDATE
         SET prompt = excluded.prompt, explanation = excluded.explanation,
             sort_order = excluded.sort_order",
    )
    .bind(rows.iter().map(|row| row.id).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| row.quiz_id).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| &*row.prompt).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| &*row.explanation).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| row.sort_order).collect::<Vec<_>>());
    work.run(async |db| query.execute(db).await).await?;
    Ok(())
}

async fn write_options(work: &UnitOfWork, rows: &[Choice]) -> Result<(), StorageError> {
    let query = sqlx::query(
        "INSERT INTO quiz_options (id, question_id, text, is_correct, sort_order)
         SELECT * FROM unnest($1::uuid[], $2::uuid[], $3::text[], $4::bool[], $5::int[])
         ON CONFLICT (id) DO UPDATE
         SET text = excluded.text, is_correct = excluded.is_correct,
             sort_order = excluded.sort_order",
    )
    .bind(rows.iter().map(|row| row.id).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| row.question_id).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| &*row.text).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| row.is_correct).collect::<Vec<_>>())
    .bind(rows.iter().map(|row| row.sort_order).collect::<Vec<_>>());
    work.run(async |db| query.execute(db).await).await?;
    Ok(())
}
