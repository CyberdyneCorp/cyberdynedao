//! The extractor handlers use for path, query and JSON body, validated by the contract.

use axum::RequestExt;
use axum::body::Bytes;
use axum::extract::{FromRequest, MatchedPath, Query, RawPathParams, Request};
use axum::http::{HeaderMap, StatusCode, header};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::ApiError;
use crate::contract::{CONTRACT, FieldError};

/// For the parts of [`Input`] an operation does not have.
#[derive(Debug, Deserialize)]
pub struct Nothing {}

/// Use [`Nothing`] for absent parts. Put guards first: callers who may not use a route are told
/// so before their input is checked.
pub struct Input<Path = Nothing, Parameters = Nothing, Body = ()> {
    pub path: Path,
    pub query: Parameters,
    pub body: Body,
}

impl<S, P, Q, B> FromRequest<S> for Input<P, Q, B>
where
    S: Send + Sync,
    P: DeserializeOwned,
    Q: DeserializeOwned,
    B: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(mut request: Request, _: &S) -> Result<Self, ApiError> {
        let route = request
            .extract_parts::<MatchedPath>()
            .await
            .map_err(internal)?;
        let operation = CONTRACT
            .operation(request.method().as_str(), route.as_str())
            .ok_or_else(|| ApiError::Internal(format!("{route:?} is not in the contract")))?;
        let path = request
            .extract_parts::<RawPathParams>()
            .await
            .map_err(internal)?;
        let path: Vec<_> = path
            .iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        let query = Query::<Vec<(String, String)>>::try_from_uri(request.uri())
            .map(|query| query.0)
            .unwrap_or_default();
        let headers = request.headers().clone();
        let bytes = Bytes::from_request(request, &())
            .await
            .map_err(|error| ApiError::new(error.status(), error.body_text()))?;
        let body = parse_body(&headers, &bytes)?;

        let mut errors = Vec::new();
        let path = CONTRACT.path(operation, &path, &mut errors);
        let query = CONTRACT.query(operation, &query, &mut errors);
        let body = CONTRACT.body(operation, &body, &mut errors);
        if !errors.is_empty() {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                json!(errors),
            ));
        }
        Ok(Self {
            path: typed(path)?,
            query: typed(query)?,
            body: typed(body)?,
        })
    }
}

fn internal(error: impl std::fmt::Display) -> ApiError {
    ApiError::Internal(error.to_string())
}

/// The value passed validation, so a failure here means the Rust type contradicts the contract.
fn typed<T: DeserializeOwned>(value: Value) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(internal)
}

fn parse_body(headers: &HeaderMap, bytes: &[u8]) -> Result<Value, ApiError> {
    if bytes.is_empty() {
        return Ok(Value::Null);
    }
    if !is_json(headers) {
        // Reported by the contract as "not an object", with the text the caller sent.
        return Ok(String::from_utf8_lossy(bytes).into());
    }
    serde_json::from_slice(bytes).map_err(|error| {
        let lines = bytes
            .split_inclusive(|byte| *byte == b'\n')
            .take(error.line() - 1);
        let offset = lines.map(<[u8]>::len).sum::<usize>() + error.column().saturating_sub(1);
        let invalid = FieldError {
            kind: "json_invalid",
            loc: vec!["body".into(), offset.into()],
            msg: "JSON decode error".to_owned(),
            input: json!({}),
            ctx: Some(json!({ "error": error.to_string() })),
        };
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, json!([invalid]))
    })
}

/// A body without a content type does not count.
fn is_json(headers: &HeaderMap) -> bool {
    let Some(value) = headers.get(header::CONTENT_TYPE) else {
        return false;
    };
    let essence = value
        .to_str()
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    essence.eq_ignore_ascii_case("application/json")
        || (essence.starts_with("application/") && essence.ends_with("+json"))
}
