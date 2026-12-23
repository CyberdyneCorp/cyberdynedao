//! Read-only view of what the DAO treasury holds on chain.
//!
//! Money is `Decimal`; only the HTTP layer turns it into floats.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub struct TokenBalance {
    pub symbol: String,
    pub name: String,
    pub address: String,
    /// In whole tokens, not the contract's smallest unit.
    pub balance: Decimal,
    pub usd_value: Decimal,
    /// Signed percent: 2.34 means +2.34%.
    pub change_24h_pct: Decimal,
    pub icon: String,
}

/// A supply or borrow position on AAVE v3.
#[derive(Debug, Clone, PartialEq)]
pub struct AavePosition {
    pub symbol: String,
    pub a_token_balance: Decimal,
    pub variable_debt: Decimal,
    /// A fraction: 0.0423 means 4.23%.
    pub supply_apy: Decimal,
    pub borrow_apy: Decimal,
    pub usd_value_supplied: Decimal,
    pub usd_value_borrowed: Decimal,
}

/// A Uniswap v4 liquidity position.
#[derive(Debug, Clone, PartialEq)]
pub struct UniswapPosition {
    pub position_id: String,
    pub pool_id: String,
    pub token0_symbol: String,
    pub token1_symbol: String,
    pub token0_amount: Decimal,
    pub token1_amount: Decimal,
    pub fee_tier_bps: i64,
    pub tick_lower: i64,
    pub tick_upper: i64,
    pub in_range: bool,
    pub usd_value: Decimal,
    pub uncollected_fees_usd: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreasurySnapshot {
    pub treasury_address: String,
    pub chain_id: i64,
    /// When the reads finished, not a block's timestamp.
    pub snapshot_at: DateTime<Utc>,
    pub token_balances: Vec<TokenBalance>,
    pub aave_positions: Vec<AavePosition>,
    pub uniswap_positions: Vec<UniswapPosition>,
}

impl TreasurySnapshot {
    /// Tokens, plus AAVE net of debt, plus Uniswap positions.
    pub fn total_usd_value(&self) -> Decimal {
        let tokens = self.token_balances.iter().map(|token| token.usd_value);
        let aave = self
            .aave_positions
            .iter()
            .map(|position| position.usd_value_supplied - position.usd_value_borrowed);
        let uniswap = self
            .uniswap_positions
            .iter()
            .map(|position| position.usd_value);
        tokens.chain(aave).chain(uniswap).sum()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DaoOverview {
    pub snapshot: TreasurySnapshot,
    pub holders: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TreasuryError {
    #[error("DAO_TREASURY_ADDRESS is not configured — cannot read snapshot")]
    Unconfigured,
    #[error("{0}")]
    ChainRead(String),
}

/// Reads one treasury's on-chain state. Answers may be minutes old.
#[async_trait]
pub trait ChainReader: Send + Sync {
    async fn read_snapshot(
        &self,
        treasury_address: &str,
    ) -> Result<TreasurySnapshot, TreasuryError>;
}
