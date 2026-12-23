#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;

use async_trait::async_trait;
use axum::http::StatusCode;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_testkit::{Client, Reply, with_service, with_state};
use futures_core::stream::BoxStream;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(0x11);

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{LEARNER}"))
}

fn admin(lesson: Uuid) -> String {
    format!("/api/v1/admin/lessons/{lesson}/quiz")
}

fn player(lesson: Uuid) -> String {
    format!("/api/v1/lessons/{lesson}/quiz")
}

/// A course with the given number of lessons.
async fn lessons(pool: &PgPool, count: usize) -> Vec<Uuid> {
    let course = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO courses (id, slug, title, description, level, status, mandatory, sort_order,
                              created_at)
         VALUES ($1, 'quiz-course', 'Quiz Course', 'd', 'Beginner', 'published', false, 0, now())",
    )
    .bind(course)
    .execute(pool)
    .await
    .unwrap();
    let ids: Vec<_> = (0..count).map(|_| Uuid::new_v4()).collect();
    sqlx::query(
        "INSERT INTO lessons (id, course_id, title, lesson_type, sort_order, created_at)
         SELECT unnest($1::uuid[]), $2, 'Assessment', 'quiz', 0, now()",
    )
    .bind(&ids)
    .bind(course)
    .execute(pool)
    .await
    .unwrap();
    ids
}

fn question(prompt: &str, explanation: &str, options: [(&str, bool); 2]) -> Value {
    let options = options.map(|(text, right)| json!({ "text": text, "isCorrect": right }));
    json!({ "prompt": prompt, "explanation": explanation, "options": options })
}

fn body() -> Value {
    json!({
        "passingScore": 70,
        "questions": [
            question("2 + 2 = ?", "Addition.", [("3", false), ("4", true)]),
            question("Sky colour?", "Scattering.", [("Blue", true), ("Green", false)]),
        ],
    })
}

async fn author(client: &Client, lesson: Uuid) -> Value {
    let reply = client.editor().put(&admin(lesson), body()).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

/// Chooses the right option of each question, or the wrong one.
fn choose(quiz: &Value, right: &[bool]) -> Value {
    let questions = quiz["questions"].as_array().unwrap();
    let mut answers = json!({});
    for (question, right) in questions.iter().zip(right) {
        let mut options = question["options"].as_array().unwrap().iter();
        let option = options
            .find(|option| option["isCorrect"] == *right)
            .unwrap();
        answers[question["id"].as_str().unwrap()] = option["id"].clone();
    }
    json!({ "answers": answers })
}

async fn submit(client: &Client, lesson: Uuid, answers: Value) -> Reply {
    client
        .post(&format!("{}/attempts", player(lesson)), answers)
        .await
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let query = format!("SELECT count(*) FROM {table}");
    sqlx::query_scalar(&query).fetch_one(pool).await.unwrap()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_quiz_is_authored_taken_and_retaken_without_giving_answers_away() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let quiz = author(&client, lesson).await;
        assert_eq!(client.editor().get(&admin(lesson)).await.json(), quiz);

        let learner = learner(&client);
        let seen = learner.get(&player(lesson)).await;
        assert_eq!(seen.status, StatusCode::OK);
        let expected = |question: &Value| {
            let option = |option: &Value| json!({ "id": option["id"], "text": option["text"] });
            let options: Vec<_> = question["options"]
                .as_array()
                .unwrap()
                .iter()
                .map(option)
                .collect();
            json!({ "id": question["id"], "prompt": question["prompt"], "options": options })
        };
        let questions: Vec<_> = quiz["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(expected)
            .collect();
        assert_eq!(
            seen.json(),
            json!({ "lessonId": lesson, "passingScore": 70, "questions": questions })
        );

        let passed = submit(&learner, lesson, choose(&quiz, &[true, true])).await;
        assert_eq!(passed.status, StatusCode::CREATED);
        let passed = passed.json();
        assert_eq!(
            (&passed["score"], &passed["passed"]),
            (&json!(100), &json!(true))
        );
        assert_eq!(passed["results"][0]["explanation"], "Addition.");
        let failed = submit(&learner, lesson, json!({ "answers": {} }))
            .await
            .json();
        assert_eq!(
            (&failed["score"], &failed["passed"]),
            (&json!(0), &json!(false))
        );

        let history = learner
            .get(&format!("{}/attempts", player(lesson)))
            .await
            .json();
        let numbers: Vec<_> = history
            .as_array()
            .unwrap()
            .iter()
            .map(|a| &a["attemptNumber"])
            .collect();
        assert_eq!(numbers, [1, 2]);
        assert_eq!(history[0]["submittedAt"], passed["submittedAt"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn feedback_explains_wrong_answers_and_records_nothing() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let quiz = author(&client, lesson).await;
        let learner = learner(&client);
        let path = format!("{}/feedback", player(lesson));
        let reply = learner.post(&path, choose(&quiz, &[false, true])).await;
        assert_eq!(reply.status, StatusCode::OK);
        let feedback = reply.json();
        assert_eq!(feedback[0]["isCorrect"], false);
        assert_eq!(feedback[0]["staticExplanation"], "Addition.");
        assert!(
            feedback[0]["aiExplanation"]
                .as_str()
                .unwrap()
                .contains("offline")
        );
        assert_eq!(
            (&feedback[1]["isCorrect"], &feedback[1]["aiExplanation"]),
            (&json!(true), &Value::Null)
        );

        let history = learner.get(&format!("{}/attempts", player(lesson))).await;
        assert_eq!(history.json(), json!([]));
        let missing = format!("{}/feedback", player(Uuid::nil()));
        assert_eq!(
            learner
                .post(&missing, json!({ "answers": {} }))
                .await
                .status,
            StatusCode::NOT_FOUND
        );
    })
    .await;
}

/// Uses the only database connection while it "thinks", then fails.
struct NeedsTheConnection(PgPool);

#[async_trait]
impl ChatModel for NeedsTheConnection {
    async fn complete(&self, _: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        assert_eq!(count(&self.0, "quizzes").await, 1);
        Err(ProviderError::Failed("a secret reason".to_owned()))
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unreachable!("nothing here is streamed")
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_failing_model_answers_500_and_never_holds_a_connection() {
    let one_connection = |state: &mut cyberdyne_http::AppState| {
        let options = (*state.pool.connect_options()).clone();
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1);
        state.pool = pool.connect_lazy_with(options);
        state.chat_model = Arc::new(NeedsTheConnection(state.pool.clone()));
    };
    with_state(one_connection, |client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        author(&client, lesson).await;
        let path = format!("{}/feedback", player(lesson));
        let reply = learner(&client).post(&path, json!({ "answers": {} })).await;
        assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(reply.bytes, b"Internal Server Error");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn invalid_quizzes_and_attempts_are_refused() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let two_right = json!({ "questions": [question("q", "", [("a", true), ("b", true)])] });
        let refused = client.editor().put(&admin(lesson), two_right).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(count(&pool, "quizzes").await, 0);

        let unknown = json!({ "questions": [question("q", "", [("a", true), ("b", false)])] });
        let missing = client.editor().put(&admin(Uuid::nil()), unknown).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        let detail = format!("no lesson with id={}", Uuid::nil());
        assert_eq!(missing.json(), json!({ "detail": detail }));

        author(&client, lesson).await;
        let stranger = json!({ "answers": { Uuid::nil().to_string(): Uuid::nil() } });
        let refused = submit(&learner(&client), lesson, stranger).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            refused.json()["detail"],
            format!("unknown question {}", Uuid::nil())
        );
        assert_eq!(count(&pool, "quiz_attempts").await, 0);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn deleting_a_quiz_deletes_its_attempts() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        author(&client, lesson).await;
        let learner = learner(&client);
        submit(&learner, lesson, json!({ "answers": {} })).await;
        let delete = async || client.editor().delete(&admin(lesson)).await.status;
        assert_eq!(delete().await, StatusCode::NO_CONTENT);
        assert_eq!(
            learner.get(&player(lesson)).await.status,
            StatusCode::NOT_FOUND
        );
        assert_eq!(count(&pool, "quiz_attempts").await, 0);
        assert_eq!(delete().await, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn quizzes_need_the_right_caller() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        author(&client, lesson).await;
        assert_eq!(
            client.get(&player(lesson)).await.status,
            StatusCode::UNAUTHORIZED
        );
        let learner = learner(&client);
        assert_eq!(
            learner.get(&admin(lesson)).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            learner.put(&admin(lesson), body()).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            learner.delete(&admin(lesson)).await.status,
            StatusCode::FORBIDDEN
        );
        let service = client.with_token("service:bot");
        assert_eq!(service.get(&player(lesson)).await.status, StatusCode::OK);
        let refused = submit(&service, lesson, json!({ "answers": {} })).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn authoring_again_keeps_ids_and_translations() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let quiz = author(&client, lesson).await;
        sqlx::query(
            "INSERT INTO quiz_question_translations
             SELECT gen_random_uuid(), id, 'pt-BR', 'Quanto é 2 + 2?', '', 'h' FROM quiz_questions
             WHERE sort_order = 0",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO quiz_option_translations
             SELECT gen_random_uuid(), id, 'pt-BR', 'quatro', 'h' FROM quiz_options
             WHERE text = '4'",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(author(&client, lesson).await, quiz);

        let localized = format!("{}?lang=pt-BR", player(lesson));
        let seen = learner(&client).get(&localized).await.json();
        assert_eq!(seen["questions"][0]["prompt"], "Quanto é 2 + 2?");
        assert_eq!(seen["questions"][0]["options"][0]["text"], "3");
        assert_eq!(seen["questions"][0]["options"][1]["text"], "quatro");
        assert_eq!(seen["questions"][1]["prompt"], "Sky colour?");
        // What has no translation stays in English, explanations included.
        let attempts = format!("{}/attempts?lang=pt-BR", player(lesson));
        let graded = learner(&client)
            .post(&attempts, json!({ "answers": {} }))
            .await
            .json();
        assert_eq!(graded["results"][0]["explanation"], "Addition.");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn authoring_again_drops_what_was_removed() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let before = author(&client, lesson).await;
        let shorter = json!({
            "passingScore": 80,
            "questions": [question("Only one now", "", [("yes", true), ("no", false)])],
        });
        let after = client.editor().put(&admin(lesson), shorter).await.json();
        assert_eq!(
            (&after["id"], &after["passingScore"]),
            (&before["id"], &json!(80))
        );
        assert_eq!(after["questions"][0]["id"], before["questions"][0]["id"]);
        assert_eq!(client.editor().get(&admin(lesson)).await.json(), after);
        assert_eq!(count(&pool, "quiz_questions").await, 1);
        assert_eq!(count(&pool, "quiz_options").await, 2);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn answers_are_stored_in_the_order_sent() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let questions = (0..8).map(|n| question(&format!("q{n}"), "", [("a", true), ("b", false)]));
        let body = json!({ "questions": questions.collect::<Vec<_>>() });
        let quiz = client.editor().put(&admin(lesson), body).await.json();
        let answers = choose(&quiz, &[true; 8]);
        submit(&learner(&client), lesson, answers.clone()).await;
        let query = sqlx::query_scalar("SELECT answers::text FROM quiz_attempts");
        let stored: String = query.fetch_one(&pool).await.unwrap();
        assert_eq!(stored, answers["answers"].to_string());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn passing_the_last_quiz_of_a_course_awards_its_certificate_once() {
    with_service(|client, pool| async move {
        let lessons = lessons(&pool, 2).await;
        let learner = learner(&client);
        let mut answers = Vec::new();
        for &lesson in &lessons {
            answers.push(choose(&author(&client, lesson).await, &[true, true]));
        }
        submit(&learner, lessons[0], json!({ "answers": {} })).await;
        assert_eq!(count(&pool, "lesson_progress").await, 0);

        submit(&learner, lessons[0], answers[0].clone()).await;
        assert_eq!(count(&pool, "lesson_progress").await, 1);
        assert_eq!(count(&pool, "course_certificates").await, 0);

        submit(&learner, lessons[1], answers[1].clone()).await;
        let certificate =
            "SELECT id, course_slug, length(verification_hash) FROM course_certificates";
        let first: (Uuid, String, i32) =
            sqlx::query_as(certificate).fetch_one(&pool).await.unwrap();
        assert_eq!((first.1.as_str(), first.2), ("quiz-course", 64));

        let progress = "SELECT completed_at FROM lesson_progress WHERE lesson_id = $1";
        let completed = async || {
            let query = sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(progress);
            query.bind(lessons[1]).fetch_one(&pool).await.unwrap()
        };
        let at = completed().await;
        submit(&learner, lessons[1], answers[1].clone()).await;
        submit(&learner, lessons[1], json!({ "answers": {} })).await;
        assert_eq!(completed().await, at);
        let again: (Uuid, String, i32) =
            sqlx::query_as(certificate).fetch_one(&pool).await.unwrap();
        assert_eq!(again.0, first.0);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn simultaneous_submissions_are_all_recorded_with_one_certificate() {
    with_service(|client, pool| async move {
        let lesson = lessons(&pool, 1).await[0];
        let answers = choose(&author(&client, lesson).await, &[true, true]);
        let submissions = (0..6).map(|_| {
            let (learner, answers) = (learner(&client), answers.clone());
            tokio::spawn(async move { submit(&learner, lesson, answers).await.status })
        });
        for submission in submissions.collect::<Vec<_>>() {
            assert_eq!(submission.await.unwrap(), StatusCode::CREATED);
        }
        assert_eq!(count(&pool, "quiz_attempts").await, 6);
        assert_eq!(count(&pool, "lesson_progress").await, 1);
        assert_eq!(count(&pool, "course_certificates").await, 1);
    })
    .await;
}
