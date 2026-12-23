//! One user message and everything it takes to answer it: the model may ask for tools several
//! times before its final answer.

use std::sync::Arc;

use async_stream::try_stream;
use cyberdyne_domain::ai_chat::attachments::AttachmentRef;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ToolSchema};
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository};
use cyberdyne_domain::auth_identity::UserProfile;
use cyberdyne_domain::text::lenient_uuid;
use futures_core::Stream;
use futures_util::StreamExt;
use uuid::Uuid;

use super::attachments::Ingestor;
use super::tooling::Toolset;
use super::tools::TutorTools;
use super::{TUTOR_PROMPT, TUTOR_TOOLS, prompt};

const MAX_TOOL_ROUNDS: usize = 4;

/// An assistant, set up for one caller.
pub struct Assistant<T> {
    pub repository: Arc<dyn ChatRepository>,
    pub model: Arc<dyn ChatModel>,
    pub ingestor: Ingestor,
    pub user: Option<UserProfile>,
    pub tools: T,
}

impl<T> Assistant<T> {
    pub fn with_tools<U>(self, tools: U) -> Assistant<U> {
        Assistant {
            repository: self.repository,
            model: self.model,
            ingestor: self.ingestor,
            user: self.user,
            tools,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Question {
    /// `None` for anonymous visitors.
    pub asked_by: Option<Uuid>,
    pub session_id: Uuid,
    pub content: String,
    /// The Python workspace the user uploaded files to.
    pub interpreter_session_id: Option<String>,
    /// Upload ids, or names of files in that workspace.
    pub attachments: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TurnEvent {
    /// A tool is about to run.
    Status(String),
    /// More text of the answer.
    Delta(String),
    /// The turn ended with this message.
    Done(Box<ChatMessage>),
}

/// The messages of a session, with those of this turn not yet stored.
pub(crate) struct Transcript {
    session_id: Uuid,
    messages: Vec<ChatMessage>,
    stored: usize,
}

impl Transcript {
    pub(crate) async fn open(
        repository: &dyn ChatRepository,
        question: &Question,
        attachments: Vec<AttachmentRef>,
    ) -> Result<Self, ChatError> {
        let session_id = question.session_id;
        let messages = repository.list_messages(session_id, None, None).await?;
        let mut transcript = Self {
            session_id,
            stored: messages.len(),
            messages,
        };
        transcript.push(ChatMessage::user(
            session_id,
            &question.content,
            attachments,
        ));
        Ok(transcript)
    }

    fn push(&mut self, message: ChatMessage) {
        let message = message.placed_after(self.messages.last());
        self.messages.push(message);
    }

    pub(crate) async fn store(&mut self, repository: &dyn ChatRepository) -> Result<(), ChatError> {
        repository.append(&self.messages[self.stored..]).await?;
        self.stored = self.messages.len();
        Ok(())
    }

    pub(crate) fn last(&self) -> Option<&ChatMessage> {
        self.messages.last()
    }

    /// The newest message; a transcript is never empty.
    pub(crate) fn into_last(mut self) -> Option<ChatMessage> {
        self.messages.pop()
    }
}

/// Asks the model, and runs the tools it wants, until it answers or the rounds run out.
/// Nothing is stored.
pub(crate) async fn converse(
    model: &dyn ChatModel,
    tools: &mut dyn Toolset,
    schemas: &[ToolSchema],
    system_prompt: &str,
    transcript: &mut Transcript,
) -> Result<(), ChatError> {
    for _ in 0..MAX_TOOL_ROUNDS {
        let request = LlmRequest {
            system_prompt,
            messages: &transcript.messages,
            tools: schemas,
        };
        let response = model.complete(request).await?;
        let calls = response.tool_calls.clone();
        transcript.push(ChatMessage::assistant(transcript.session_id, response));
        if calls.is_empty() {
            return Ok(());
        }
        for call in &calls {
            let result = tools.run(call).await;
            transcript.push(ChatMessage::tool(transcript.session_id, &call.id, result));
        }
    }
    Ok(())
}

/// Splits attachments into uploads and names of workspace files.
pub(crate) fn split_attachments(attachments: &[String]) -> (Vec<Uuid>, Vec<&str>) {
    let mut uploads = Vec::new();
    let mut filenames = Vec::new();
    for attachment in attachments {
        match lenient_uuid(attachment) {
            Some(id) => uploads.push(id),
            None => filenames.push(attachment.as_str()),
        }
    }
    (uploads, filenames)
}

impl Assistant<TutorTools> {
    /// The instructions for this turn, and the attachments to keep on the message.
    async fn prepare(
        &mut self,
        question: &Question,
    ) -> Result<(String, Vec<AttachmentRef>), ChatError> {
        let session = self.repository.get_session(question.session_id).await?;
        session.ensure_opens_for(question.asked_by)?;
        let (uploads, filenames) = split_attachments(&question.attachments);
        let files = self.ingestor.ingest(&uploads).await?;
        if let Some(session) = &question.interpreter_session_id {
            self.tools.use_python_session(session);
        }
        let system_prompt = [
            TUTOR_PROMPT,
            &prompt::user_context(self.user.as_ref()),
            &prompt::workspace_files(&filenames),
            &prompt::uploaded_files(&files),
        ]
        .concat();
        let references = files.into_iter().map(|file| file.reference).collect();
        Ok((system_prompt, references))
    }

    /// Runs a whole turn. Its messages are stored together at the end, so a failed turn leaves
    /// no trace.
    pub async fn answer(mut self, question: Question) -> Result<ChatMessage, ChatError> {
        let (system_prompt, references) = self.prepare(&question).await?;
        let repository = self.repository.as_ref();
        let mut transcript = Transcript::open(repository, &question, references).await?;
        converse(
            self.model.as_ref(),
            &mut self.tools,
            &TUTOR_TOOLS,
            &system_prompt,
            &mut transcript,
        )
        .await?;
        transcript.store(repository).await?;
        transcript
            .into_last()
            .ok_or(ChatError::SessionNotFound(question.session_id))
    }

    /// Like [`Self::answer`], telling what happens as it happens. Messages are stored as they
    /// come, so an interrupted turn keeps what was finished. Dropping the stream stops the
    /// model.
    pub fn stream(
        mut self,
        question: Question,
    ) -> impl Stream<Item = Result<TurnEvent, ChatError>> + Send {
        try_stream! {
            let (system_prompt, references) = self.prepare(&question).await?;
            let repository = self.repository.clone();
            let repository = repository.as_ref();
            let mut transcript = Transcript::open(repository, &question, references).await?;
            transcript.store(repository).await?;

            for _ in 0..MAX_TOOL_ROUNDS {
                let mut answer = LlmResponse::default();
                {
                    let mut chunks = self.model.stream(LlmRequest {
                        system_prompt: &system_prompt,
                        messages: &transcript.messages,
                        tools: &TUTOR_TOOLS,
                    });
                    while let Some(chunk) = chunks.next().await {
                        match chunk? {
                            LlmChunk::Delta(text) => yield TurnEvent::Delta(text),
                            LlmChunk::Complete(response) => answer = response,
                        }
                    }
                }
                let calls = answer.tool_calls.clone();
                transcript.push(ChatMessage::assistant(question.session_id, answer));
                transcript.store(repository).await?;
                if calls.is_empty() {
                    break;
                }
                for call in &calls {
                    yield TurnEvent::Status(call.name.clone());
                    let result = self.tools.run(call).await;
                    transcript.push(ChatMessage::tool(question.session_id, &call.id, result));
                    transcript.store(repository).await?;
                }
            }
            if let Some(message) = transcript.into_last() {
                yield TurnEvent::Done(Box::new(message));
            }
        }
    }
}
