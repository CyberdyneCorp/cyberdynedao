//! Error responses in the shape existing clients parse: `{"detail": ...}`.

use axum::Json;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use cyberdyne_adapters::database::DatabaseError;
use cyberdyne_domain::storage::StorageError;
use serde_json::{Value, json};

#[derive(Debug)]
pub enum ApiError {
    /// An expected failure. The detail is shown to the caller.
    Http { status: StatusCode, detail: Value },
    /// Like `Http`, with headers of its own.
    WithHeaders {
        status: StatusCode,
        detail: Value,
        headers: Box<HeaderMap>,
    },
    /// An unexpected failure. The cause is logged and never shown.
    Internal(String),
}

impl ApiError {
    pub fn new(status: StatusCode, detail: impl Into<Value>) -> Self {
        Self::Http {
            status,
            detail: detail.into(),
        }
    }

    pub fn not_found(detail: impl Into<Value>) -> Self {
        Self::new(StatusCode::NOT_FOUND, detail)
    }

    pub fn method_not_allowed() -> Self {
        Self::new(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed")
    }

    pub fn unauthenticated() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "authentication required")
    }

    pub fn conflict(detail: impl Into<Value>) -> Self {
        Self::new(StatusCode::CONFLICT, detail)
    }

    pub fn unprocessable(detail: impl Into<Value>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, detail)
    }

    pub fn forbidden(detail: impl Into<Value>) -> Self {
        Self::new(StatusCode::FORBIDDEN, detail)
    }
}

impl From<DatabaseError> for ApiError {
    fn from(error: DatabaseError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<StorageError> for ApiError {
    fn from(error: StorageError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Http { status, detail } => {
                (status, Json(json!({ "detail": detail }))).into_response()
            }
            Self::WithHeaders {
                status,
                detail,
                headers,
            } => (*headers, Self::Http { status, detail }).into_response(),
            Self::Internal(cause) => {
                tracing::error!(cause, "unhandled error");
                internal_server_error()
            }
        }
    }
}

pub(crate) fn internal_server_error() -> Response {
    let content_type = [(header::CONTENT_TYPE, "text/plain; charset=utf-8")];
    let status = StatusCode::INTERNAL_SERVER_ERROR;
    (status, content_type, "Internal Server Error").into_response()
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::Body;
    use axum::http::Request;
    use axum::routing::get;
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn a_panic_answers_500_and_does_not_drop_the_connection() {
        let panics = Router::new().route("/", get(|| async { panic!("deliberate") as &str }));
        let request = Request::get("/").body(Body::empty()).unwrap();
        let response = crate::observed(panics).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "text/plain; charset=utf-8"
        );
    }
}
