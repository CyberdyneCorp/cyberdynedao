//! Captcha checks: Cloudflare Turnstile, or anything goes in development.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_domain::leads::{Captcha, CaptchaError};
use cyberdyne_domain::text::quoted;
use serde_json::Value;

use crate::settings::{CaptchaProvider, Environment, Secret, Settings};

pub const SITEVERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

/// Turnstile when it is chosen. Without a secret it refuses everyone.
pub fn from_settings(
    settings: &Settings,
    http: reqwest::Client,
    siteverify_url: &str,
) -> Arc<dyn Captcha> {
    match settings.captcha_provider {
        CaptchaProvider::Turnstile => Arc::new(Turnstile {
            http,
            url: siteverify_url.to_owned(),
            secret: settings.captcha_secret.clone(),
            timeout: Duration::from_secs_f64(settings.cyberdyne_auth_request_timeout_s),
        }),
        CaptchaProvider::Mock => Arc::new(AnyToken(settings.environment)),
    }
}

fn require(token: &str) -> Result<(), CaptchaError> {
    if token.is_empty() {
        return Err(CaptchaError("captcha token missing".to_owned()));
    }
    Ok(())
}

/// Accepts any token.
struct AnyToken(Environment);

#[async_trait]
impl Captcha for AnyToken {
    async fn verify(&self, token: &str, _: Option<&str>) -> Result<(), CaptchaError> {
        if matches!(self.0, Environment::Staging | Environment::Production) {
            tracing::warn!(
                environment = %self.0,
                "captchas are not checked: set CAPTCHA_PROVIDER=turnstile and CAPTCHA_SECRET"
            );
        }
        require(token)
    }
}

struct Turnstile {
    http: reqwest::Client,
    url: String,
    secret: Option<Secret>,
    timeout: Duration,
}

#[async_trait]
impl Captcha for Turnstile {
    async fn verify(&self, token: &str, remote_ip: Option<&str>) -> Result<(), CaptchaError> {
        require(token)?;
        let secret = self.secret.as_ref().map_or("", |secret| secret.expose());
        if secret.is_empty() {
            tracing::error!(
                "CAPTCHA_PROVIDER=turnstile needs CAPTCHA_SECRET; refusing every token"
            );
            return Err(CaptchaError("captcha is not configured".to_owned()));
        }
        let unreachable = |error: reqwest::Error| {
            CaptchaError(format!(
                "transport error verifying captcha: {}",
                error.without_url()
            ))
        };
        let mut form = vec![("secret", secret), ("response", token)];
        form.extend(remote_ip.map(|ip| ("remoteip", ip)));
        let response = self
            .http
            .post(&self.url)
            .form(&form)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(unreachable)?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(CaptchaError(format!(
                "turnstile siteverify returned {status}"
            )));
        }
        let verdict: Value = response.json().await.map_err(unreachable)?;
        if verdict["success"] == Value::Bool(true) {
            return Ok(());
        }
        let codes: Vec<String> = verdict["error-codes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|code| code.as_str().map_or_else(|| code.to_string(), quoted))
            .collect();
        Err(CaptchaError(format!(
            "turnstile rejected token: [{}]",
            codes.join(", ")
        )))
    }
}
