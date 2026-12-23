//! `academy-backup`: saves the courses of a deployed Academy to a JSON file, and recreates them.
//!
//! Saving only reads, and writes no file unless every course could be read. Restoring leaves
//! existing courses alone unless told to replace them, and checks each course afterwards.

mod file;
#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, bail, ensure};
use chrono::Local;
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::academy_api::{AcademyApi, Credentials};
use file::{Backup, Course, Lesson, Quiz};

/// What a command that was not understood, or not confirmed, exits with.
const REFUSED: u8 = 2;

#[derive(clap::Args)]
pub struct Options {
    /// Accept any TLS certificate.
    #[arg(long, global = true)]
    insecure: bool,
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// Save every course to a JSON file.
    Backup {
        /// Default: academy_backup_<timestamp>.json
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Recreate courses from a backup file.
    Restore {
        file: PathBuf,
        /// DELETE and recreate courses that already exist.
        #[arg(long)]
        replace: bool,
        /// Confirm --replace.
        #[arg(long)]
        yes: bool,
    },
}

pub async fn run(options: &Options) -> anyhow::Result<ExitCode> {
    match &options.action {
        Action::Backup { out } => {
            let Some(api) = connect(options.insecure).await? else {
                return Ok(REFUSED.into());
            };
            save(&api, out.as_deref()).await
        }
        Action::Restore { file, replace, yes } => {
            let backup = Backup::read(file)?;
            if *replace && !yes {
                eprintln!(
                    "refusing to run --replace without --yes: this DELETES existing courses \
                     before recreating them."
                );
                return Ok(REFUSED.into());
            }
            let Some(api) = connect(options.insecure).await? else {
                return Ok(REFUSED.into());
            };
            let mode = if *replace {
                "replace"
            } else {
                "create/skip-existing"
            };
            let (file, courses) = (file.display(), backup.courses.len());
            println!("restoring from {file} ({courses} courses, mode={mode})…");
            restore(&api, &backup, *replace).await
        }
    }
}

async fn connect(insecure: bool) -> anyhow::Result<Option<AcademyApi>> {
    let Some(credentials) = Credentials::from_env() else {
        eprintln!("error: set ACADEMY_TOKEN, or ACADEMY_EMAIL and ACADEMY_PASSWORD.");
        return Ok(None);
    };
    AcademyApi::connect(credentials, insecure).await.map(Some)
}

/// Sends one request that must succeed.
async fn call(
    api: &AcademyApi,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<Value> {
    let (status, answer) = api.send(method.clone(), path, body).await?;
    ensure!(status.is_success(), "{method} {path}: {status} {answer}");
    Ok(answer)
}

/// `None` for what does not exist.
async fn find(api: &AcademyApi, path: &str) -> anyhow::Result<Option<Value>> {
    let (status, answer) = api.send(Method::GET, path, None).await?;
    if status == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    ensure!(status.is_success(), "GET {path}: {status} {answer}");
    Ok(Some(answer))
}

/// A lesson as the API lists it: what is backed up, and the id its quiz is found by.
#[derive(Deserialize)]
struct LiveLesson {
    id: String,
    #[serde(flatten)]
    lesson: Lesson,
}

#[derive(Deserialize)]
struct LiveCourse {
    #[serde(default)]
    lessons: Vec<LiveLesson>,
}

fn read<T: for<'de> Deserialize<'de>>(path: &str, answer: Value) -> anyhow::Result<T> {
    serde_json::from_value(answer).with_context(|| format!("reading {path}"))
}

async fn live_lessons(api: &AcademyApi, slug: &str) -> anyhow::Result<Vec<LiveLesson>> {
    let path = format!("/api/v1/courses/{slug}");
    let course: LiveCourse = read(&path, call(api, Method::GET, &path, None).await?)?;
    Ok(course.lessons)
}

async fn save(api: &AcademyApi, out: Option<&Path>) -> anyhow::Result<ExitCode> {
    println!("backing up Academy courses…");
    let backup = fetch(api).await?;
    let default = || {
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        PathBuf::from(format!("academy_backup_{stamp}.json"))
    };
    let out = out.map_or_else(default, Path::to_owned);
    backup.write(&out)?;
    let lessons: usize = backup.courses.iter().map(|c| c.lessons.len()).sum();
    let questions: usize = backup.courses.iter().map(Course::questions).sum();
    println!(
        "\nwrote {}: {} courses, {lessons} lessons, {questions} quiz questions",
        out.display(),
        backup.courses.len()
    );
    Ok(ExitCode::SUCCESS)
}

async fn fetch(api: &AcademyApi) -> anyhow::Result<Backup> {
    let path = "/api/v1/courses";
    let listing = call(api, Method::GET, path, None).await?;
    let Value::Array(listing) = listing else {
        bail!("{path} is not a list");
    };
    let mut courses = Vec::new();
    for summary in listing {
        let slug = summary["slug"].as_str().context("a course has no slug")?;
        let course = fetch_course(api, slug).await?;
        println!("  backed up {slug} ({} lessons)", course.lessons.len());
        courses.push(course);
    }
    Ok(Backup::new(Local::now(), courses))
}

async fn fetch_course(api: &AcademyApi, slug: &str) -> anyhow::Result<Course> {
    let path = format!("/api/v1/courses/{slug}");
    let detail = call(api, Method::GET, &path, None).await?;
    let live: LiveCourse = read(&path, detail.clone())?;
    let mut course: Course = read(&path, detail)?;
    course.lessons.clear();
    for LiveLesson { id, mut lesson } in live.lessons {
        if lesson.is_quiz() {
            let path = format!("/api/v1/admin/lessons/{id}/quiz");
            // Its quiz may not have been written yet.
            let quiz = find(api, &path).await?;
            let quiz = quiz.filter(|quiz| quiz.get("questions").is_some());
            lesson.quiz = quiz.map(|quiz| read::<Quiz>(&path, quiz)).transpose()?;
        }
        course.lessons.push(lesson);
    }
    Ok(course)
}

async fn restore(api: &AcademyApi, backup: &Backup, replace: bool) -> anyhow::Result<ExitCode> {
    let (mut created, mut replaced, mut skipped) = (0, 0, 0);
    let mut problems = Vec::new();
    for course in &backup.courses {
        let slug = &course.slug;
        let exists = find(api, &format!("/api/v1/courses/{slug}"))
            .await?
            .is_some();
        if exists && !replace {
            skipped += 1;
            println!("  skip {slug} (already exists)");
            continue;
        }
        if exists {
            let path = format!("/api/v1/admin/courses/{slug}");
            call(api, Method::DELETE, &path, None).await?;
            replaced += 1;
        } else {
            created += 1;
        }
        create(api, course).await?;
        println!("  {} {slug}", if exists { "replaced" } else { "created" });
        let (wanted, found) = (course.lessons.len(), live_lessons(api, slug).await?.len());
        if wanted != found {
            problems.push(format!("{slug}: expected {wanted} lessons, found {found}"));
        }
    }
    println!(
        "\nrestore: {created} created, {replaced} replaced, {skipped} skipped, \
         {} verification failures",
        problems.len()
    );
    for problem in &problems {
        println!("  ! {problem}");
    }
    let complete = problems.is_empty();
    Ok(if complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

async fn create(api: &AcademyApi, course: &Course) -> anyhow::Result<()> {
    let courses = "/api/v1/admin/courses";
    call(api, Method::POST, courses, Some(&course.create_body())).await?;
    let path = format!("{courses}/{}", course.slug);
    let lessons = format!("{path}/lessons");
    for (place, lesson) in course.lessons.iter().enumerate() {
        let body = lesson.create_body(place);
        call(api, Method::POST, &lessons, Some(&body)).await?;
    }
    if course.is_published() {
        call(api, Method::POST, &format!("{path}/publish"), None).await?;
    }
    // Publishing may give lessons new ids, so quizzes come last. A lesson without a quiz keeps
    // its place, or the quizzes after it would move to the wrong lessons.
    let live = live_lessons(api, &course.slug).await?;
    let live = live.iter().filter(|live| live.lesson.is_quiz());
    let saved = course.lessons.iter().filter(|lesson| lesson.is_quiz());
    for (live, saved) in live.zip(saved) {
        if let Some(quiz) = &saved.quiz {
            let path = format!("/api/v1/admin/lessons/{}/quiz", live.id);
            call(api, Method::PUT, &path, Some(&json!(quiz))).await?;
        }
    }
    Ok(())
}
