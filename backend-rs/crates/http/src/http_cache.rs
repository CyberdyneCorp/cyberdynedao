//! Conditional requests for the public catalogue lists.
//!
//! Caching is `private`: some lists vary by caller (drafts for editors), so a shared cache
//! must never store one caller's body.

use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::ApiError;

pub fn conditional_json<T: Serialize + ?Sized>(
    headers: &HeaderMap,
    body: &T,
) -> Result<Response, ApiError> {
    let body = serde_json::to_vec(body).map_err(|error| ApiError::Internal(error.to_string()))?;
    let etag = format!("\"{}\"", hex::encode(Sha256::digest(&body)));
    let unchanged = headers
        .get(header::IF_NONE_MATCH)
        .is_some_and(|sent| sent.as_bytes() == etag.as_bytes());
    let caching = [
        (header::ETAG, etag),
        (header::CACHE_CONTROL, "private, max-age=60".to_owned()),
        (header::VARY, "Accept-Language".to_owned()),
    ];
    if unchanged {
        return Ok((StatusCode::NOT_MODIFIED, caching).into_response());
    }
    Ok((caching, [(header::CONTENT_TYPE, "application/json")], body).into_response())
}
