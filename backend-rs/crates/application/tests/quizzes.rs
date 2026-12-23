#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;

use async_trait::async_trait;
use cyberdyne_application::quizzes::{self as use_cases, ExplainError, Submission};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_domain::quizzes::{
    Answers, LessonCompleter, OptionDraft, QuestionDraft, Quiz, QuizAttempt, QuizCatalogue,
    QuizDraft, QuizError, QuizFilter, QuizPage, QuizRepository,
};
use cyberdyne_domain::storage::StorageError;
use futures_core::stream::BoxStream;
use uuid::Uuid;

const LESSON: Uuid = Uuid::from_u128(1);
const LEARNER: Uuid = Uuid::from_u128(2);

#[derive(Default)]
struct InMemory {
    quizzes: Mutex<Vec<Quiz>>,
    attempts: Mutex<Vec<QuizAttempt>>,
    completed: Mutex<Vec<(Uuid, Uuid)>>,
    listed: Mutex<Vec<QuizFilter>>,
}

#[async_trait]
impl QuizRepository for InMemory {
    async fn get(&self, lesson_id: Uuid, _: &str) -> Result<Quiz, QuizError> {
        let quizzes = self.quizzes.lock().unwrap();
        let found = quizzes.iter().find(|quiz| quiz.lesson_id == lesson_id);
        found.cloned().ok_or(QuizError::NotFound)
    }

    async fn save(&self, quiz: Quiz) -> Result<Quiz, StorageError> {
        self.quizzes.lock().unwrap().push(quiz.clone());
        Ok(quiz)
    }

    async fn delete(&self, _: Uuid) -> Result<(), QuizError> {
        unreachable!("not used here")
    }

    async fn add_attempt(&self, attempt: &QuizAttempt) -> Result<(), StorageError> {
        self.attempts.lock().unwrap().push(attempt.clone());
        Ok(())
    }

    async fn count_attempts(&self, _: Uuid, _: Uuid) -> Result<i32, StorageError> {
        Ok(self.attempts.lock().unwrap().len() as i32)
    }

    async fn attempts(&self, _: Uuid, _: Uuid) -> Result<Vec<QuizAttempt>, QuizError> {
        unreachable!("not used here")
    }
}

#[async_trait]
impl LessonCompleter for InMemory {
    async fn complete_lesson(&self, user_id: Uuid, lesson_id: Uuid) -> Result<(), StorageError> {
        self.completed.lock().unwrap().push((user_id, lesson_id));
        Ok(())
    }
}

#[async_trait]
impl QuizCatalogue for InMemory {
    async fn list(&self, _: Uuid, filter: QuizFilter) -> Result<QuizPage, StorageError> {
        self.listed.lock().unwrap().push(filter);
        Ok(QuizPage::default())
    }
}

/// Records each system prompt and question, and fails when told to.
#[derive(Default)]
struct Scripted {
    asked: Mutex<Vec<(String, String)>>,
    is_down: bool,
}

#[async_trait]
impl ChatModel for Scripted {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let question = request.messages.last().unwrap().content.clone();
        let asked = (request.system_prompt.to_owned(), question);
        self.asked.lock().unwrap().push(asked);
        if self.is_down {
            return Err(ProviderError::Failed("down".to_owned()));
        }
        Ok(LlmResponse {
            content: "Because X.".to_owned(),
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unreachable!("nothing here is streamed")
    }
}

fn draft() -> QuizDraft {
    let question = |prompt: &str, explanation: &str, options: [(&str, bool); 2]| QuestionDraft {
        prompt: prompt.to_owned(),
        explanation: explanation.to_owned(),
        options: options
            .map(|(text, is_correct)| OptionDraft {
                text: text.to_owned(),
                is_correct,
            })
            .into(),
    };
    QuizDraft {
        passing_score: 70,
        questions: vec![
            question("2+2?", "basic arithmetic", [("3", false), ("4", true)]),
            question("Sky colour?", "", [("blue", true), ("green", false)]),
        ],
    }
}

async fn authored() -> (InMemory, Quiz) {
    let service = InMemory::default();
    let quiz = use_cases::author(&service, LESSON, draft()).await.unwrap();
    (service, quiz)
}

fn submission(answers: Answers) -> Submission {
    Submission {
        user_id: LEARNER,
        lesson_id: LESSON,
        answers,
        language: "en",
    }
}

/// Picks an option of each question by position.
fn choose(quiz: &Quiz, choices: &[usize]) -> Answers {
    let chosen = quiz.questions.iter().zip(choices);
    chosen
        .map(|(question, &choice)| (question.id, question.options[choice].id))
        .collect()
}

#[tokio::test]
async fn editors_author_quizzes() {
    let (service, quiz) = authored().await;
    assert_eq!((quiz.lesson_id, quiz.questions.len()), (LESSON, 2));

    let mut bad = draft();
    bad.questions[0].options[0].is_correct = true;
    let refused = use_cases::author(&service, LESSON, bad).await;
    assert!(matches!(refused, Err(QuizError::Invalid(_))));
    assert_eq!(service.quizzes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn attempts_are_numbered() {
    let (service, _) = authored().await;
    for number in [1, 2] {
        let submitted = submission(Answers::new());
        let (attempt, _) = use_cases::submit(&service, &service, submitted)
            .await
            .unwrap();
        assert_eq!(attempt.attempt_number, number);
    }
}

#[tokio::test]
async fn only_passing_completes_the_lesson() {
    let (service, quiz) = authored().await;
    let failing = submission(choose(&quiz, &[1]));
    let (_, grade) = use_cases::submit(&service, &service, failing)
        .await
        .unwrap();
    assert_eq!((grade.score, grade.passed), (50, false));
    assert!(service.completed.lock().unwrap().is_empty());

    let passing = submission(choose(&quiz, &[1, 0]));
    let (_, grade) = use_cases::submit(&service, &service, passing)
        .await
        .unwrap();
    assert_eq!((grade.score, grade.passed), (100, true));
    assert_eq!(*service.completed.lock().unwrap(), [(LEARNER, LESSON)]);
}

#[tokio::test]
async fn refused_submissions_record_nothing() {
    let missing = InMemory::default();
    let result = use_cases::submit(&missing, &missing, submission(Answers::new())).await;
    assert!(matches!(result, Err(QuizError::NotFound)));

    let (service, _) = authored().await;
    let foreign = submission(Answers::from([(LESSON, LESSON)]));
    let result = use_cases::submit(&service, &service, foreign).await;
    assert!(matches!(result, Err(QuizError::UnknownQuestion(LESSON))));
    assert!(service.attempts.lock().unwrap().is_empty());
}

const TUTOR: &str = "You are a patient tutor for Cyberdyne Academy. A learner answered a quiz question incorrectly. In 2-3 sentences, kindly explain why their choice is wrong and why the correct answer is right, building on the provided note. Do not ask questions and do not mention that you are an AI.";

#[tokio::test]
async fn the_model_explains_only_wrong_answers() {
    let (_, quiz) = authored().await;
    let model = Scripted::default();
    let feedback = use_cases::explain(&model, &quiz, &choose(&quiz, &[0, 0]), "en").await;
    let feedback = feedback.unwrap();
    assert_eq!(feedback[0].ai_explanation.as_deref(), Some("Because X."));
    assert_eq!(feedback[0].result.explanation, "basic arithmetic");
    assert!(!feedback[0].result.is_correct);
    assert!(feedback[1].result.is_correct && feedback[1].ai_explanation.is_none());

    let question = "Question: 2+2?\nLearner chose: 3\nCorrect answer: 4\nNote: basic arithmetic\nExplain why the learner's choice is wrong and the correct answer is right.";
    let asked = model.asked.lock().unwrap();
    assert_eq!(*asked, [(TUTOR.to_owned(), question.to_owned())]);
}

#[tokio::test]
async fn unanswered_questions_are_explained_too() {
    let (_, quiz) = authored().await;
    let model = Scripted::default();
    let feedback = use_cases::explain(&model, &quiz, &Answers::new(), "pt-BR").await;
    let selected = feedback
        .unwrap()
        .into_iter()
        .map(|f| f.result.selected_option_id);
    assert!(selected.eq([None, None]));

    let asked = model.asked.lock().unwrap();
    assert_eq!(asked.len(), 2);
    assert_eq!(
        asked[0].0,
        format!("{TUTOR} Respond in Brazilian Portuguese.")
    );
    assert_eq!(
        asked[1].1,
        "Question: Sky colour?\nLearner chose: (no answer)\nCorrect answer: blue\nNote: (none)\nExplain why the learner's choice is wrong and the correct answer is right."
    );
}

#[tokio::test]
async fn feedback_fails_when_the_model_does() {
    let (_, quiz) = authored().await;
    let model = Scripted {
        is_down: true,
        ..Scripted::default()
    };
    let result = use_cases::explain(&model, &quiz, &Answers::new(), "en").await;
    assert!(matches!(result, Err(ExplainError::Provider(_))));
    assert_eq!(model.asked.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn pages_are_limited_and_filters_kept() {
    let service = InMemory::default();
    let filter = QuizFilter {
        course_slug: Some("python-101".to_owned()),
        category_slug: Some("programming".to_owned()),
        attempted: true,
        cursor: Some("abc".to_owned()),
        limit: 20,
    };
    for limit in [20, 9999, 0] {
        let filter = QuizFilter {
            limit,
            ..filter.clone()
        };
        use_cases::browse(&service, LEARNER, filter).await.unwrap();
    }
    let listed = service.listed.lock().unwrap();
    assert_eq!(listed[0], filter);
    assert_eq!((listed[1].limit, listed[2].limit), (100, 1));
}
