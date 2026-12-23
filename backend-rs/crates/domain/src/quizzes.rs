//! Quizzes: one per lesson at most, graded here and retaken without limit.
//!
//! Learners must not see which options are right, nor the explanations, before submitting.

mod catalogue;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use indexmap::IndexMap;
use uuid::Uuid;

use crate::storage::StorageError;

pub use catalogue::*;

pub const DEFAULT_PASSING_SCORE: i32 = 70;
const QUESTIONS: std::ops::RangeInclusive<usize> = 1..=15;
const OPTIONS: std::ops::RangeInclusive<usize> = 2..=6;

#[derive(Debug, Clone, PartialEq)]
pub struct QuestionOption {
    pub id: Uuid,
    pub text: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: Uuid,
    pub prompt: String,
    pub explanation: String,
    pub options: Vec<QuestionOption>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quiz {
    pub id: Uuid,
    pub lesson_id: Uuid,
    /// Percent of right answers that passes, 1 to 100.
    pub passing_score: i32,
    /// In the order they are asked.
    pub questions: Vec<Question>,
}

/// What an editor supplies.
#[derive(Debug, Clone)]
pub struct QuizDraft {
    pub passing_score: i32,
    pub questions: Vec<QuestionDraft>,
}

#[derive(Debug, Clone)]
pub struct QuestionDraft {
    pub prompt: String,
    pub explanation: String,
    pub options: Vec<OptionDraft>,
}

#[derive(Debug, Clone)]
pub struct OptionDraft {
    pub text: String,
    pub is_correct: bool,
}

/// The option chosen for each question, in the order sent.
pub type Answers = IndexMap<Uuid, Uuid>;

#[derive(Debug, Clone, PartialEq)]
pub struct QuestionResult {
    pub question_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub correct_option_id: Uuid,
    pub is_correct: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    /// Percent of right answers.
    pub score: i32,
    pub passed: bool,
    pub results: Vec<QuestionResult>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuizAttempt {
    pub id: Uuid,
    pub user_id: Uuid,
    pub quiz_id: Uuid,
    pub lesson_id: Uuid,
    pub score: i32,
    pub passed: bool,
    /// Counts from 1 for each learner and quiz.
    pub attempt_number: i32,
    pub answers: Answers,
    pub submitted_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum QuizError {
    #[error("quiz not found")]
    NotFound,
    #[error("no lesson with id={0}")]
    LessonNotFound(Uuid),
    #[error("{0}")]
    Invalid(String),
    #[error("unknown question {0}")]
    UnknownQuestion(Uuid),
    #[error("option {option} does not belong to question {question}")]
    ForeignOption { option: Uuid, question: Uuid },
    /// A stored quiz is broken: authoring never lets this happen.
    #[error("question {0} has no correct option")]
    NoCorrectOption(Uuid),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Question {
    fn new(draft: QuestionDraft) -> Result<Self, QuizError> {
        let prompt = draft.prompt.trim();
        if prompt.is_empty() {
            return Err(QuizError::Invalid(
                "question prompt cannot be empty".to_owned(),
            ));
        }
        let option = |option: OptionDraft| QuestionOption {
            id: Uuid::new_v4(),
            text: option.text.trim().to_owned(),
            is_correct: option.is_correct,
        };
        Ok(Self {
            id: Uuid::new_v4(),
            prompt: prompt.to_owned(),
            explanation: draft.explanation.trim().to_owned(),
            options: draft.options.into_iter().map(option).collect(),
        })
    }

    pub fn correct_option(&self) -> Result<&QuestionOption, QuizError> {
        let correct = self.options.iter().find(|option| option.is_correct);
        correct.ok_or(QuizError::NoCorrectOption(self.id))
    }

    pub fn option(&self, id: Uuid) -> Option<&QuestionOption> {
        self.options.iter().find(|option| option.id == id)
    }

    fn problem(&self) -> Option<String> {
        let (id, options) = (self.id, self.options.len());
        if !OPTIONS.contains(&options) {
            return Some(format!(
                "question {id} must have {}-{} options, got {options}",
                OPTIONS.start(),
                OPTIONS.end()
            ));
        }
        let correct = self.options.iter().filter(|o| o.is_correct).count();
        (correct != 1)
            .then(|| format!("question {id} must have exactly one correct option, got {correct}"))
    }
}

impl Quiz {
    pub fn new(lesson_id: Uuid, draft: QuizDraft) -> Result<Self, QuizError> {
        let questions = draft.questions.into_iter().map(Question::new);
        let quiz = Self {
            id: Uuid::new_v4(),
            lesson_id,
            passing_score: draft.passing_score,
            questions: questions.collect::<Result<_, _>>()?,
        };
        match quiz.problem() {
            Some(problem) => Err(QuizError::Invalid(problem)),
            None => Ok(quiz),
        }
    }

    fn problem(&self) -> Option<String> {
        let questions = self.questions.len();
        if !QUESTIONS.contains(&questions) {
            return Some(format!(
                "quiz must have {}-{} questions, got {questions}",
                QUESTIONS.start(),
                QUESTIONS.end()
            ));
        }
        if !(1..=100).contains(&self.passing_score) {
            let score = self.passing_score;
            return Some(format!("passing_score must be 1-100, got {score}"));
        }
        self.questions.iter().find_map(Question::problem)
    }

    /// Refuses answers to questions, or with options, that are not in this quiz.
    pub fn check(&self, answers: &Answers) -> Result<(), QuizError> {
        for (&id, &option) in answers {
            let question = self.questions.iter().find(|question| question.id == id);
            let question = question.ok_or(QuizError::UnknownQuestion(id))?;
            if question.option(option).is_none() {
                return Err(QuizError::ForeignOption {
                    option,
                    question: id,
                });
            }
        }
        Ok(())
    }

    /// Unanswered questions are wrong; answers to anything else are ignored.
    pub fn grade(&self, answers: &Answers) -> Result<Grade, QuizError> {
        let result = |question: &Question| {
            let correct = question.correct_option()?.id;
            let selected = answers.get(&question.id).copied();
            Ok(QuestionResult {
                question_id: question.id,
                selected_option_id: selected,
                correct_option_id: correct,
                is_correct: selected == Some(correct),
                explanation: question.explanation.clone(),
            })
        };
        let results = self.questions.iter().map(result);
        let results = results.collect::<Result<Vec<_>, QuizError>>()?;
        let correct = results.iter().filter(|result| result.is_correct).count();
        let score = percent(correct, results.len());
        Ok(Grade {
            score,
            passed: score >= self.passing_score,
            results,
        })
    }
}

/// Halves round to the even number: 1 of 8 is 12, and 3 of 8 is 38.
fn percent(part: usize, whole: usize) -> i32 {
    if whole == 0 {
        return 0;
    }
    (part as f64 / whole as f64 * 100.0).round_ties_even() as i32
}

impl QuizAttempt {
    pub fn new(
        user_id: Uuid,
        quiz: &Quiz,
        grade: &Grade,
        answers: Answers,
        attempt_number: i32,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            quiz_id: quiz.id,
            lesson_id: quiz.lesson_id,
            score: grade.score,
            passed: grade.passed,
            attempt_number,
            answers,
            submitted_at: now,
        }
    }
}

#[async_trait]
pub trait QuizRepository: Send + Sync {
    /// Text without a translation to `language` stays in English.
    async fn get(&self, lesson_id: Uuid, language: &str) -> Result<Quiz, QuizError>;
    /// Creates or replaces the lesson's quiz, and returns it with the ids it was stored under.
    /// Questions and options keep the ids of those at the same position, because translations
    /// and learners' answers refer to them.
    /// Fails with [`QuizError::LessonNotFound`].
    async fn save(&self, quiz: Quiz) -> Result<Quiz, QuizError>;
    /// Also deletes the attempts.
    async fn delete(&self, lesson_id: Uuid) -> Result<(), QuizError>;
    async fn add_attempt(&self, attempt: &QuizAttempt) -> Result<(), StorageError>;
    async fn count_attempts(&self, user_id: Uuid, quiz_id: Uuid) -> Result<i32, StorageError>;
    /// Oldest first.
    async fn attempts(&self, user_id: Uuid, lesson_id: Uuid)
    -> Result<Vec<QuizAttempt>, QuizError>;
}

/// What passing a quiz does to the learner's course.
#[async_trait]
pub trait LessonCompleter: Send + Sync {
    /// Completes the lesson and, when it was the last one left, awards the course's certificate.
    async fn complete_lesson(&self, user_id: Uuid, lesson_id: Uuid) -> Result<(), StorageError>;
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn scores_round_as_they_always_have() {
        let scores = [
            (1, 3),
            (2, 3),
            (1, 8),
            (3, 8),
            (5, 8),
            (7, 8),
            (0, 1),
            (0, 0),
        ];
        let rounded = scores.map(|(part, whole)| percent(part, whole));
        assert_eq!(rounded, [33, 67, 12, 38, 62, 88, 0, 0]);
    }
}
