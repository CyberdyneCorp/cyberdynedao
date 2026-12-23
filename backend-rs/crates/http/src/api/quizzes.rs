//! Taking, browsing and authoring quizzes.
//!
//! What a learner sees before submitting must not tell the right options or the explanations.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::courses::{
    PgCourseCertificateRepository, PgCourseProgressRepository,
};
use cyberdyne_adapters::persistence::quizzes::{PgQuizCatalogue, PgQuizRepository};
use cyberdyne_application::courses::Learning;
use cyberdyne_application::quizzes::{self as use_cases, ExplainError, Feedback, Submission};
use cyberdyne_domain::quizzes::{
    Answers, DEFAULT_PASSING_SCORE, Grade, LastAttempt, OptionDraft, Question, QuestionDraft,
    QuestionOption, QuestionResult, Quiz, QuizAttempt, QuizDraft, QuizError, QuizFilter,
    QuizRepository, QuizSummary,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{Authenticated, Editor};
use crate::input::{Input, Nothing};
use crate::locale::Locale;
use crate::{ApiError, AppState, wire};

const DEFAULT_LIMIT: i64 = 20;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/lessons/{lesson_id}/quiz", get(play))
        .route(
            "/api/v1/lessons/{lesson_id}/quiz/attempts",
            post(submit).get(attempts),
        )
        .route("/api/v1/lessons/{lesson_id}/quiz/feedback", post(explain))
        .route("/api/v1/quizzes", get(browse))
        .route(
            "/api/v1/admin/lessons/{lesson_id}/quiz",
            get(read).put(save).delete(remove),
        )
}

#[derive(Deserialize)]
struct ByLesson {
    lesson_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Browse {
    course_slug: Option<String>,
    domain: Option<String>,
    #[serde(default)]
    attempted: bool,
    cursor: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
struct AnswersRequest {
    answers: Answers,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuizRequest {
    #[serde(default = "default_passing_score")]
    passing_score: i32,
    questions: Vec<QuestionRequest>,
}

fn default_passing_score() -> i32 {
    DEFAULT_PASSING_SCORE
}

#[derive(Deserialize)]
struct QuestionRequest {
    prompt: String,
    #[serde(default)]
    explanation: String,
    options: Vec<OptionRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OptionRequest {
    text: String,
    #[serde(default)]
    is_correct: bool,
}

#[derive(Serialize)]
struct PlayerOption {
    id: Uuid,
    text: String,
}

#[derive(Serialize)]
struct PlayerQuestion {
    id: Uuid,
    prompt: String,
    options: Vec<PlayerOption>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerQuiz {
    lesson_id: Uuid,
    passing_score: i32,
    questions: Vec<PlayerQuestion>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EditorOption {
    id: Uuid,
    text: String,
    is_correct: bool,
}

#[derive(Serialize)]
struct EditorQuestion {
    id: Uuid,
    prompt: String,
    explanation: String,
    options: Vec<EditorOption>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EditorQuiz {
    id: Uuid,
    lesson_id: Uuid,
    passing_score: i32,
    questions: Vec<EditorQuestion>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QuestionResultResponse {
    question_id: Uuid,
    selected_option_id: Option<Uuid>,
    correct_option_id: Uuid,
    is_correct: bool,
    explanation: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttemptResult {
    attempt_id: Uuid,
    score: i32,
    passed: bool,
    attempt_number: i32,
    #[serde(with = "wire::timestamp")]
    submitted_at: DateTime<Utc>,
    results: Vec<QuestionResultResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttemptSummary {
    id: Uuid,
    score: i32,
    passed: bool,
    attempt_number: i32,
    #[serde(with = "wire::timestamp")]
    submitted_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeedbackResponse {
    question_id: Uuid,
    prompt: String,
    is_correct: bool,
    selected_option_id: Option<Uuid>,
    correct_option_id: Uuid,
    static_explanation: String,
    ai_explanation: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LastAttemptResponse {
    score: i32,
    passed: bool,
    attempt_number: i32,
    #[serde(with = "wire::timestamp")]
    submitted_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryResponse {
    quiz_id: Uuid,
    lesson_id: Uuid,
    lesson_title: String,
    course_slug: String,
    course_title: String,
    category_slug: Option<String>,
    passing_score: i32,
    question_count: i64,
    last_attempt: Option<LastAttemptResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogueResponse {
    items: Vec<SummaryResponse>,
    next_cursor: Option<String>,
}

impl From<QuizRequest> for QuizDraft {
    fn from(request: QuizRequest) -> Self {
        Self {
            passing_score: request.passing_score,
            questions: request.questions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<QuestionRequest> for QuestionDraft {
    fn from(request: QuestionRequest) -> Self {
        let option = |option: OptionRequest| OptionDraft {
            text: option.text,
            is_correct: option.is_correct,
        };
        Self {
            prompt: request.prompt,
            explanation: request.explanation,
            options: request.options.into_iter().map(option).collect(),
        }
    }
}

impl From<Quiz> for PlayerQuiz {
    fn from(quiz: Quiz) -> Self {
        let option = |option: QuestionOption| PlayerOption {
            id: option.id,
            text: option.text,
        };
        let question = |question: Question| PlayerQuestion {
            id: question.id,
            prompt: question.prompt,
            options: question.options.into_iter().map(option).collect(),
        };
        Self {
            lesson_id: quiz.lesson_id,
            passing_score: quiz.passing_score,
            questions: quiz.questions.into_iter().map(question).collect(),
        }
    }
}

impl From<Quiz> for EditorQuiz {
    fn from(quiz: Quiz) -> Self {
        let option = |option: QuestionOption| EditorOption {
            id: option.id,
            text: option.text,
            is_correct: option.is_correct,
        };
        let question = |question: Question| EditorQuestion {
            id: question.id,
            prompt: question.prompt,
            explanation: question.explanation,
            options: question.options.into_iter().map(option).collect(),
        };
        Self {
            id: quiz.id,
            lesson_id: quiz.lesson_id,
            passing_score: quiz.passing_score,
            questions: quiz.questions.into_iter().map(question).collect(),
        }
    }
}

impl From<QuestionResult> for QuestionResultResponse {
    fn from(result: QuestionResult) -> Self {
        Self {
            question_id: result.question_id,
            selected_option_id: result.selected_option_id,
            correct_option_id: result.correct_option_id,
            is_correct: result.is_correct,
            explanation: result.explanation,
        }
    }
}

impl From<(QuizAttempt, Grade)> for AttemptResult {
    fn from((attempt, grade): (QuizAttempt, Grade)) -> Self {
        Self {
            attempt_id: attempt.id,
            score: attempt.score,
            passed: attempt.passed,
            attempt_number: attempt.attempt_number,
            submitted_at: attempt.submitted_at,
            results: grade.results.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<QuizAttempt> for AttemptSummary {
    fn from(attempt: QuizAttempt) -> Self {
        Self {
            id: attempt.id,
            score: attempt.score,
            passed: attempt.passed,
            attempt_number: attempt.attempt_number,
            submitted_at: attempt.submitted_at,
        }
    }
}

impl From<Feedback> for FeedbackResponse {
    fn from(feedback: Feedback) -> Self {
        let result = feedback.result;
        Self {
            question_id: result.question_id,
            prompt: feedback.prompt,
            is_correct: result.is_correct,
            selected_option_id: result.selected_option_id,
            correct_option_id: result.correct_option_id,
            static_explanation: result.explanation,
            ai_explanation: feedback.ai_explanation,
        }
    }
}

impl From<LastAttempt> for LastAttemptResponse {
    fn from(attempt: LastAttempt) -> Self {
        Self {
            score: attempt.score,
            passed: attempt.passed,
            attempt_number: attempt.attempt_number,
            submitted_at: attempt.submitted_at,
        }
    }
}

impl From<QuizSummary> for SummaryResponse {
    fn from(quiz: QuizSummary) -> Self {
        Self {
            quiz_id: quiz.quiz_id,
            lesson_id: quiz.lesson_id,
            lesson_title: quiz.lesson_title,
            course_slug: quiz.course_slug,
            course_title: quiz.course_title,
            category_slug: quiz.category_slug,
            passing_score: quiz.passing_score,
            question_count: quiz.question_count,
            last_attempt: quiz.last_attempt.map(Into::into),
        }
    }
}

impl From<QuizError> for ApiError {
    fn from(error: QuizError) -> Self {
        let detail = error.to_string();
        match error {
            QuizError::NotFound | QuizError::LessonNotFound(_) => Self::not_found(detail),
            QuizError::Invalid(_)
            | QuizError::UnknownQuestion(_)
            | QuizError::ForeignOption { .. } => Self::unprocessable(detail),
            QuizError::NoCorrectOption(_) => Self::Internal(detail),
            QuizError::Storage(error) => error.into(),
        }
    }
}

impl From<ExplainError> for ApiError {
    fn from(error: ExplainError) -> Self {
        match error {
            ExplainError::Quiz(error) => error.into(),
            ExplainError::Provider(error) => Self::Internal(error.to_string()),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgQuizRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgQuizRepository(work))
}

async fn play(
    State(state): State<AppState>,
    _: Authenticated,
    Locale(language): Locale,
    input: Input<ByLesson>,
) -> Result<Json<PlayerQuiz>, ApiError> {
    let (_, repository) = open(&state);
    let quiz = repository.get(input.path.lesson_id, language).await?;
    Ok(Json(quiz.into()))
}

async fn submit(
    State(state): State<AppState>,
    caller: Authenticated,
    Locale(language): Locale,
    input: Input<ByLesson, Nothing, AnswersRequest>,
) -> Result<(StatusCode, Json<AttemptResult>), ApiError> {
    let submission = Submission {
        user_id: caller.into_user()?.user_id,
        lesson_id: input.path.lesson_id,
        answers: input.body.answers,
        language,
    };
    let (work, repository) = open(&state);
    let progress = PgCourseProgressRepository(work.clone());
    let certificates = PgCourseCertificateRepository(work.clone());
    let lessons = Learning {
        progress: &progress,
        certificates: &certificates,
        signer: &*state.certificate_signer,
    };
    let result = use_cases::submit(&repository, &lessons, submission).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(result.into())))
}

async fn attempts(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<ByLesson>,
) -> Result<Json<Vec<AttemptSummary>>, ApiError> {
    let user = caller.into_user()?;
    let (_, repository) = open(&state);
    let attempts = repository
        .attempts(user.user_id, input.path.lesson_id)
        .await?;
    Ok(Json(attempts.into_iter().map(Into::into).collect()))
}

async fn explain(
    State(state): State<AppState>,
    _: Authenticated,
    Locale(language): Locale,
    input: Input<ByLesson, Nothing, AnswersRequest>,
) -> Result<Json<Vec<FeedbackResponse>>, ApiError> {
    // The connection goes back to the pool here: the model may take many seconds.
    let quiz = PgQuizRepository(state.unit_of_work())
        .get(input.path.lesson_id, language)
        .await?;
    let answers = &input.body.answers;
    let feedback = use_cases::explain(&*state.chat_model, &quiz, answers, language).await?;
    Ok(Json(feedback.into_iter().map(Into::into).collect()))
}

async fn browse(
    State(state): State<AppState>,
    caller: Authenticated,
    input: Input<Nothing, Browse>,
) -> Result<Json<CatalogueResponse>, ApiError> {
    let user = caller.into_user()?;
    let query = input.query;
    let filter = QuizFilter {
        course_slug: query.course_slug,
        category_slug: query.domain,
        attempted: query.attempted,
        cursor: query.cursor,
        limit: query.limit.unwrap_or(DEFAULT_LIMIT),
    };
    let catalogue = PgQuizCatalogue(state.unit_of_work());
    let page = use_cases::browse(&catalogue, user.user_id, filter).await?;
    Ok(Json(CatalogueResponse {
        items: page.items.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor,
    }))
}

async fn read(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLesson>,
) -> Result<Json<EditorQuiz>, ApiError> {
    let (_, repository) = open(&state);
    let quiz = repository.get(input.path.lesson_id, "en").await?;
    Ok(Json(quiz.into()))
}

async fn save(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLesson, Nothing, QuizRequest>,
) -> Result<Json<EditorQuiz>, ApiError> {
    let (work, repository) = open(&state);
    let draft = input.body.into();
    let quiz = use_cases::author(&repository, input.path.lesson_id, draft).await?;
    work.commit().await?;
    Ok(Json(quiz.into()))
}

async fn remove(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLesson>,
) -> Result<impl IntoResponse, ApiError> {
    let (work, repository) = open(&state);
    repository.delete(input.path.lesson_id).await?;
    work.commit().await?;
    // The type of a body that is not there, as always sent.
    let headers = [(header::CONTENT_TYPE, "application/json")];
    Ok((StatusCode::NO_CONTENT, headers))
}
