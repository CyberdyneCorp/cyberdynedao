//! Resolves the caller of every request, and the guards routes use to require one.
//!
//! Resolving does not enforce: an invalid token is treated like no token, so public reads keep
//! working when a stale token rides along. Only an unreachable auth server fails the request.

use axum::extract::{FromRequestParts, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;
use cyberdyne_domain::auth_identity::{AuthError, Principal, UserPrincipal};
use serde_json::json;

use crate::{ApiError, AppState};

pub const EDITOR_SCOPE: &str = "editor";

/// The bearer header wins over the `access_token` cookie, even when it is empty.
pub fn extract_token(headers: &HeaderMap) -> Option<String> {
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    if let Some(token) = authorization.and_then(|value| value.strip_prefix("Bearer ")) {
        return Some(token.trim().to_owned()).filter(|token| !token.is_empty());
    }
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().strip_prefix("access_token="))
        .next_back()
        .map(|token| token.trim_matches('"').to_owned())
        .filter(|token| !token.is_empty())
}

pub async fn resolve_principal(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if let Some(token) = extract_token(request.headers()) {
        match state.auth.introspect(&token).await {
            Ok(principal) => {
                request.extensions_mut().insert(principal);
            }
            Err(AuthError::InvalidToken(reason)) => {
                tracing::debug!(reason, "ignoring invalid token, proceeding anonymously");
            }
            Err(AuthError::Unavailable(reason)) => {
                tracing::warn!(reason, "auth upstream unavailable");
                return Err(ApiError::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "auth service unavailable",
                ));
            }
        }
    }
    Ok(next.run(request).await)
}

/// Requires any authenticated caller.
pub struct Authenticated(pub Principal);

/// The signed-in user, or `None` for anonymous callers and services.
pub struct OptionalUser(pub Option<UserPrincipal>);

/// Requires a person who may author content: the `editor` scope or an admin flag, from the
/// token or, failing that, from the user's profile.
pub struct Editor(pub UserPrincipal);

impl Authenticated {
    /// The person calling. Services are refused.
    pub fn into_user(self) -> Result<UserPrincipal, ApiError> {
        match self.0 {
            Principal::User(user) => Ok(user),
            Principal::Service(_) => Err(ApiError::forbidden("user token required")),
        }
    }
}

/// Requires a signed-in person: services have nothing of their own.
pub struct Person(pub UserPrincipal);

/// Requires a person with the paid plan, which certificates are part of.
pub struct Pro(pub UserPrincipal);

/// Whether the token itself lets its holder author content, and so see drafts.
pub fn may_author(user: &UserPrincipal) -> bool {
    user.scopes.contains(EDITOR_SCOPE) || user.is_admin
}

impl<S: Send + Sync> FromRequestParts<S> for Authenticated {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        parts
            .extensions
            .get()
            .cloned()
            .map(Self)
            .ok_or_else(ApiError::unauthenticated)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for OptionalUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        Ok(Self(match parts.extensions.get() {
            Some(Principal::User(user)) => Some(user.clone()),
            _ => None,
        }))
    }
}

impl FromRequestParts<AppState> for Editor {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let Authenticated(principal) = Authenticated::from_request_parts(parts, state).await?;
        let Principal::User(user) = principal else {
            return Err(ApiError::forbidden(
                "user token required (service tokens cannot edit asks)",
            ));
        };
        if may_author(&user) {
            return Ok(Self(user));
        }
        if let Some(token) = extract_token(&parts.headers) {
            let profile = state.profiles.get_profile(&token).await;
            if profile.is_some_and(|profile| profile.is_admin) {
                return Ok(Self(user));
            }
        }
        Err(ApiError::forbidden("editor scope or admin required"))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Person {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Authenticated::from_request_parts(parts, state).await?.0 {
            Principal::User(user) => Ok(Self(user)),
            Principal::Service(_) => Err(ApiError::forbidden("user token required")),
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Pro {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let Person(user) = Person::from_request_parts(parts, state).await?;
        if user.is_pro() {
            return Ok(Self(user));
        }
        let detail = json!({ "code": "pro_required", "feature": "certificate" });
        Err(ApiError::new(StatusCode::PAYMENT_REQUIRED, detail))
    }
}
