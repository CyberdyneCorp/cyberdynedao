//! What the chat routes share: assistants set up for one caller, and the shape of messages.

use std::sync::Arc;

use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::attachments::StoredUploads;
use cyberdyne_adapters::persistence::chat::PgChatRepository;
use cyberdyne_adapters::persistence::recommendations::PgSituationReader;
use cyberdyne_adapters::persistence::toolbox::{PgCatalog, PgHandoffDesk, PgLearnerRecords};
use cyberdyne_application::agent_chat::{AgentServices, AgentTools};
use cyberdyne_application::ai_chat::attachments::Ingestor;
use cyberdyne_application::ai_chat::history::{HistoryPage, history};
use cyberdyne_application::ai_chat::tools::{Treasury, TutorServices, TutorTools};
use cyberdyne_application::ai_chat::turn::Assistant;
use cyberdyne_application::sources::Sources;
use cyberdyne_domain::ai_chat::llm::ProviderError;
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository, ChatSession};
use cyberdyne_domain::auth_identity::{Principal, UserPrincipal};
use cyberdyne_domain::quota::QuotaMeter;
use sentry::{Hub, SentryFutureExt};
use serde::{Deserialize, Serialize};
use tracing::Instrument;
use uuid::Uuid;

use crate::auth::extract_token;
use crate::quota::metered;
use crate::{ApiError, AppState, wire};

#[derive(Deserialize)]
pub struct BySession {
    pub session_id: Uuid,
}

#[derive(Deserialize)]
pub struct Paging {
    limit: Option<i64>,
    before: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    session_id: Uuid,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolCallView {
    id: String,
    name: String,
    arguments_json: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttachmentView {
    id: Uuid,
    filename: String,
    content_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    id: Uuid,
    session_id: Uuid,
    role: String,
    content: String,
    tool_calls: Vec<ToolCallView>,
    attachments: Vec<AttachmentView>,
    tool_call_id: Option<String>,
    tokens_in: i64,
    tokens_out: i64,
    model: Option<String>,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryResponse {
    session_id: Uuid,
    messages: Vec<MessageResponse>,
    next_cursor: Option<String>,
}

impl From<ChatMessage> for MessageResponse {
    fn from(message: ChatMessage) -> Self {
        let calls = message.tool_calls.into_iter().map(|call| ToolCallView {
            id: call.id,
            name: call.name,
            arguments_json: call.arguments_json,
        });
        let attachments = message.attachments.into_iter().map(|file| AttachmentView {
            id: file.id,
            filename: file.filename,
            content_type: file.content_type,
        });
        Self {
            id: message.id,
            session_id: message.session_id,
            role: message.role.to_string(),
            content: message.content,
            tool_calls: calls.collect(),
            attachments: attachments.collect(),
            tool_call_id: message.tool_call_id,
            tokens_in: message.tokens_in,
            tokens_out: message.tokens_out,
            model: message.model,
            created_at: message.created_at,
        }
    }
}

/// What callers are told when a model fails; the real reason is only logged.
pub const UNAVAILABLE: &str = "The assistant is unavailable right now. Please try again later.";

impl From<ChatError> for ApiError {
    fn from(error: ChatError) -> Self {
        let detail = error.to_string();
        match error {
            ChatError::SessionNotFound(_) => Self::not_found(detail),
            ChatError::Provider(ProviderError::Failed(_)) => {
                tracing::error!(cause = detail, "the model failed");
                Self::new(axum::http::StatusCode::BAD_GATEWAY, UNAVAILABLE)
            }
            ChatError::Provider(ProviderError::Unreadable(_))
            | ChatError::Extraction(_)
            | ChatError::Storage(_) => Self::Internal(detail),
        }
    }
}

/// Only people have records and workspaces.
pub fn require_user(principal: Principal) -> Result<UserPrincipal, ApiError> {
    match principal {
        Principal::User(user) => Ok(user),
        Principal::Service(_) => Err(ApiError::forbidden("user token required")),
    }
}

/// Meters `work`, which goes on even if the caller hangs up: what was counted is also done.
pub async fn metered_to_the_end<T: IntoResponse + Send + Sync + 'static>(
    state: AppState,
    user: Option<UserPrincipal>,
    meter: QuotaMeter,
    work: impl Future<Output = Result<T, ApiError>> + Send + 'static,
) -> Result<Response, ApiError> {
    let work = async move { metered(&state, user.as_ref(), meter, work).await };
    // A task starts without what ties its errors and logs to the request.
    let work = work.bind_hub(Hub::current()).in_current_span();
    let finished = tokio::spawn(work).await;
    finished.map_err(|error| ApiError::Internal(error.to_string()))?
}

pub async fn open_session(
    state: &AppState,
    user_id: Option<Uuid>,
) -> Result<SessionResponse, ApiError> {
    let session = ChatSession::new(user_id, Utc::now());
    let repository = PgChatRepository(state.pool.clone());
    repository.save_session(&session).await?;
    Ok(SessionResponse {
        session_id: session.id,
        created_at: session.created_at,
    })
}

pub async fn read_history(
    state: &AppState,
    session_id: Uuid,
    caller: Option<Uuid>,
    paging: Paging,
) -> Result<HistoryResponse, ApiError> {
    let repository = PgChatRepository(state.pool.clone());
    let before = paging.before.as_deref();
    let page = history(&repository, session_id, caller, paging.limit, before).await?;
    let HistoryPage {
        messages,
        next_cursor,
    } = page;
    Ok(HistoryResponse {
        session_id,
        messages: messages.into_iter().map(Into::into).collect(),
        next_cursor,
    })
}

fn sources(state: &AppState) -> Sources {
    Sources {
        web_search: state.web_search.clone(),
        youtube: state.youtube.clone(),
    }
}

/// An assistant without its tools. The profile makes answers personal, but none is needed.
async fn assistant(
    state: &AppState,
    user: Option<&UserPrincipal>,
    bearer: Option<&str>,
) -> Assistant<()> {
    let profile = match (user, bearer) {
        (Some(_), Some(token)) => state.profiles.get_profile(token).await,
        _ => None,
    };
    Assistant {
        repository: Arc::new(PgChatRepository(state.pool.clone())),
        model: state.chat_model.clone(),
        ingestor: Ingestor {
            files: Arc::new(StoredUploads {
                pool: state.pool.clone(),
                storage: state.storage.clone(),
            }),
            extractor: state.text_extractor.clone(),
            vision: state.vision_model.clone(),
        },
        user: profile,
        tools: (),
    }
}

/// The public tutor, talking in `session_id`.
pub async fn tutor(
    state: &AppState,
    session_id: Uuid,
    user: Option<&UserPrincipal>,
    headers: &HeaderMap,
) -> Assistant<TutorTools> {
    let bearer = extract_token(headers);
    let assistant = assistant(state, user, bearer.as_deref()).await;
    let services = TutorServices {
        catalog: Arc::new(PgCatalog(state.pool.clone())),
        learner: Arc::new(PgLearnerRecords(state.pool.clone())),
        handoffs: Arc::new(PgHandoffDesk {
            pool: state.pool.clone(),
            notifier: state.ask_notifier.clone(),
        }),
        treasury: Treasury {
            chain: state.chain.clone(),
            address: state.settings.dao_treasury_address.clone(),
            holders: state.settings.dao_holders_count,
        },
        access: state.access.clone(),
        matlab: state.matlab.clone(),
        python: state.python.clone(),
        meetings: state.meetings.clone(),
        documents: state.document_renderer.clone(),
        sources: sources(state),
    };
    let tools = TutorTools::new(services, session_id, assistant.user.clone(), bearer);
    assistant.with_tools(tools)
}

/// The answer agent of a signed-in learner.
pub async fn agent(
    state: &AppState,
    user: &UserPrincipal,
    headers: &HeaderMap,
) -> Assistant<AgentTools> {
    let bearer = extract_token(headers);
    let services = AgentServices {
        learner: Arc::new(PgLearnerRecords(state.pool.clone())),
        situations: Arc::new(PgSituationReader(state.pool.clone())),
        model: state.chat_model.clone(),
        recommendations: state.recommendations.clone(),
        sources: sources(state),
    };
    assistant(state, Some(user), bearer.as_deref())
        .await
        .with_tools(AgentTools::new(services, user.user_id))
}
