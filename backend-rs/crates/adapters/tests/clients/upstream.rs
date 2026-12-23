//! A local server that answers as a test tells it, and remembers what it was asked.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use reqwest::Client;
use serde_json::Value;

type Handler = dyn Fn(&Asked) -> Response + Send + Sync;

#[derive(Debug, Clone)]
pub struct Asked {
    pub method: String,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl Asked {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    pub fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .map_or("", |value| value.to_str().unwrap())
    }

    pub fn path_and_query(&self) -> String {
        self.uri.to_string()
    }
}

#[derive(Clone)]
pub struct Upstream {
    pub url: String,
    handler: Arc<Handler>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Upstream {
    pub async fn start(handler: impl Fn(&Asked) -> Response + Send + Sync + 'static) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = Self {
            url: format!("http://{}", listener.local_addr().unwrap()),
            handler: Arc::new(handler),
            asked: Arc::default(),
        };
        let app = Router::new()
            .fallback(Self::reply)
            .with_state(upstream.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        upstream
    }

    /// Always the same answer.
    pub async fn answering(status: u16, body: impl ToString) -> Self {
        let body = body.to_string();
        Self::start(move |_| answer(status, &body)).await
    }

    async fn reply(State(upstream): State<Self>, request: Request) -> Response {
        let (parts, body) = request.into_parts();
        let asked = Asked {
            method: parts.method.to_string(),
            uri: parts.uri,
            headers: parts.headers,
            body: axum::body::to_bytes(body, usize::MAX).await.unwrap(),
        };
        let response = (upstream.handler)(&asked);
        upstream.asked.lock().unwrap().push(asked);
        response
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }

    /// The only request made.
    pub fn only(&self) -> Asked {
        let asked = self.asked();
        assert_eq!(asked.len(), 1, "{asked:?}");
        asked[0].clone()
    }
}

pub fn answer(status: u16, body: impl ToString) -> Response {
    let status = StatusCode::from_u16(status).unwrap();
    (status, body.to_string()).into_response()
}

pub fn http() -> Client {
    cyberdyne_adapters::web::client(Duration::from_secs(5)).unwrap()
}

/// An address nothing listens on.
pub const NOWHERE: &str = "http://127.0.0.1:9";
