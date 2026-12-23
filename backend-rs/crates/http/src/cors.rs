//! Cross-origin access for the configured origins, with credentials.
//!
//! Not `tower_http::cors`: it panics on `*` in the origin list, which `CORS_ORIGINS` allows, and
//! it answers a refused preflight with 200.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use cyberdyne_adapters::settings::Settings;

const METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";
/// The two headers clients send, and those browsers always allow.
const HEADERS: &str = "Accept, Accept-Language, Authorization, Content-Language, Content-Type";
const MAX_AGE_S: &str = "600";

pub async fn apply(
    State(settings): State<Arc<Settings>>,
    request: Request,
    next: Next,
) -> Response {
    let Some(origin) = request.headers().get(header::ORIGIN).cloned() else {
        return next.run(request).await;
    };
    let allowed = settings
        .cors_origin_list()
        .iter()
        .any(|entry| *entry == "*" || entry.as_bytes() == origin.as_bytes());

    let asked = request.headers();
    if request.method() == Method::OPTIONS
        && asked.contains_key(header::ACCESS_CONTROL_REQUEST_METHOD)
    {
        return preflight(asked, origin, allowed);
    }
    let mut response = next.run(request).await;
    grant(response.headers_mut(), origin, allowed);
    if allowed {
        let varies = HeaderValue::from_static("Origin");
        response.headers_mut().append(header::VARY, varies);
    }
    response
}

fn grant(headers: &mut HeaderMap, origin: HeaderValue, allowed: bool) {
    let yes = HeaderValue::from_static("true");
    headers.insert(header::ACCESS_CONTROL_ALLOW_CREDENTIALS, yes);
    if allowed {
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    }
}

fn preflight(asked: &HeaderMap, origin: HeaderValue, allowed: bool) -> Response {
    let text = |name| {
        asked
            .get(name)
            .map(|value| value.to_str().unwrap_or_default())
    };
    let method = text(header::ACCESS_CONTROL_REQUEST_METHOD).unwrap_or_default();
    let known_header = |name: &str| {
        HEADERS
            .split(", ")
            .any(|known| known.eq_ignore_ascii_case(name.trim()))
    };
    let headers_allowed = text(header::ACCESS_CONTROL_REQUEST_HEADERS)
        .is_none_or(|names| names.split(',').all(known_header));

    let refused: Vec<&str> = [
        ("origin", allowed),
        ("method", METHODS.split(", ").any(|known| known == method)),
        ("headers", headers_allowed),
    ]
    .into_iter()
    .filter_map(|(what, fine)| (!fine).then_some(what))
    .collect();
    let (status, body) = if refused.is_empty() {
        (StatusCode::OK, "OK".to_owned())
    } else {
        (
            StatusCode::BAD_REQUEST,
            format!("Disallowed CORS {}", refused.join(", ")),
        )
    };
    let terms = [
        (header::VARY, "Origin"),
        (header::ACCESS_CONTROL_ALLOW_METHODS, METHODS),
        (header::ACCESS_CONTROL_MAX_AGE, MAX_AGE_S),
        (header::ACCESS_CONTROL_ALLOW_HEADERS, HEADERS),
    ];
    let mut response = (status, terms, body).into_response();
    grant(response.headers_mut(), origin, allowed);
    response
}
