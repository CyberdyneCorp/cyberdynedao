//! The answer agent: answers any question of a signed-in learner, then points at the courses
//! that cover it.

mod tools;

use std::sync::LazyLock;

use chrono::Utc;
use cyberdyne_domain::ai_chat::llm::ToolSchema;
use cyberdyne_domain::ai_chat::toolbox::DemandRegistry;
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage};
use cyberdyne_domain::course_demand::{CourseRequest, CourseRequestDraft, RequestSource};
use cyberdyne_domain::course_finder::CourseMatch;
use cyberdyne_domain::text::head;
use uuid::Uuid;

use crate::ai_chat::prompt;
use crate::ai_chat::tooling::tool_schemas;
use crate::ai_chat::turn::{Assistant, Question, Transcript, converse, split_attachments};
use crate::course_finder::CatalogIndex;
use crate::sources::SOURCE_TOOLS;
pub use tools::{AgentServices, AgentTools, NotebookProposal};

pub const AGENT_PROMPT: &str = include_str!("agent_chat/system_prompt.md");

const PROPOSAL_TOOL: &str = "propose_notebook_action";
/// Enough of the answer to tell its topic without drowning the question.
const ANSWER_QUERY_CHARS: usize = 600;
const MAX_TOPIC_CHARS: usize = 256;

pub static AGENT_TOOLS: LazyLock<Vec<ToolSchema>> = LazyLock::new(|| {
    let (mut tools, proposal): (Vec<_>, Vec<_>) =
        tool_schemas(include_str!("agent_chat/tools.json"))
            .into_iter()
            .partition(|tool| tool.name != PROPOSAL_TOOL);
    tools.extend(SOURCE_TOOLS.iter().cloned());
    tools.extend(proposal);
    tools
});

pub struct AgentAnswer {
    pub message: ChatMessage,
    /// Best first.
    pub courses: Vec<CourseMatch>,
    /// The topic, when no course covers it.
    pub unmatched_topic: Option<String>,
    /// Only proposed: the client writes it once the learner agrees.
    pub proposal: Option<NotebookProposal>,
}

/// Where answers are matched with courses, and topics without one are recorded.
pub struct Routing<'a> {
    pub index: &'a CatalogIndex,
    pub demand: &'a dyn DemandRegistry,
    pub user_id: Uuid,
}

impl Assistant<AgentTools> {
    /// Runs a whole turn. Its messages are stored only once the answer has been routed.
    pub async fn answer(
        mut self,
        question: Question,
        routing: Routing<'_>,
    ) -> Result<AgentAnswer, ChatError> {
        let repository = self.repository.as_ref();
        let session = repository.get_session(question.session_id).await?;
        session.ensure_opens_for(question.asked_by)?;
        // This agent has no workspace, so names of workspace files mean nothing to it.
        let (uploads, _) = split_attachments(&question.attachments);
        let files = self.ingestor.ingest(&uploads).await?;
        let system_prompt = [
            AGENT_PROMPT,
            &prompt::user_context(self.user.as_ref()),
            &prompt::uploaded_files(&files),
        ]
        .concat();
        let references = files.into_iter().map(|file| file.reference).collect();
        let mut transcript = Transcript::open(repository, &question, references).await?;
        converse(
            self.model.as_ref(),
            &mut self.tools,
            &AGENT_TOOLS,
            &system_prompt,
            &mut transcript,
        )
        .await?;
        let message = transcript
            .last()
            .cloned()
            .ok_or(ChatError::SessionNotFound(question.session_id))?;

        let query = routing_query(&question.content, &message.content);
        let courses = routing.index.search(&query).await?;
        let unmatched_topic = courses
            .is_empty()
            .then(|| topic(&question.content, &message.content))
            .flatten();
        transcript.store(repository).await?;
        if let Some(topic) = &unmatched_topic {
            let asked = Some(question.content.as_str()).filter(|text| !text.is_empty());
            let draft = CourseRequestDraft {
                topic: topic.clone(),
                source: RequestSource::Agent,
                subject: None,
                source_question_text: asked.map(str::to_owned),
                course_id: None,
                lesson_id: None,
            };
            let request = CourseRequest::new(routing.user_id, draft, Utc::now());
            routing.demand.record(&request).await?;
        }
        Ok(AgentAnswer {
            message,
            courses,
            unmatched_topic,
            proposal: self.tools.into_proposal(),
        })
    }
}

fn topic(question: &str, answer: &str) -> Option<String> {
    let text = if question.is_empty() {
        answer
    } else {
        question
    };
    let topic = head(text.trim(), MAX_TOPIC_CHARS);
    (!topic.is_empty()).then(|| topic.to_owned())
}

fn routing_query(question: &str, answer: &str) -> String {
    let parts = [question.trim(), head(answer.trim(), ANSWER_QUERY_CHARS)];
    let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" ").trim().to_owned()
}
