//! Conversations with the public tutor, answered at once or as a stream of events.

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use async_stream::stream;
use axum::body::Body;
use axum::extract::{FromRequest, Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use cyberdyne_application::ai_chat::turn::{Question, TurnEvent};
use cyberdyne_domain::ai_chat::ChatError;
use cyberdyne_domain::auth_identity::UserPrincipal;
use cyberdyne_domain::python_json;
use cyberdyne_domain::quota::QuotaMeter;
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};

use super::assistants::{
    BySession, HistoryResponse, MessageResponse, Paging, SessionResponse, UNAVAILABLE,
    metered_to_the_end, open_session, read_history, tutor,
};
use crate::auth::OptionalUser;
use crate::input::{Input, Nothing};
use crate::quota::charge;
use crate::rate_limit::{ClientAddress, RateLimiter};
use crate::{ApiError, AppState};

const TURNS_PER_MINUTE: usize = 20;

pub fn routes() -> Router<AppState> {
    // Both ways to send a message share one limit.
    let limiter = RateLimiter::new(
        TURNS_PER_MINUTE,
        Duration::from_secs(60),
        "too many chat messages; slow down",
    );
    Router::new()
        .route("/api/v1/chat/sessions", post(start))
        .route("/api/v1/chat/sessions/{session_id}", get(read))
        .route("/api/v1/chat/sessions/{session_id}/messages", post(send))
        .route(
            "/api/v1/chat/sessions/{session_id}/messages/stream",
            post(send_streaming),
        )
        .layer(Extension(Arc::new(limiter)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SendRequest {
    content: String,
    interpreter_session_id: Option<String>,
    #[serde(default)]
    attachments: Vec<String>,
}

type SendInput = Input<BySession, Nothing, SendRequest>;

fn question(input: SendInput, asked_by: Option<&UserPrincipal>) -> Question {
    Question {
        asked_by: asked_by.map(|user| user.user_id),
        session_id: input.path.session_id,
        content: input.body.content,
        interpreter_session_id: input.body.interpreter_session_id,
        attachments: input.body.attachments,
    }
}

async fn start(
    State(state): State<AppState>,
    OptionalUser(user): OptionalUser,
) -> Result<(StatusCode, Json<SessionResponse>), ApiError> {
    let session = open_session(&state, user.map(|user| user.user_id)).await?;
    Ok((StatusCode::CREATED, Json(session)))
}

async fn read(
    State(state): State<AppState>,
    OptionalUser(user): OptionalUser,
    input: Input<BySession, Paging>,
) -> Result<Json<HistoryResponse>, ApiError> {
    let caller = user.map(|user| user.user_id);
    let page = read_history(&state, input.path.session_id, caller, input.query).await?;
    Ok(Json(page))
}

async fn send(
    State(state): State<AppState>,
    Extension(limiter): Extension<Arc<RateLimiter>>,
    ClientAddress(address): ClientAddress,
    OptionalUser(user): OptionalUser,
    request: Request,
) -> Result<Response, ApiError> {
    limiter.check(address.as_deref())?;
    let (service, caller) = (state.clone(), user.clone());
    let turn = async move {
        let headers = request.headers().clone();
        let question = question(
            SendInput::from_request(request, &state).await?,
            user.as_ref(),
        );
        let assistant = tutor(&state, question.session_id, user.as_ref(), &headers).await;
        let message = assistant.answer(question).await?;
        Ok(Json(MessageResponse::from(message)))
    };
    metered_to_the_end(service, caller, QuotaMeter::TutorMessages, turn).await
}

/// The turn belongs to the response body: when the client goes away, the body is dropped, and
/// the model with it. The use stays counted, whatever happens once the stream has begun.
async fn send_streaming(
    State(state): State<AppState>,
    Extension(limiter): Extension<Arc<RateLimiter>>,
    ClientAddress(address): ClientAddress,
    OptionalUser(user): OptionalUser,
    request: Request,
) -> Result<Response, ApiError> {
    limiter.check(address.as_deref())?;
    let charge = charge(&state, user.as_ref(), QuotaMeter::TutorMessages).await?;
    let headers = request.headers().clone();
    let question = match SendInput::from_request(request, &state).await {
        Ok(input) => question(input, user.as_ref()),
        Err(error) => {
            if let Some(charge) = charge {
                charge.give_back().await;
            }
            return Err(error);
        }
    };
    let events = stream! {
        let assistant = tutor(&state, question.session_id, user.as_ref(), &headers).await;
        let mut turn = std::pin::pin!(assistant.stream(question));
        while let Some(event) = turn.next().await {
            let event = event.map_or_else(|error| failure(&error), view);
            yield Ok::<_, Infallible>(format!("data: {}\n\n", python_json::dumps(&event)));
        }
    };
    let headers = [
        (
            header::CONTENT_TYPE.as_str(),
            "text/event-stream; charset=utf-8",
        ),
        (header::CACHE_CONTROL.as_str(), "no-cache"),
        ("x-accel-buffering", "no"),
    ];
    Ok((headers, Body::from_stream(events)).into_response())
}

fn view(event: TurnEvent) -> Value {
    match event {
        TurnEvent::Status(tool) => json!({"type": "status", "tool": tool}),
        TurnEvent::Delta(text) => json!({"type": "delta", "text": text}),
        TurnEvent::Done(message) => {
            json!({"type": "done", "message": MessageResponse::from(*message)})
        }
    }
}

/// The status line is long gone, so failures are events too.
fn failure(error: &ChatError) -> Value {
    use cyberdyne_domain::ai_chat::llm::ProviderError::Failed;
    let detail = match error {
        ChatError::SessionNotFound(_) => error.to_string(),
        ChatError::Provider(Failed(_)) => {
            tracing::error!(%error, "the model failed");
            UNAVAILABLE.to_owned()
        }
        _ => {
            tracing::error!(%error, "a streamed turn failed");
            "internal error".to_owned()
        }
    };
    json!({"type": "error", "detail": detail})
}
