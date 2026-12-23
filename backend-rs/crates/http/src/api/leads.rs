//! Public ask submission, and editor triage.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::leads::PgAskRepository;
use cyberdyne_application::leads::{self as use_cases, AskChanges};
use cyberdyne_domain::leads::{
    Ask, AskChannel, AskDraft, AskError, AskEvent, AskEventKind, AskFilter, AskStatus,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Editor;
use crate::input::{Input, Nothing};
use crate::rate_limit::{ClientAddress, RateLimiter};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    let limiter = RateLimiter::new(
        5,
        Duration::from_secs(60),
        "too many ask submissions; slow down",
    );
    Router::new()
        .route(
            "/api/v1/asks",
            post(create).layer(Extension(Arc::new(limiter))),
        )
        .route("/api/v1/admin/asks", get(list))
        .route("/api/v1/admin/asks/{ask_id}", patch(update))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRequest {
    name: String,
    email: String,
    body: String,
    #[serde(default)]
    channel: AskChannel,
    product_slug: Option<String>,
    source_url: Option<String>,
    captcha_token: String,
}

#[derive(Deserialize)]
struct Search {
    status: Option<AskStatus>,
    channel: Option<String>,
    q: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Deserialize)]
struct ById {
    ask_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateRequest {
    new_status: Option<AskStatus>,
    note: Option<String>,
    new_owner_user_id: Option<Uuid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AskResponse {
    id: Uuid,
    channel: AskChannel,
    name: String,
    email: String,
    body: String,
    product_slug: Option<String>,
    source_url: Option<String>,
    status: AskStatus,
    owner_user_id: Option<Uuid>,
    notes_md: String,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EventResponse {
    id: Uuid,
    kind: AskEventKind,
    by_user_id: Option<Uuid>,
    #[serde(with = "wire::timestamp")]
    at: DateTime<Utc>,
}

#[derive(Serialize)]
struct DetailResponse {
    #[serde(flatten)]
    ask: AskResponse,
    events: Vec<EventResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    items: Vec<AskResponse>,
    total: i64,
    page: i64,
    page_size: i64,
}

impl From<Ask> for AskResponse {
    fn from(ask: Ask) -> Self {
        Self {
            id: ask.id,
            channel: ask.channel,
            name: ask.name,
            email: ask.email,
            body: ask.body,
            product_slug: ask.product_slug,
            source_url: ask.source_url,
            status: ask.status,
            owner_user_id: ask.owner_user_id,
            notes_md: ask.notes_md,
            created_at: ask.created_at,
        }
    }
}

impl From<AskEvent> for EventResponse {
    fn from(event: AskEvent) -> Self {
        Self {
            id: event.id,
            kind: event.kind,
            by_user_id: event.by_user_id,
            at: event.at,
        }
    }
}

impl From<Ask> for DetailResponse {
    fn from(mut ask: Ask) -> Self {
        let events = std::mem::take(&mut ask.events);
        Self {
            events: events.into_iter().map(EventResponse::from).collect(),
            ask: ask.into(),
        }
    }
}

impl From<AskError> for ApiError {
    fn from(error: AskError) -> Self {
        let detail = error.to_string();
        match error {
            AskError::NotFound(_) => Self::not_found(detail),
            AskError::Transition(_) => Self::conflict(detail),
            AskError::Captcha(_) => Self::new(StatusCode::BAD_REQUEST, detail),
            AskError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgAskRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgAskRepository(work))
}

async fn create(
    State(state): State<AppState>,
    Extension(limiter): Extension<Arc<RateLimiter>>,
    ClientAddress(ip): ClientAddress,
    input: Input<Nothing, Nothing, CreateRequest>,
) -> Result<(StatusCode, Json<AskResponse>), ApiError> {
    limiter.check(ip.as_deref())?;
    let body = input.body;
    let draft = AskDraft {
        channel: body.channel,
        name: body.name,
        email: body.email,
        body: body.body,
        product_slug: body.product_slug,
        source_url: body.source_url,
    };
    let (work, repository) = open(&state);
    let captcha = state.captcha.as_ref();
    let token = &body.captcha_token;
    let ask = use_cases::submit(&repository, captcha, token, ip.as_deref(), draft).await?;
    work.commit().await?;

    // In a task of its own, so a client that hangs up does not cancel the email.
    let (notifier, received) = (state.ask_notifier.clone(), ask.clone());
    let notified = tokio::spawn(async move { notifier.ask_received(&received).await });
    if let Err(error) = notified.await {
        tracing::error!(%error, "ask notification crashed");
    }
    Ok((StatusCode::CREATED, Json(ask.into())))
}

async fn list(
    State(state): State<AppState>,
    _: Editor,
    input: Input<Nothing, Search>,
) -> Result<Json<ListResponse>, ApiError> {
    let (page, page_size) = (
        input.query.page.unwrap_or(1),
        input.query.page_size.unwrap_or(50),
    );
    let filter = AskFilter {
        status: input.query.status,
        channel: input.query.channel,
        query: input.query.q,
        page,
        page_size,
    };
    let (asks, total) = use_cases::list(&open(&state).1, filter).await?;
    Ok(Json(ListResponse {
        items: asks.into_iter().map(AskResponse::from).collect(),
        total,
        page,
        page_size,
    }))
}

async fn update(
    State(state): State<AppState>,
    Editor(editor): Editor,
    input: Input<ById, Nothing, UpdateRequest>,
) -> Result<Json<DetailResponse>, ApiError> {
    let changes = AskChanges {
        status: input.body.new_status,
        note: input.body.note,
        owner_user_id: input.body.new_owner_user_id,
    };
    let (work, repository) = open(&state);
    let ask = use_cases::update(&repository, input.path.ask_id, editor.user_id, changes).await?;
    work.commit().await?;
    Ok(Json(ask.into()))
}
