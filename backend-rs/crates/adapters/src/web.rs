//! Calls to other services over HTTP, and the words for what went wrong. Clients and models
//! read some of these messages, so they keep the form they always had.

use std::fmt;
use std::time::Duration;

use cyberdyne_domain::python_json::to_str;
use cyberdyne_domain::text::{head, quoted};
use reqwest::{Client, Method, RequestBuilder, StatusCode, redirect};
use serde_json::Value;

/// Redirects are not followed: a request may carry a user's token.
pub fn client(timeout: Duration) -> reqwest::Result<Client> {
    Client::builder()
        .connect_timeout(timeout)
        .read_timeout(timeout)
        .redirect(redirect::Policy::none())
        .build()
}

/// The service did not answer.
#[derive(Debug)]
pub struct TransportError {
    kind: &'static str,
    message: &'static str,
}

impl TransportError {
    /// Names the kind of failure, which may have no message.
    pub fn repr(&self) -> String {
        format!("{}({})", self.kind, quoted(self.message))
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

impl From<reqwest::Error> for TransportError {
    fn from(error: reqwest::Error) -> Self {
        // The address may carry a key.
        let error = error.without_url();
        tracing::warn!(?error, "outgoing request failed");
        let (kind, message) = if error.is_timeout() && error.is_connect() {
            ("ConnectTimeout", "")
        } else if error.is_timeout() {
            ("ReadTimeout", "")
        } else if error.is_connect() {
            ("ConnectError", "All connection attempts failed")
        } else if error.is_body() || error.is_decode() {
            (
                "RemoteProtocolError",
                "peer closed connection without sending complete message body \
                 (incomplete chunked read)",
            )
        } else {
            (
                "RemoteProtocolError",
                "Server disconnected without sending a response.",
            )
        };
        Self { kind, message }
    }
}

pub struct Answer {
    pub status: StatusCode,
    pub text: String,
}

impl Answer {
    pub fn failed(&self) -> bool {
        self.status.as_u16() >= 400
    }

    pub fn json(&self) -> Result<Value, String> {
        parse(&self.text)
    }
}

pub fn parse(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|_| "Expecting value: line 1 column 1 (char 0)".to_owned())
}

pub async fn send(request: RequestBuilder) -> Result<Answer, TransportError> {
    let response = request.send().await?;
    Ok(Answer {
        status: response.status(),
        text: response.text().await?,
    })
}

/// A JSON service of ours, called with the token of the user it acts for.
pub struct Backend {
    name: &'static str,
    base_url: String,
    http: Client,
}

/// Enough of a refusal to know its reason.
const REFUSAL_CHARS: usize = 240;

impl Backend {
    pub fn new(name: &'static str, base_url: &str, http: Client) -> Self {
        Self {
            name,
            base_url: base_url.trim_end_matches('/').to_owned(),
            http,
        }
    }

    pub fn request(&self, method: Method, path: &str, bearer: Option<&str>) -> RequestBuilder {
        let request = self
            .http
            .request(method, format!("{}{path}", self.base_url))
            .header("accept", "application/json");
        match bearer.filter(|token| !token.is_empty()) {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    pub async fn post(
        &self,
        path: &str,
        body: &Value,
        bearer: Option<&str>,
    ) -> Result<Value, String> {
        let request = self.request(Method::POST, path, bearer).json(body);
        self.read(path, request).await
    }

    pub async fn get(&self, path: &str, bearer: Option<&str>) -> Result<Value, String> {
        let request = self
            .request(Method::GET, path, bearer)
            .header("content-type", "application/json");
        self.read(path, request).await
    }

    /// Like [`Self::get`], with `None` for what does not exist.
    pub async fn find(&self, path: &str, bearer: Option<&str>) -> Result<Option<Value>, String> {
        let request = self
            .request(Method::GET, path, bearer)
            .header("content-type", "application/json");
        let answer = send(request).await.map_err(|error| error.to_string())?;
        if answer.status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        self.accept(path, &answer).map(Some)
    }

    /// `path` names the call in messages.
    pub async fn read(&self, path: &str, request: RequestBuilder) -> Result<Value, String> {
        let answer = send(request).await.map_err(|error| error.to_string())?;
        self.accept(path, &answer)
    }

    fn accept(&self, path: &str, answer: &Answer) -> Result<Value, String> {
        if answer.failed() {
            return Err(format!(
                "{} {path} {}: {}",
                self.name,
                answer.status.as_u16(),
                head(&answer.text, REFUSAL_CHARS)
            ));
        }
        answer.json()
    }
}

/// A field as text; empty when absent, null or falsy.
pub fn text(value: &Value, name: &str) -> String {
    optional_text(value, name).unwrap_or_default()
}

pub fn optional_text(value: &Value, name: &str) -> Option<String> {
    let field = &value[name];
    is_truthy(field).then(|| to_str(field))
}

/// Truth as Python judges it.
pub fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
    }
}

/// The elements of a list; none when it is something else.
pub fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}
