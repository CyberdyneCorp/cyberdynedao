//! The answer agent's tools. They read the records of the caller only: whose they are is never
//! an argument the model could choose.

use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::llm::{ChatModel, ToolCall};
use cyberdyne_domain::ai_chat::toolbox::{LearnerRecords, ToolFailure};
use cyberdyne_domain::notebook::NoteKind;
use cyberdyne_domain::recommendations::SituationReader;
use cyberdyne_domain::text::head;
use serde_json::{Value, json};
use uuid::Uuid;

use super::PROPOSAL_TOOL;
use crate::ai_chat::tooling::{Arguments, ToolOutcome, Toolset, answer, refusal};
use crate::recommendations::{RecommendationsCache, recommend};
use crate::sources::Sources;

const MAX_NOTE_CHARS: usize = 600;
const OPERATIONS: [&str; 2] = ["create", "append"];

#[derive(Clone)]
pub struct AgentServices {
    pub learner: Arc<dyn LearnerRecords>,
    pub situations: Arc<dyn SituationReader>,
    pub model: Arc<dyn ChatModel>,
    pub recommendations: Arc<RecommendationsCache>,
    pub sources: Sources,
}

/// A notebook entry the learner may accept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookProposal {
    /// `create` or `append`.
    pub operation: &'static str,
    pub body: String,
    pub title: Option<String>,
    pub note_type: Option<NoteKind>,
    /// The entry to append to.
    pub target_note_id: Option<String>,
}

pub struct AgentTools {
    services: AgentServices,
    user_id: Uuid,
    proposal: Option<NotebookProposal>,
}

impl AgentTools {
    pub fn new(services: AgentServices, user_id: Uuid) -> Self {
        Self {
            services,
            user_id,
            proposal: None,
        }
    }

    pub fn into_proposal(self) -> Option<NotebookProposal> {
        self.proposal
    }

    async fn progress(&self) -> ToolOutcome {
        let started = self.services.learner.started_courses(self.user_id).await?;
        let started: Vec<Value> = started
            .iter()
            .map(|course| {
                json!({
                    "slug": course.slug,
                    "completedLessons": course.completion.completed,
                    "totalLessons": course.completion.total,
                    "percent": course.completion.percent(),
                    "completed": course.completion.is_complete(),
                })
            })
            .collect();
        Ok(json!({ "courses": started }))
    }

    async fn learning_state(&self) -> ToolOutcome {
        let records = &self.services.learner;
        let enrollments = records.enrollments(self.user_id).await?;
        let progress = records.module_progress(self.user_id).await?;
        let certificates = records.certificates(self.user_id).await?;
        Ok(json!({
            "enrollments": enrollments.iter()
                .map(|e| json!({"pathSlug": e.path_slug, "status": e.status.to_string()}))
                .collect::<Value>(),
            "progress": progress.iter()
                .map(|p| json!({"moduleSlug": p.module_slug, "percent": p.percent}))
                .collect::<Value>(),
            "certificates": certificates.iter()
                .map(|c| json!({
                    "pathSlug": c.path_slug,
                    "verificationHash": c.verification_hash,
                }))
                .collect::<Value>(),
        }))
    }

    async fn recommendations(&self) -> ToolOutcome {
        let services = &self.services;
        let found = recommend(
            services.situations.as_ref(),
            services.model.as_ref(),
            &services.recommendations,
            self.user_id,
            Instant::now(),
        )
        .await
        .map_err(|error| ToolFailure(error.to_string()))?;
        let courses: Vec<Value> = found
            .courses
            .iter()
            .map(|course| {
                json!({
                    "slug": course.slug,
                    "title": course.title,
                    "level": course.level.to_string(),
                    "reason": course.reason,
                })
            })
            .collect();
        Ok(json!({"summary": found.summary, "courses": courses}))
    }

    async fn notes(&self, arguments: &Arguments) -> ToolOutcome {
        let course = trimmed(arguments, "course_slug")?;
        let records = &self.services.learner;
        let page = records.lesson_notes(self.user_id, course).await?;
        let notes: Vec<Value> = page
            .items
            .iter()
            .map(|note| {
                json!({
                    "courseSlug": note.course_slug,
                    "lessonId": note.lesson_id,
                    "quote": note.quote,
                    "body": head(&note.body, MAX_NOTE_CHARS),
                })
            })
            .collect();
        Ok(json!({ "notes": notes }))
    }

    /// Remembers what the model proposes to write. Nothing is written.
    fn propose(&mut self, arguments: &Arguments) -> ToolOutcome {
        let operation = arguments.get("op")?.and_then(Value::as_str);
        let Some(operation) = OPERATIONS.into_iter().find(|op| Some(*op) == operation) else {
            return Ok(json!({"error": "invalid_op", "expected": OPERATIONS}));
        };
        let Some(body) = trimmed(arguments, "body")? else {
            return refusal("missing_body");
        };
        let target = trimmed(arguments, "target_note_id")?;
        if operation == "append" && target.is_none() {
            return refusal("append_requires_target_note_id");
        }
        let note_type = trimmed(arguments, "type")?;
        self.proposal = Some(NotebookProposal {
            operation,
            body: body.to_owned(),
            title: trimmed(arguments, "title")?.map(str::to_owned),
            // A type the model made up is dropped rather than failing the proposal.
            note_type: note_type.and_then(|kind| kind.parse().ok()),
            target_note_id: target.map(str::to_owned),
        });
        Ok(json!({"status": "proposed", "op": operation}))
    }
}

/// A text argument with something in it; anything else counts as absent.
fn trimmed<'a>(arguments: &'a Arguments, name: &str) -> Result<Option<&'a str>, ToolFailure> {
    let text = arguments.get(name)?.and_then(Value::as_str).map(str::trim);
    Ok(text.filter(|text| !text.is_empty()))
}

#[async_trait]
impl Toolset for AgentTools {
    async fn run(&mut self, call: &ToolCall) -> String {
        // Unreadable arguments count as none.
        let arguments = Arguments::parse(&call.arguments_json)
            .filter(Arguments::is_object)
            .unwrap_or_else(Arguments::empty);
        let outcome = match call.name.as_str() {
            "get_my_progress" => Some(self.progress().await),
            "get_my_learning_state" => Some(self.learning_state().await),
            "get_my_recommendations" => Some(self.recommendations().await),
            "get_my_notes" => Some(self.notes(&arguments).await),
            PROPOSAL_TOOL => Some(self.propose(&arguments)),
            other => self.services.sources.run(other, &arguments).await,
        };
        answer(&call.name, outcome)
    }
}
