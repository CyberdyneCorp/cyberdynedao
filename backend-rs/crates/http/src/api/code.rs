//! Running the code of an interactive lesson, as the signed-in learner.

use axum::extract::{FromRequest, Request, State};
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use cyberdyne_application::code::{self as use_cases, Language, LessonCode};
use cyberdyne_domain::auth_identity::Principal;
use cyberdyne_domain::code_execution::CodeRun;
use cyberdyne_domain::quota::QuotaMeter;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::assistants::{metered_to_the_end, require_user};
use crate::auth::{Authenticated, OptionalUser, extract_token};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/lessons/{lesson_id}/code/run", post(run))
}

#[derive(Deserialize)]
struct ByLesson {
    lesson_id: Uuid,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum LanguageName {
    #[default]
    Matlab,
    Python,
}

#[derive(Deserialize)]
struct RunRequest {
    source: String,
    #[serde(default)]
    language: LanguageName,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VariableView {
    name: String,
    r#type: String,
    repr: String,
    size_bytes: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RichOutputView {
    mime_type: String,
    artifact: Option<String>,
    text: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RunResponse {
    ok: bool,
    stdout: String,
    stderr: String,
    artifacts: Vec<String>,
    session_id: String,
    timed_out: bool,
    variables: Vec<VariableView>,
    rich_outputs: Vec<RichOutputView>,
}

impl From<CodeRun> for RunResponse {
    fn from(run: CodeRun) -> Self {
        let variables = run.variables.into_iter().map(|variable| VariableView {
            name: variable.name,
            r#type: variable.kind,
            repr: variable.repr,
            size_bytes: variable.size_bytes,
        });
        let rich_outputs = run.rich_outputs.into_iter().map(|output| RichOutputView {
            mime_type: output.mime_type,
            artifact: output.artifact,
            text: output.text,
        });
        Self {
            ok: run.ok,
            stdout: run.stdout,
            stderr: run.stderr,
            artifacts: run.artifacts,
            session_id: run.session_id,
            timed_out: run.timed_out,
            variables: variables.collect(),
            rich_outputs: rich_outputs.collect(),
        }
    }
}

async fn run(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
    OptionalUser(user): OptionalUser,
    request: Request,
) -> Result<Response, ApiError> {
    let run = execute(state.clone(), principal, request);
    metered_to_the_end(state, user, QuotaMeter::CodeRuns, run).await
}

async fn execute(
    state: AppState,
    principal: Principal,
    request: Request,
) -> Result<Json<RunResponse>, ApiError> {
    let bearer = extract_token(request.headers());
    let input: Input<ByLesson, Nothing, RunRequest> = Input::from_request(request, &state).await?;
    let user = require_user(principal)?;
    let code = LessonCode {
        lesson_id: input.path.lesson_id,
        user_id: user.user_id,
        source: &input.body.source,
        language: match input.body.language {
            LanguageName::Matlab => Language::Matlab,
            LanguageName::Python => Language::Python,
        },
        bearer: bearer.as_deref(),
    };
    let run = use_cases::run(state.matlab.as_ref(), state.python.as_ref(), code)
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    Ok(Json(run.into()))
}
