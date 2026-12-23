//! Public lookup of what a wallet's access tokens allow.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_application::access as use_cases;
use cyberdyne_domain::access::{AccessError, WalletAccess};
use serde::{Deserialize, Serialize};

use crate::input::Input;
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/wallet/{address}/access-tier", get(access_tier))
}

#[derive(Deserialize)]
struct ByAddress {
    address: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TraitsResponse {
    learning: bool,
    frontend: bool,
    backend: bool,
    blog_creator: bool,
    admin: bool,
    marketplace: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WalletAccessResponse {
    address: String,
    has_access_nft: bool,
    token_count: i64,
    traits: TraitsResponse,
}

impl From<WalletAccess> for WalletAccessResponse {
    fn from(access: WalletAccess) -> Self {
        let traits = access.traits;
        Self {
            address: access.address,
            has_access_nft: access.has_access_nft,
            token_count: access.token_count,
            traits: TraitsResponse {
                learning: traits.learning,
                frontend: traits.frontend,
                backend: traits.backend,
                blog_creator: traits.blog_creator,
                admin: traits.admin,
                marketplace: traits.marketplace,
            },
        }
    }
}

impl From<AccessError> for ApiError {
    fn from(error: AccessError) -> Self {
        let status = match error {
            AccessError::InvalidAddress(_) => StatusCode::BAD_REQUEST,
            AccessError::Unreadable(_) => StatusCode::BAD_GATEWAY,
        };
        Self::new(status, error.to_string())
    }
}

async fn access_tier(
    State(state): State<AppState>,
    input: Input<ByAddress>,
) -> Result<Json<WalletAccessResponse>, ApiError> {
    let access = use_cases::wallet_access(state.access.as_ref(), &input.path.address).await?;
    Ok(Json(access.into()))
}
