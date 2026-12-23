//! Liveness and readiness probes.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_adapters::database;
use serde::Serialize;

use crate::AppState;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
}

impl Health {
    fn new(status: &'static str) -> Json<Self> {
        Json(Self {
            status,
            version: env!("CARGO_PKG_VERSION"),
        })
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(liveness))
        .route("/readyz", get(readiness))
}

/// Touches no dependency, so a hung database never gets the container killed.
async fn liveness() -> Json<Health> {
    Health::new("ok")
}

async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    match database::ping(&state.pool).await {
        Ok(()) => (StatusCode::OK, Health::new("ready")),
        Err(error) => {
            tracing::warn!(%error, "readiness DB probe failed");
            (StatusCode::SERVICE_UNAVAILABLE, Health::new("degraded:db"))
        }
    }
}
