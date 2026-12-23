//! CyberdyneAuth: local token verification against its JWKS, and profile lookups.

use std::collections::HashMap;
use std::sync::Mutex as SyncMutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_domain::auth_identity::{
    AuthError, AuthPort, Principal, UserProfile, UserProfilePort, principal_from_access_token,
    profile_from_users_me,
};
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

/// Values kept for a fixed time, keyed by token hash so raw tokens are never stored.
struct TokenCache<T> {
    ttl: Duration,
    entries: SyncMutex<HashMap<[u8; 32], (T, Instant)>>,
}

impl<T: Clone> TokenCache<T> {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: SyncMutex::default(),
        }
    }

    fn get(&self, token: &str) -> Option<T> {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (value, expires_at) = entries.get(&hash(token))?;
        (*expires_at > Instant::now()).then(|| value.clone())
    }

    fn insert(&self, token: &str, value: T) {
        let now = Instant::now();
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        entries.retain(|_, (_, expires_at)| *expires_at > now);
        entries.insert(hash(token), (value, now + self.ttl));
    }
}

fn hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

pub struct JwksConfig {
    pub base_url: String,
    pub jwks_path: String,
    pub accepted_issuers: Vec<String>,
    pub leeway: Duration,
    /// Least time between fetches caused by an unknown key id.
    pub min_refresh: Duration,
    pub timeout: Duration,
    pub cache_ttl: Duration,
}

#[derive(Default)]
struct KeySet {
    keys: HashMap<String, DecodingKey>,
    refreshed_at: Option<Instant>,
}

/// Verifies RS256 tokens locally. An unknown key id triggers one rate-limited re-fetch, so
/// upstream key rotation heals itself.
pub struct JwksVerifier {
    http: reqwest::Client,
    url: String,
    config: JwksConfig,
    keys: Mutex<KeySet>,
    verified: TokenCache<Principal>,
}

impl JwksVerifier {
    pub fn new(http: reqwest::Client, config: JwksConfig) -> Self {
        let url = format!(
            "{}/{}",
            config.base_url.trim_end_matches('/'),
            config.jwks_path.trim_start_matches('/')
        );
        let verified = TokenCache::new(config.cache_ttl);
        Self {
            http,
            url,
            config,
            keys: Mutex::default(),
            verified,
        }
    }

    /// Fetches the keys before the first request. An unreachable server never blocks startup.
    pub async fn prewarm(&self) {
        let mut keys = self.keys.lock().await;
        if let Err(error) = self.refresh(&mut keys).await {
            tracing::warn!(%error, "JWKS prewarm failed; first request will retry");
        }
    }

    async fn verify(&self, token: &str) -> Result<Principal, AuthError> {
        let header = decode_header(token)
            .map_err(|error| AuthError::InvalidToken(format!("malformed token header: {error}")))?;
        if header.alg != Algorithm::RS256 {
            return Err(AuthError::InvalidToken(format!(
                "unsupported token alg {:?}",
                header.alg
            )));
        }
        let key = self.resolve_key(header.kid.as_deref()).await?;
        let claims = self.decode(token, &key)?;
        principal_from_access_token(&claims).ok_or_else(|| {
            AuthError::InvalidToken("token claims do not identify a principal".to_owned())
        })
    }

    fn decode(&self, token: &str, key: &DecodingKey) -> Result<Map<String, Value>, AuthError> {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.leeway = self.config.leeway.as_secs();
        validation.validate_nbf = true;
        // CyberdyneAuth sets no audience on access tokens.
        validation.validate_aud = false;
        validation.set_required_spec_claims(&["exp"]);
        let claims = decode::<Map<String, Value>>(token, key, &validation)
            .map_err(|error| {
                AuthError::InvalidToken(format!("token verification failed: {error}"))
            })?
            .claims;

        let latest_issue = Utc::now().timestamp() as f64 + self.config.leeway.as_secs_f64();
        if claims
            .get("iat")
            .is_some_and(|iat| iat.as_f64().is_none_or(|at| at > latest_issue))
        {
            return Err(AuthError::InvalidToken("token is not yet valid".to_owned()));
        }
        let issuer = claims.get("iss").and_then(Value::as_str);
        let accepted = &self.config.accepted_issuers;
        if !accepted.is_empty() && !issuer.is_some_and(|iss| accepted.iter().any(|a| a == iss)) {
            return Err(AuthError::InvalidToken(format!(
                "untrusted issuer {issuer:?}"
            )));
        }
        Ok(claims)
    }

    async fn resolve_key(&self, kid: Option<&str>) -> Result<DecodingKey, AuthError> {
        let mut keys = self.keys.lock().await;
        if let Some(key) = keys.find(kid) {
            return Ok(key);
        }
        let unknown = || AuthError::InvalidToken(format!("unknown signing key kid={kid:?}"));
        let refreshed_recently = keys
            .refreshed_at
            .is_some_and(|at| at.elapsed() < self.config.min_refresh);
        if !keys.keys.is_empty() && refreshed_recently {
            return Err(unknown());
        }
        self.refresh(&mut keys).await?;
        keys.find(kid).ok_or_else(unknown)
    }

    /// Replaces the keys. A failed fetch keeps the cached ones and is an error only without any.
    async fn refresh(&self, current: &mut KeySet) -> Result<(), AuthError> {
        match self.fetch().await {
            Ok(keys) => {
                tracing::info!(count = keys.len(), "refreshed JWKS");
                *current = KeySet {
                    keys,
                    refreshed_at: Some(Instant::now()),
                };
                Ok(())
            }
            Err(reason) if current.keys.is_empty() => Err(AuthError::Unavailable(reason)),
            Err(reason) => {
                tracing::warn!(reason, "keeping cached JWKS keys");
                Ok(())
            }
        }
    }

    async fn fetch(&self) -> Result<HashMap<String, DecodingKey>, String> {
        let response = self
            .http
            .get(&self.url)
            .timeout(self.config.timeout)
            .send()
            .await
            .map_err(|error| format!("transport error fetching JWKS: {error}"))?;
        if response.status() != reqwest::StatusCode::OK {
            return Err(format!(
                "JWKS endpoint returned {}",
                response.status().as_u16()
            ));
        }
        let document: Value = response
            .json()
            .await
            .map_err(|error| format!("malformed JWKS document: {error}"))?;
        let keys = document
            .get("keys")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // One key of an unsupported type must not hide the others.
        let usable: Vec<(Option<String>, DecodingKey)> = keys
            .into_iter()
            .filter_map(|raw| serde_json::from_value::<Jwk>(raw).ok())
            .filter_map(|jwk| Some((jwk.common.key_id.clone(), DecodingKey::from_jwk(&jwk).ok()?)))
            .collect();
        if usable.is_empty() {
            return Err("malformed JWKS document: no usable keys".to_owned());
        }
        Ok(usable
            .into_iter()
            .filter_map(|(kid, key)| Some((kid?, key)))
            .collect())
    }
}

impl KeySet {
    /// A token without a key id is accepted only when there is exactly one key.
    fn find(&self, kid: Option<&str>) -> Option<DecodingKey> {
        match kid {
            Some(kid) => self.keys.get(kid).cloned(),
            None if self.keys.len() == 1 => self.keys.values().next().cloned(),
            None => None,
        }
    }
}

#[async_trait]
impl AuthPort for JwksVerifier {
    async fn introspect(&self, token: &str) -> Result<Principal, AuthError> {
        if token.is_empty() {
            return Err(AuthError::InvalidToken("empty bearer token".to_owned()));
        }
        if let Some(principal) = self.verified.get(token) {
            return Ok(principal);
        }
        let principal = self.verify(token).await?;
        self.verified.insert(token, principal.clone());
        Ok(principal)
    }
}

pub struct ProfileClient {
    http: reqwest::Client,
    url: String,
    timeout: Duration,
    cache: TokenCache<Option<UserProfile>>,
}

impl ProfileClient {
    pub fn new(http: reqwest::Client, base_url: &str, ttl: Duration, timeout: Duration) -> Self {
        Self {
            http,
            url: format!("{}/api/v1/users/me", base_url.trim_end_matches('/')),
            timeout,
            cache: TokenCache::new(ttl),
        }
    }

    async fn fetch(&self, token: &str) -> Option<UserProfile> {
        let request = self
            .http
            .get(&self.url)
            .bearer_auth(token)
            .timeout(self.timeout);
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                tracing::warn!(%error, "profile fetch transport error");
                return None;
            }
        };
        if response.status() != reqwest::StatusCode::OK {
            tracing::info!(status = response.status().as_u16(), "profile fetch non-200");
            return None;
        }
        profile_from_users_me(&response.json().await.ok()?)
    }
}

#[async_trait]
impl UserProfilePort for ProfileClient {
    /// Misses are cached too: they are usually service tokens or unverified accounts.
    async fn get_profile(&self, token: &str) -> Option<UserProfile> {
        if token.is_empty() {
            return None;
        }
        if let Some(cached) = self.cache.get(token) {
            return cached;
        }
        let profile = self.fetch(token).await;
        self.cache.insert(token, profile.clone());
        profile
    }
}
