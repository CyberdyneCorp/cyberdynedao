//! The published API description, public in every environment.

use axum::Router;
use axum::http::header;
use axum::response::Html;
use axum::routing::get;

use crate::AppState;
use crate::contract::OPENAPI;

pub const PATHS: [&str; 3] = ["/openapi.json", "/docs", "/docs/oauth2-redirect"];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/openapi.json",
            get(|| async { ([(header::CONTENT_TYPE, "application/json")], OPENAPI) }),
        )
        .route(
            "/docs",
            get(|| async { Html(include_str!("../contract/docs.html")) }),
        )
        .route(
            "/docs/oauth2-redirect",
            get(|| async { Html(include_str!("../contract/oauth2-redirect.html")) }),
        )
}
