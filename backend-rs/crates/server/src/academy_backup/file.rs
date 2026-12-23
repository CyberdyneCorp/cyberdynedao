//! The backup file. Its form is shared with the Python tool, which wrote the existing ones.

use std::path::Path;

use anyhow::Context;
use chrono::{DateTime, Local, SecondsFormat};
use serde::{Deserialize, Serialize};
use serde_json::ser::PrettyFormatter;
use serde_json::{Map, Value, json};

const VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    created_at: String,
    pub courses: Vec<Course>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub level: String,
    #[serde(default = "published")]
    pub status: String,
    #[serde(default)]
    pub mandatory: bool,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub title: String,
    pub lesson_type: String,
    pub text_body: Option<String>,
    pub content_url: Option<String>,
    pub duration: Option<String>,
    pub sort_order: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiz: Option<Quiz>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quiz {
    #[serde(default = "passing_score")]
    pub passing_score: i64,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Question {
    pub prompt: String,
    #[serde(default)]
    pub explanation: String,
    pub options: Vec<Answer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub text: String,
    pub is_correct: bool,
}

fn published() -> String {
    "published".to_owned()
}

fn passing_score() -> i64 {
    70
}

impl Backup {
    pub fn new(now: DateTime<Local>, courses: Vec<Course>) -> Self {
        Self {
            version: VERSION,
            created_at: now.to_rfc3339_opts(SecondsFormat::Micros, false),
            courses,
        }
    }

    pub fn read(path: &Path) -> anyhow::Result<Self> {
        let read = || anyhow::Ok(serde_json::from_slice(&std::fs::read(path)?)?);
        read().with_context(|| format!("reading {}", path.display()))
    }

    pub fn write(&self, path: &Path) -> anyhow::Result<()> {
        let write = || std::fs::write(path, self.text()?).map_err(anyhow::Error::from);
        write().with_context(|| format!("writing {}", path.display()))
    }

    pub fn text(&self) -> serde_json::Result<Vec<u8>> {
        let mut text = Vec::new();
        let indented = PrettyFormatter::with_indent(b" ");
        self.serialize(&mut serde_json::Serializer::with_formatter(
            &mut text, indented,
        ))?;
        Ok(text)
    }
}

impl Course {
    pub fn is_published(&self) -> bool {
        self.status == "published"
    }

    pub fn questions(&self) -> usize {
        let quizzes = self
            .lessons
            .iter()
            .filter_map(|lesson| lesson.quiz.as_ref());
        quizzes.map(|quiz| quiz.questions.len()).sum()
    }

    /// The request that creates the course, still without lessons.
    pub fn create_body(&self) -> Value {
        json!({
            "slug": self.slug,
            "title": self.title,
            "description": self.description,
            "level": self.level,
            "mandatory": self.mandatory,
            "sortOrder": self.sort_order,
        })
    }
}

impl Lesson {
    pub fn is_quiz(&self) -> bool {
        self.lesson_type == "quiz"
    }

    /// `place` orders a lesson that was saved without a position.
    pub fn create_body(&self, place: usize) -> Value {
        let mut body = Map::new();
        body.insert("title".to_owned(), json!(self.title));
        body.insert("lessonType".to_owned(), json!(self.lesson_type));
        let sort_order = self.sort_order.map_or(json!(place), |order| json!(order));
        body.insert("sortOrder".to_owned(), sort_order);
        let optional = [
            ("textBody", &self.text_body),
            ("contentUrl", &self.content_url),
            ("duration", &self.duration),
        ];
        for (name, value) in optional {
            if let Some(value) = value {
                body.insert(name.to_owned(), json!(value));
            }
        }
        Value::Object(body)
    }
}
