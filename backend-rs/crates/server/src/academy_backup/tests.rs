use std::sync::{Arc, Mutex};

use axum::Json;
use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use reqwest::Client;

use super::*;

/// Written by the Python tool.
const PYTHON_FILE: &[u8] = include_bytes!("../../testdata/academy_backup.json");

/// A deployed Academy, as far as backups see it. Publishing gives lessons new ids.
#[derive(Default)]
struct Academy {
    courses: Vec<Value>,
    quizzes: Vec<(String, Value)>,
    calls: Vec<String>,
    published: usize,
    loses_lessons: bool,
    broken_quizzes: bool,
}

type Shared = Arc<Mutex<Academy>>;

impl Academy {
    fn course(&mut self, slug: &str) -> Option<&mut Value> {
        self.courses
            .iter_mut()
            .find(|course| course["slug"] == slug)
    }

    fn answer(&mut self, call: &str, mut body: Value) -> Response {
        let parts: Vec<_> = call.split(['/', ' ']).collect();
        match parts[..] {
            ["GET", "courses"] => Json(json!(self.courses)).into_response(),
            ["GET", "courses", slug] => match self.course(slug) {
                Some(course) => Json(course.clone()).into_response(),
                None => StatusCode::NOT_FOUND.into_response(),
            },
            ["DELETE", "admin", "courses", slug] => {
                self.courses.retain(|course| course["slug"] != slug);
                StatusCode::NO_CONTENT.into_response()
            }
            ["POST", "admin", "courses"] => {
                body["status"] = json!("draft");
                body["lessons"] = json!([]);
                self.courses.push(body);
                StatusCode::CREATED.into_response()
            }
            ["POST", "admin", "courses", slug, "lessons"] => {
                let lost = self.loses_lessons;
                let lessons = self.course(slug).unwrap()["lessons"]
                    .as_array_mut()
                    .unwrap();
                body["id"] = json!(format!("{slug}-{}", lessons.len()));
                if !lost {
                    lessons.push(body);
                }
                StatusCode::CREATED.into_response()
            }
            ["POST", "admin", "courses", slug, "publish"] => {
                self.published += 1;
                let edition = self.published;
                let course = self.course(slug).unwrap();
                course["status"] = json!("published");
                for lesson in course["lessons"].as_array_mut().unwrap() {
                    let id = format!("{}-{edition}", lesson["id"].as_str().unwrap());
                    lesson["id"] = json!(id);
                }
                StatusCode::OK.into_response()
            }
            ["GET", "admin", "lessons", ..] if self.broken_quizzes => {
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            ["GET", "admin", "lessons", id, "quiz"] => {
                match self.quizzes.iter().find(|(lesson, _)| lesson == id) {
                    Some((_, quiz)) => Json(quiz.clone()).into_response(),
                    None => StatusCode::NOT_FOUND.into_response(),
                }
            }
            ["PUT", "admin", "lessons", id, "quiz"] => {
                self.quizzes.push((id.to_owned(), body));
                StatusCode::OK.into_response()
            }
            _ => panic!("unexpected {call}"),
        }
    }
}

async fn handle(State(academy): State<Shared>, request: Request) -> Response {
    assert_eq!(request.headers()["authorization"], "Bearer token");
    let call = format!("{} {}", request.method(), request.uri().path());
    let call = call.replace("/api/v1/", "");
    let bytes = axum::body::to_bytes(request.into_body(), usize::MAX);
    let body = serde_json::from_slice(&bytes.await.unwrap()).unwrap_or_default();
    let mut academy = academy.lock().unwrap();
    academy.calls.push(call.clone());
    academy.answer(&call, body)
}

async fn serve(academy: Academy) -> (AcademyApi, Shared) {
    let shared = Arc::new(Mutex::new(academy));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app = axum::Router::new()
        .fallback(handle)
        .with_state(shared.clone());
    tokio::spawn(async move { axum::serve(listener, app).await });
    (
        AcademyApi::new(Client::new(), base, "token".to_owned()),
        shared,
    )
}

fn python_backup() -> Backup {
    serde_json::from_slice(PYTHON_FILE).unwrap()
}

/// Exit codes only compare as text.
fn is(code: ExitCode, expected: ExitCode) -> bool {
    format!("{code:?}") == format!("{expected:?}")
}

#[test]
fn files_are_written_exactly_as_python_does() {
    let written = python_backup().text().unwrap();
    assert_eq!(
        String::from_utf8(written).unwrap(),
        String::from_utf8(PYTHON_FILE.to_vec()).unwrap()
    );
}

#[test]
fn bodies_carry_only_what_was_saved() {
    let course = &python_backup().courses[0];
    let body = course.create_body();
    assert_eq!(
        (&body["slug"], &body["level"]),
        (&json!("demo-course"), &json!("Intermediate"))
    );
    let text = course.lessons[0].create_body(0);
    assert!(
        text["textBody"]
            .as_str()
            .unwrap()
            .starts_with("# Hello\n\n$$x=1$$")
    );
    assert!(text.get("contentUrl").is_none());
    let video = course.lessons[1].create_body(1);
    assert_eq!(video["contentUrl"], "https://youtu.be/abc");
    assert!(video.get("textBody").is_none() && video.get("duration").is_none());
    let unplaced = Lesson {
        sort_order: None,
        ..course.lessons[1].clone()
    };
    assert_eq!(unplaced.create_body(7)["sortOrder"], 7);
    assert_eq!((course.lessons.len(), course.questions()), (4, 1));
}

#[test]
fn old_or_edited_files_may_leave_fields_out() {
    let file = json!({ "courses": [{ "slug": "a", "title": "A", "level": "Beginner", "lessons": [
        { "title": "Q", "lessonType": "quiz", "quiz": { "questions": [
            { "prompt": "?", "options": [{ "text": "x", "isCorrect": true }] }] } }] }] });
    let backup: Backup = serde_json::from_value(file).unwrap();
    let course = &backup.courses[0];
    assert!(course.is_published() && !course.mandatory);
    let quiz = course.lessons[0].quiz.as_ref().unwrap();
    assert_eq!(
        (quiz.passing_score, quiz.questions[0].explanation.as_str()),
        (70, "")
    );
}

#[tokio::test]
async fn what_is_restored_can_be_backed_up_again() {
    let (api, academy) = serve(Academy::default()).await;
    let backup = python_backup();
    let code = restore(&api, &backup, false).await.unwrap();
    assert!(is(code, ExitCode::SUCCESS));
    assert_eq!(fetch(&api).await.unwrap().courses, backup.courses);
    let quizzes = &academy.lock().unwrap().quizzes;
    let [(lesson, _)] = &quizzes[..] else {
        panic!("one quiz")
    };
    // Python gave it to the first quiz lesson, which has none.
    assert_eq!(lesson, "demo-course-3-1");
}

#[tokio::test]
async fn existing_courses_are_only_replaced_on_request() {
    let existing = || Academy {
        courses: vec![
            json!({ "slug": "demo-course", "title": "Mine", "level": "Beginner",
                              "lessons": [] }),
        ],
        ..Academy::default()
    };
    let (api, academy) = serve(existing()).await;
    restore(&api, &python_backup(), false).await.unwrap();
    assert_eq!(academy.lock().unwrap().courses[0]["title"], "Mine");

    let (api, academy) = serve(existing()).await;
    restore(&api, &python_backup(), true).await.unwrap();
    let academy = academy.lock().unwrap();
    assert_eq!(academy.courses[0]["title"], "Demo Course");
    assert!(
        academy
            .calls
            .contains(&"DELETE admin/courses/demo-course".to_owned())
    );
}

#[tokio::test]
async fn a_lost_lesson_is_reported() {
    let academy = Academy {
        loses_lessons: true,
        ..Academy::default()
    };
    let (api, _) = serve(academy).await;
    let code = restore(&api, &python_backup(), false).await.unwrap();
    assert!(is(code, ExitCode::FAILURE));
}

#[tokio::test]
async fn nothing_is_saved_when_something_cannot_be_read() {
    let quiz = json!({ "id": "q", "title": "Q", "lessonType": "quiz" });
    let academy = Academy {
        courses: vec![json!({ "slug": "a", "title": "A", "level": "Beginner", "lessons": [quiz] })],
        broken_quizzes: true,
        ..Academy::default()
    };
    let (api, _) = serve(academy).await;
    let out = std::env::temp_dir().join(format!("backup-{}.json", std::process::id()));
    let failed = save(&api, Some(&out)).await.unwrap_err();
    assert!(failed.to_string().contains("500"), "{failed}");
    assert!(!out.exists());
}

#[tokio::test]
async fn replacing_must_be_confirmed() {
    let options = Options {
        insecure: false,
        action: Action::Restore {
            file: concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/academy_backup.json").into(),
            replace: true,
            yes: false,
        },
    };
    assert!(is(run(&options).await.unwrap(), REFUSED.into()));
}
