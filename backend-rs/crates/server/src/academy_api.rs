//! A client of a deployed Academy's admin API, for the operator commands.
//!
//! Configured by environment: `ACADEMY_API_BASE`, `ACADEMY_AUTH_BASE`, then `ACADEMY_TOKEN` or
//! `ACADEMY_EMAIL` and `ACADEMY_PASSWORD`. `ACADEMY_INSECURE_TLS=1` accepts any certificate.

use anyhow::{Context, ensure};
use reqwest::{Client, Method, StatusCode};
use serde_json::{Value, json};

const API_BASE: &str = "https://dao.backend.coolify.cyberdynecorp.ai";
const AUTH_BASE: &str = "https://auth.backend.coolify.cyberdynecorp.ai";

pub struct AcademyApi {
    client: Client,
    base: String,
    token: String,
}

pub enum Credentials {
    Token(String),
    Password { email: String, password: String },
}

impl Credentials {
    pub fn from_env() -> Option<Self> {
        let set = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
        if let Some(token) = set("ACADEMY_TOKEN") {
            return Some(Self::Token(token));
        }
        let (email, password) = set("ACADEMY_EMAIL").zip(set("ACADEMY_PASSWORD"))?;
        Some(Self::Password { email, password })
    }
}

/// An address set to nothing stays so, and fails: it must not mean production.
fn address(name: &str, default: &str) -> String {
    let address = std::env::var(name).unwrap_or_else(|_| default.to_owned());
    address.trim_end_matches('/').to_owned()
}

impl AcademyApi {
    pub async fn from_env() -> anyhow::Result<Self> {
        let credentials = Credentials::from_env();
        let credentials =
            credentials.context("set ACADEMY_TOKEN, or ACADEMY_EMAIL + ACADEMY_PASSWORD")?;
        Self::connect(credentials, false).await
    }

    /// `insecure` accepts any certificate, even when the environment does not ask for it.
    pub async fn connect(credentials: Credentials, insecure: bool) -> anyhow::Result<Self> {
        let insecure =
            insecure || std::env::var("ACADEMY_INSECURE_TLS").is_ok_and(|value| value == "1");
        let client = Client::builder()
            .tls_danger_accept_invalid_certs(insecure)
            .build()?;
        let token = match credentials {
            Credentials::Token(token) => token,
            Credentials::Password { email, password } => {
                let auth = address("ACADEMY_AUTH_BASE", AUTH_BASE);
                log_in(&client, &auth, &email, &password).await?
            }
        };
        let base = address("ACADEMY_API_BASE", API_BASE);
        Ok(Self::new(client, base, token))
    }

    pub fn new(client: Client, base: String, token: String) -> Self {
        Self {
            client,
            base,
            token,
        }
    }

    /// Sends one request to `/api/v1/admin/learning/<path>`. Callers judge the status.
    pub async fn learning(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let path = format!("/api/v1/admin/learning/{path}");
        self.send(method, &path, body).await
    }

    /// Sends one request. Callers judge the status.
    pub async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> anyhow::Result<(StatusCode, Value)> {
        let url = format!("{}{path}", self.base);
        let mut request = self.client.request(method, &url).bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request
            .send()
            .await
            .with_context(|| format!("calling {url}"))?;
        let status = response.status();
        let text = response.text().await?;
        let body = serde_json::from_str(&text).unwrap_or(Value::String(text));
        Ok((status, body))
    }
}

async fn log_in(
    client: &Client,
    auth: &str,
    email: &str,
    password: &str,
) -> anyhow::Result<String> {
    let url = format!("{auth}/api/v1/auth/login");
    let body = json!({ "email": email, "password": password });
    let response = client
        .post(url)
        .json(&body)
        .send()
        .await
        .context("logging in")?;
    ensure!(
        response.status().is_success(),
        "login refused: {}",
        response.status()
    );
    let body: Value = response.json().await?;
    let token = body["access_token"]
        .as_str()
        .context("login gave no access_token")?;
    Ok(token.to_owned())
}
