//! Public overview of the DAO treasury.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_application::dao_treasury as use_cases;
use cyberdyne_domain::dao_treasury::{
    AavePosition, DaoOverview, TokenBalance, TreasuryError, TreasurySnapshot, UniswapPosition,
};
use rust_decimal::Decimal;
use serde::{Serialize, Serializer};

use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/dao/overview", get(overview))
}

/// Decimals are sent as floats. Parsing the text rounds correctly, unlike `Decimal::to_f64`.
fn float<S: Serializer>(value: &Decimal, out: S) -> Result<S::Ok, S::Error> {
    let nearest: f64 = value
        .to_string()
        .parse()
        .map_err(serde::ser::Error::custom)?;
    out.serialize_f64(nearest)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TokenResponse {
    symbol: String,
    name: String,
    address: String,
    #[serde(serialize_with = "float")]
    balance: Decimal,
    #[serde(serialize_with = "float")]
    usd_value: Decimal,
    #[serde(serialize_with = "float")]
    change_24h_pct: Decimal,
    icon: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AaveResponse {
    symbol: String,
    #[serde(serialize_with = "float")]
    a_token_balance: Decimal,
    #[serde(serialize_with = "float")]
    variable_debt: Decimal,
    #[serde(serialize_with = "float")]
    supply_apy: Decimal,
    #[serde(serialize_with = "float")]
    borrow_apy: Decimal,
    #[serde(serialize_with = "float")]
    usd_value_supplied: Decimal,
    #[serde(serialize_with = "float")]
    usd_value_borrowed: Decimal,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UniswapResponse {
    position_id: String,
    pool_id: String,
    token0_symbol: String,
    token1_symbol: String,
    #[serde(serialize_with = "float")]
    token0_amount: Decimal,
    #[serde(serialize_with = "float")]
    token1_amount: Decimal,
    fee_tier_bps: i64,
    tick_lower: i64,
    tick_upper: i64,
    in_range: bool,
    #[serde(serialize_with = "float")]
    usd_value: Decimal,
    #[serde(serialize_with = "float")]
    uncollected_fees_usd: Decimal,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotResponse {
    treasury_address: String,
    chain_id: i64,
    #[serde(with = "wire::timestamp")]
    snapshot_at: DateTime<Utc>,
    token_balances: Vec<TokenResponse>,
    aave_positions: Vec<AaveResponse>,
    uniswap_positions: Vec<UniswapResponse>,
    #[serde(serialize_with = "float")]
    total_usd_value: Decimal,
}

#[derive(Serialize)]
struct OverviewResponse {
    snapshot: SnapshotResponse,
    holders: i64,
}

impl From<TokenBalance> for TokenResponse {
    fn from(token: TokenBalance) -> Self {
        Self {
            symbol: token.symbol,
            name: token.name,
            address: token.address,
            balance: token.balance,
            usd_value: token.usd_value,
            change_24h_pct: token.change_24h_pct,
            icon: token.icon,
        }
    }
}

impl From<AavePosition> for AaveResponse {
    fn from(position: AavePosition) -> Self {
        Self {
            symbol: position.symbol,
            a_token_balance: position.a_token_balance,
            variable_debt: position.variable_debt,
            supply_apy: position.supply_apy,
            borrow_apy: position.borrow_apy,
            usd_value_supplied: position.usd_value_supplied,
            usd_value_borrowed: position.usd_value_borrowed,
        }
    }
}

impl From<UniswapPosition> for UniswapResponse {
    fn from(position: UniswapPosition) -> Self {
        Self {
            position_id: position.position_id,
            pool_id: position.pool_id,
            token0_symbol: position.token0_symbol,
            token1_symbol: position.token1_symbol,
            token0_amount: position.token0_amount,
            token1_amount: position.token1_amount,
            fee_tier_bps: position.fee_tier_bps,
            tick_lower: position.tick_lower,
            tick_upper: position.tick_upper,
            in_range: position.in_range,
            usd_value: position.usd_value,
            uncollected_fees_usd: position.uncollected_fees_usd,
        }
    }
}

impl From<TreasurySnapshot> for SnapshotResponse {
    fn from(snapshot: TreasurySnapshot) -> Self {
        Self {
            total_usd_value: snapshot.total_usd_value(),
            treasury_address: snapshot.treasury_address,
            chain_id: snapshot.chain_id,
            snapshot_at: snapshot.snapshot_at,
            token_balances: convert(snapshot.token_balances),
            aave_positions: convert(snapshot.aave_positions),
            uniswap_positions: convert(snapshot.uniswap_positions),
        }
    }
}

fn convert<From, To: std::convert::From<From>>(items: Vec<From>) -> Vec<To> {
    items.into_iter().map(To::from).collect()
}

impl From<DaoOverview> for OverviewResponse {
    fn from(overview: DaoOverview) -> Self {
        Self {
            snapshot: overview.snapshot.into(),
            holders: overview.holders,
        }
    }
}

impl From<TreasuryError> for ApiError {
    fn from(error: TreasuryError) -> Self {
        let status = match error {
            TreasuryError::Unconfigured => StatusCode::SERVICE_UNAVAILABLE,
            TreasuryError::ChainRead(_) => StatusCode::BAD_GATEWAY,
        };
        Self::new(status, error.to_string())
    }
}

async fn overview(State(state): State<AppState>) -> Result<Json<OverviewResponse>, ApiError> {
    let settings = &state.settings;
    let overview = use_cases::overview(
        state.chain.as_ref(),
        settings.dao_treasury_address.as_deref(),
        settings.dao_holders_count,
    )
    .await?;
    Ok(Json(overview.into()))
}
