//! An Academy and a queue in memory, and models that answer in known ways.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use cyberdyne_domain::academy_translation::{
    AcademyTranslations, ClaimedJob, CourseRef, MAX_ATTEMPTS, Passage, PassageKind, Translation,
    TranslationQueue,
};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_domain::storage::StorageError;
use futures_core::stream::BoxStream;
use uuid::Uuid;

pub fn passage(kind: PassageKind, title: &str, body: Option<&str>) -> Passage {
    Passage {
        kind,
        id: Uuid::new_v4(),
        title: title.to_owned(),
        body: body.map(str::to_owned),
        translated_from: None,
    }
}

/// One course, `alg`.
#[derive(Default)]
pub struct Academy {
    pub passages: Vec<Passage>,
    pub saved: Mutex<Vec<Translation>>,
}

impl Academy {
    pub fn new(passages: Vec<Passage>) -> Self {
        Self {
            passages,
            saved: Mutex::default(),
        }
    }

    pub fn saved(&self) -> Vec<Translation> {
        self.saved.lock().unwrap().clone()
    }
}

#[async_trait]
impl AcademyTranslations for Academy {
    async fn courses(&self) -> Result<Vec<CourseRef>, StorageError> {
        unimplemented!("not used")
    }

    async fn find_course(&self, slug: &str) -> Result<Option<CourseRef>, StorageError> {
        Ok((slug == "alg").then(|| CourseRef {
            id: Uuid::nil(),
            slug: slug.to_owned(),
        }))
    }

    async fn passages(&self, _: Uuid, language: &str) -> Result<Vec<Passage>, StorageError> {
        let saved = self.saved();
        let current = |passage: &Passage| {
            let mut passage = passage.clone();
            let found = saved
                .iter()
                .find(|saved| saved.id == passage.id && saved.language == language);
            passage.translated_from = found.map(|saved| saved.source_hash.clone());
            passage
        };
        Ok(self.passages.iter().map(current).collect())
    }

    async fn save(&self, translations: &[Translation]) -> Result<(), StorageError> {
        self.saved.lock().unwrap().extend_from_slice(translations);
        Ok(())
    }
}

pub struct Row {
    pub job: ClaimedJob,
    pub status: &'static str,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Queue(pub Mutex<Vec<Row>>);

impl Queue {
    pub fn with(slug: &str, status: &'static str) -> Self {
        let job = ClaimedJob {
            id: Uuid::new_v4(),
            course_slug: slug.to_owned(),
            language: "pt-BR".to_owned(),
            attempts: 0,
        };
        Self(Mutex::new(vec![Row {
            job,
            status,
            error: None,
        }]))
    }

    /// The only job: its status, attempts and error.
    pub fn state(&self) -> (&'static str, i32, Option<String>) {
        let rows = self.0.lock().unwrap();
        (rows[0].status, rows[0].job.attempts, rows[0].error.clone())
    }

    fn change(&self, id: Uuid, change: impl FnOnce(&mut Row)) -> Result<(), StorageError> {
        let mut rows = self.0.lock().unwrap();
        change(rows.iter_mut().find(|row| row.job.id == id).unwrap());
        Ok(())
    }
}

#[async_trait]
impl TranslationQueue for Queue {
    async fn claim(&self) -> Result<Option<ClaimedJob>, StorageError> {
        let mut rows = self.0.lock().unwrap();
        let next = rows.iter_mut().find(|row| row.status == "pending");
        Ok(next.map(|row| {
            row.status = "running";
            row.job.clone()
        }))
    }

    async fn finish(&self, job: Uuid) -> Result<(), StorageError> {
        self.change(job, |row| row.status = "done")
    }

    async fn fail(&self, job: Uuid, error: &str) -> Result<(), StorageError> {
        self.change(job, |row| {
            row.job.attempts += 1;
            row.error = Some(error.to_owned());
            let given_up = row.job.attempts >= MAX_ATTEMPTS;
            row.status = if given_up { "failed" } else { "pending" };
        })
    }

    async fn release(&self, job: Uuid) -> Result<(), StorageError> {
        self.change(job, |row| row.status = "pending")
    }

    async fn release_all(&self) -> Result<u64, StorageError> {
        let mut rows = self.0.lock().unwrap();
        let running = rows.iter_mut().filter(|row| row.status == "running");
        Ok(running.map(|row| row.status = "pending").count() as u64)
    }
}

pub enum Behaviour {
    /// Repeats the text after `[T] `.
    Echo,
    /// Loses every placeholder of a text longer than this.
    DropAbove(usize),
    /// Refuses texts with this in them, and echoes the others.
    FailOn(&'static str),
    Hang,
}

pub struct Model {
    pub behaviour: Behaviour,
    /// System prompts and texts.
    pub asked: Mutex<Vec<(String, String)>>,
}

impl Model {
    pub fn new(behaviour: Behaviour) -> Self {
        Self {
            behaviour,
            asked: Mutex::default(),
        }
    }

    pub fn asked(&self) -> Vec<(String, String)> {
        self.asked.lock().unwrap().clone()
    }
}

/// How often each text was asked for.
pub fn counts(asked: &[(String, String)]) -> HashMap<&str, usize> {
    asked.iter().fold(HashMap::new(), |mut counts, (_, text)| {
        *counts.entry(text.as_str()).or_default() += 1;
        counts
    })
}

#[async_trait]
impl ChatModel for Model {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let [message] = request.messages else {
            panic!("one message")
        };
        let text = &message.content;
        let asked = (request.system_prompt.to_owned(), text.clone());
        self.asked.lock().unwrap().push(asked);
        let content = match self.behaviour {
            Behaviour::DropAbove(limit) if text.chars().count() > limit => {
                text.replace("[[KEEP", "")
            }
            Behaviour::FailOn(word) if text.contains(word) => {
                return Err(ProviderError::Failed("boom".to_owned()));
            }
            Behaviour::Hang => std::future::pending().await,
            _ => format!("[T] {text}"),
        };
        Ok(LlmResponse {
            content,
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unimplemented!("not used")
    }
}
