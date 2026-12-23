//! Browsing, taking and explaining quizzes.

use chrono::{SubsecRound, Utc};
use cyberdyne_domain::ai_chat::llm::{ChatModel, ProviderError};
use cyberdyne_domain::quizzes::{
    Answers, Grade, LessonCompleter, Question, QuestionResult, Quiz, QuizAttempt, QuizCatalogue,
    QuizDraft, QuizError, QuizFilter, QuizPage, QuizRepository,
};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

use crate::completion::ask;

const MAX_LIMIT: i64 = 100;

const TUTOR: &str = "You are a patient tutor for Cyberdyne Academy. A learner answered a quiz \
    question incorrectly. In 2-3 sentences, kindly explain why their choice is wrong and why the \
    correct answer is right, building on the provided note. Do not ask questions and do not \
    mention that you are an AI.";

pub async fn browse(
    catalogue: &dyn QuizCatalogue,
    user_id: Uuid,
    filter: QuizFilter,
) -> Result<QuizPage, StorageError> {
    let limit = filter.limit.clamp(1, MAX_LIMIT);
    let filter = QuizFilter { limit, ..filter };
    catalogue.list(user_id, filter).await
}

pub async fn author(
    repository: &dyn QuizRepository,
    lesson_id: Uuid,
    draft: QuizDraft,
) -> Result<Quiz, QuizError> {
    let quiz = Quiz::new(lesson_id, draft)?;
    Ok(repository.save(quiz).await?)
}

pub struct Submission {
    pub user_id: Uuid,
    pub lesson_id: Uuid,
    pub answers: Answers,
    /// For the explanations in the result.
    pub language: &'static str,
}

/// Grades and records an attempt. Passing also completes the lesson.
pub async fn submit(
    repository: &dyn QuizRepository,
    lessons: &dyn LessonCompleter,
    submission: Submission,
) -> Result<(QuizAttempt, Grade), QuizError> {
    let Submission {
        user_id,
        lesson_id,
        answers,
        language,
    } = submission;
    let quiz = repository.get(lesson_id, language).await?;
    quiz.check(&answers)?;
    let grade = quiz.grade(&answers)?;
    let number = repository.count_attempts(user_id, quiz.id).await? + 1;
    let now = Utc::now().trunc_subsecs(6);
    let attempt = QuizAttempt::new(user_id, &quiz, &grade, answers, number, now);
    repository.add_attempt(&attempt).await?;
    if grade.passed {
        lessons.complete_lesson(user_id, lesson_id).await?;
    }
    Ok((attempt, grade))
}

pub struct Feedback {
    pub prompt: String,
    pub result: QuestionResult,
    /// Only for wrong answers.
    pub ai_explanation: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ExplainError {
    #[error(transparent)]
    Quiz(#[from] QuizError),
    #[error(transparent)]
    Provider(#[from] ProviderError),
}

/// Grades without recording anything, and has the model explain each wrong answer.
pub async fn explain(
    model: &dyn ChatModel,
    quiz: &Quiz,
    answers: &Answers,
    language: &str,
) -> Result<Vec<Feedback>, ExplainError> {
    let tutor = tutor_speaking(language);
    let grade = quiz.grade(answers)?;
    let mut feedback = Vec::with_capacity(grade.results.len());
    for (question, result) in quiz.questions.iter().zip(grade.results) {
        let ai_explanation = if result.is_correct {
            None
        } else {
            let prompt = explanation_prompt(question, &result);
            Some(ask(model, &tutor, &prompt).await?)
        };
        feedback.push(Feedback {
            prompt: question.prompt.clone(),
            result,
            ai_explanation,
        });
    }
    Ok(feedback)
}

fn tutor_speaking(language: &str) -> String {
    let name = match language {
        "pt-BR" => "Brazilian Portuguese",
        "es" => "Spanish",
        "fr" => "French",
        _ => return TUTOR.to_owned(),
    };
    format!("{TUTOR} Respond in {name}.")
}

fn explanation_prompt(question: &Question, result: &QuestionResult) -> String {
    let text = |id: Uuid| question.option(id).map(|option| option.text.as_str());
    let chosen = result.selected_option_id.and_then(text);
    let note = match question.explanation.as_str() {
        "" => "(none)",
        note => note,
    };
    format!(
        "Question: {}\n\
         Learner chose: {}\n\
         Correct answer: {}\n\
         Note: {note}\n\
         Explain why the learner's choice is wrong and the correct answer is right.",
        question.prompt,
        chosen.unwrap_or("(no answer)"),
        text(result.correct_option_id).unwrap_or_default(),
    )
}
