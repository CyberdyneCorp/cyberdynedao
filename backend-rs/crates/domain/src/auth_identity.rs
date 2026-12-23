//! Authenticated callers: people (`UserPrincipal`) and services (`ServicePrincipal`).

use std::collections::BTreeSet;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use uuid::Uuid;

/// The admin flag's name has drifted across CyberdyneAuth versions, so any of these counts.
const ADMIN_FLAG_KEYS: [&str; 3] = ["is_superuser", "is_admin", "is_staff"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPrincipal {
    pub user_id: Uuid,
    pub username: Option<String>,
    pub scopes: BTreeSet<String>,
    pub audience: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub is_admin: bool,
    pub entitlements: BTreeSet<String>,
}

impl UserPrincipal {
    pub fn is_pro(&self) -> bool {
        has_pro_entitlement(&self.entitlements)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServicePrincipal {
    pub client_id: String,
    pub scopes: BTreeSet<String>,
    pub audience: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    User(UserPrincipal),
    Service(ServicePrincipal),
}

/// The richer record behind `/users/me`, fetched only when a route needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    pub user_id: Uuid,
    pub email: Option<String>,
    pub wallet_address: Option<String>,
    pub organization_id: Option<String>,
    pub is_email_verified: bool,
    pub is_admin: bool,
}

impl UserProfile {
    pub fn display_name(&self) -> Option<String> {
        if let Some(email) = self.email.as_deref().filter(|e| !e.is_empty()) {
            return email.split('@').next().map(str::to_owned);
        }
        let wallet: Vec<char> = self.wallet_address.as_deref()?.chars().collect();
        if wallet.is_empty() {
            return None;
        }
        let head: String = wallet.iter().take(6).collect();
        let tail: String = wallet[wallet.len().saturating_sub(4)..].iter().collect();
        Some(format!("{head}…{tail}"))
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum AuthError {
    /// Missing, malformed, expired or untrusted token.
    #[error("{0}")]
    InvalidToken(String),
    /// CyberdyneAuth cannot be reached and no usable key is cached.
    #[error("{0}")]
    Unavailable(String),
}

#[async_trait]
pub trait AuthPort: Send + Sync {
    async fn introspect(&self, token: &str) -> Result<Principal, AuthError>;
}

/// Best-effort lookup: every failure is `None`, never an error.
#[async_trait]
pub trait UserProfilePort: Send + Sync {
    async fn get_profile(&self, token: &str) -> Option<UserProfile>;
}

/// Bare `pro`, or any `pro:<plan>` variant.
pub fn has_pro_entitlement(entitlements: &BTreeSet<String>) -> bool {
    entitlements
        .iter()
        .any(|e| e == "pro" || e.starts_with("pro:"))
}

pub fn profile_from_users_me(payload: &Value) -> Option<UserProfile> {
    let payload = payload.as_object()?;
    Some(UserProfile {
        user_id: Uuid::parse_str(payload.get("id")?.as_str()?).ok()?,
        email: string_field(payload, "email"),
        wallet_address: string_field(payload, "wallet_address"),
        organization_id: string_field(payload, "organization_id"),
        is_email_verified: payload.get("is_email_verified").is_some_and(truthy),
        is_admin: admin_flag(payload),
    })
}

/// Maps already verified access-token claims to a principal.
pub fn principal_from_access_token(claims: &Map<String, Value>) -> Option<Principal> {
    let expires_at = DateTime::from_timestamp(claims.get("exp")?.as_i64()?, 0)?;
    let scopes = string_set(claims.get("scope"));
    let audience = string_field(claims, "aud");
    let username = first_truthy(claims, &["username", "preferred_username", "email"]);

    if is_service_token(claims, username.is_some()) {
        let client_id = first_truthy(claims, &["client_id", "azp"])
            .and_then(Value::as_str)
            .or_else(|| claims.get("sub").and_then(Value::as_str))
            .filter(|id| !id.is_empty())?;
        return Some(Principal::Service(ServicePrincipal {
            client_id: client_id.to_owned(),
            scopes,
            audience,
            expires_at,
        }));
    }

    Some(Principal::User(UserPrincipal {
        user_id: Uuid::parse_str(claims.get("sub")?.as_str()?).ok()?,
        username: username.and_then(Value::as_str).map(str::to_owned),
        scopes,
        audience,
        expires_at,
        is_admin: admin_flag(claims),
        entitlements: string_set(claims.get("entitlements")),
    }))
}

/// A client identity with no human handle and no user UUID, or an explicit machine type.
fn is_service_token(claims: &Map<String, Value>, has_username: bool) -> bool {
    let token_type = first_truthy(claims, &["type", "token_type"]).and_then(Value::as_str);
    if matches!(token_type, Some("service" | "client")) {
        return true;
    }
    let subject_is_user = claims
        .get("sub")
        .and_then(Value::as_str)
        .is_some_and(|sub| Uuid::parse_str(sub).is_ok());
    first_truthy(claims, &["client_id", "azp"]).is_some() && !has_username && !subject_is_user
}

fn admin_flag(payload: &Map<String, Value>) -> bool {
    ADMIN_FLAG_KEYS
        .iter()
        .any(|key| payload.get(*key).is_some_and(truthy))
}

fn string_field(payload: &Map<String, Value>, key: &str) -> Option<String> {
    payload.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn first_truthy<'a>(payload: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|key| payload.get(*key))
        .find(|value| truthy(value))
}

/// A claim that is either a space-delimited string or an array of strings.
fn string_set(raw: Option<&Value>) -> BTreeSet<String> {
    match raw {
        Some(Value::String(text)) => text.split_whitespace().map(str::to_owned).collect(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => BTreeSet::new(),
    }
}

/// The upstream payload is loosely typed, so flags follow truthiness rather than strict booleans.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
    }
}
