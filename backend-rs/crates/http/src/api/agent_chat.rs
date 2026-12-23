//! Conversations of signed-in learners with the answer agent.

use axum::extract::{FromRequest, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use cyberdyne_adapters::persistence::toolbox::PgDemandRegistry;
use cyberdyne_application::agent_chat::{AgentAnswer, NotebookProposal, Routing};
use cyberdyne_application::ai_chat::turn::Question;
use cyberdyne_domain::auth_identity::Principal;
use cyberdyne_domain::notebook::NoteKind;
use cyberdyne_domain::quota::QuotaMeter;
use serde::{Deserialize, Serialize};

use super::assistants::{
    BySession, HistoryResponse, MessageResponse, Paging, SessionResponse, agent,
    metered_to_the_end, open_session, read_history, require_user,
};
use super::course_finder::CourseMatchView;
use crate::auth::{Authenticated, OptionalUser};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/agent/sessions", post(start))
        .route("/api/v1/agent/sessions/{session_id}", get(read))
        .route("/api/v1/agent/sessions/{session_id}/messages", post(send))
}

#[derive(Deserialize)]
struct SendRequest {
    content: String,
    #[serde(default)]
    attachments: Vec<String>,
}

#[derive(Serialize)]
struct UnmatchedTopicView {
    topic: String,
    /// Never known: the agent does not classify questions.
    subject: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NotebookActionView {
    op: &'static str,
    body: String,
    title: Option<String>,
    r#type: Option<NoteKind>,
    target_note_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnResponse {
    message: MessageResponse,
    course_refs: Vec<CourseMatchView>,
    unmatched_topic: Option<UnmatchedTopicView>,
    notebook_action: Option<NotebookActionView>,
}

impl From<NotebookProposal> for NotebookActionView {
    fn from(proposal: NotebookProposal) -> Self {
        Self {
            op: proposal.operation,
            body: proposal.body,
            title: proposal.title,
            r#type: proposal.note_type,
            target_note_id: proposal.target_note_id,
        }
    }
}

impl From<AgentAnswer> for TurnResponse {
    fn from(answer: AgentAnswer) -> Self {
        Self {
            message: answer.message.into(),
            course_refs: answer.courses.into_iter().map(Into::into).collect(),
            unmatched_topic: answer.unmatched_topic.map(|topic| UnmatchedTopicView {
                topic,
                subject: None,
            }),
            notebook_action: answer.proposal.map(Into::into),
        }
    }
}

async fn start(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
) -> Result<(StatusCode, Json<SessionResponse>), ApiError> {
    let user = require_user(principal)?;
    let session = open_session(&state, Some(user.user_id)).await?;
    Ok((StatusCode::CREATED, Json(session)))
}

async fn read(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
    input: Input<BySession, Paging>,
) -> Result<Json<HistoryResponse>, ApiError> {
    let user = require_user(principal)?;
    let caller = Some(user.user_id);
    let page = read_history(&state, input.path.session_id, caller, input.query).await?;
    Ok(Json(page))
}

async fn send(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
    OptionalUser(user): OptionalUser,
    request: Request,
) -> Result<Response, ApiError> {
    let turn = answer(state.clone(), principal, request);
    metered_to_the_end(state, user, QuotaMeter::TutorMessages, turn).await
}

async fn answer(
    state: AppState,
    principal: Principal,
    request: Request,
) -> Result<Json<TurnResponse>, ApiError> {
    let headers = request.headers().clone();
    let input: Input<BySession, Nothing, SendRequest> =
        Input::from_request(request, &state).await?;
    let user = require_user(principal)?;
    let question = Question {
        asked_by: Some(user.user_id),
        session_id: input.path.session_id,
        content: input.body.content,
        interpreter_session_id: None,
        attachments: input.body.attachments,
    };
    let demand = PgDemandRegistry(state.pool.clone());
    let routing = Routing {
        index: &state.catalog_index,
        demand: &demand,
        user_id: user.user_id,
    };
    let assistant = agent(&state, &user, &headers).await;
    let answer = assistant.answer(question, routing).await?;
    Ok(Json(answer.into()))
}
