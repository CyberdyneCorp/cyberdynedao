#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use cyberdyne_domain::dao_treasury::{
    AavePosition, TokenBalance, TreasurySnapshot, UniswapPosition,
};
use rust_decimal::{Decimal, dec};

#[test]
fn total_adds_tokens_net_aave_and_uniswap_exactly() {
    let token = |usd_value| TokenBalance {
        symbol: "USDC".to_owned(),
        name: "USD Coin".to_owned(),
        address: "0xabc".to_owned(),
        balance: usd_value,
        usd_value,
        change_24h_pct: Decimal::ZERO,
        icon: String::new(),
    };
    let snapshot = TreasurySnapshot {
        treasury_address: "0xabc".to_owned(),
        chain_id: 8453,
        snapshot_at: "2026-01-01T00:00:00Z".parse().unwrap(),
        // As floats, 0.1 + 0.2 is not 0.3.
        token_balances: vec![token(dec!(100.1)), token(dec!(0.2))],
        aave_positions: vec![AavePosition {
            symbol: "USDC".to_owned(),
            a_token_balance: dec!(50),
            variable_debt: dec!(10),
            supply_apy: dec!(0.04),
            borrow_apy: dec!(0.06),
            usd_value_supplied: dec!(50),
            usd_value_borrowed: dec!(10),
        }],
        uniswap_positions: vec![UniswapPosition {
            position_id: "1".to_owned(),
            pool_id: "p".to_owned(),
            token0_symbol: "USDC".to_owned(),
            token1_symbol: "WETH".to_owned(),
            token0_amount: dec!(1000),
            token1_amount: dec!(0.3),
            fee_tier_bps: 30,
            tick_lower: -100,
            tick_upper: 100,
            in_range: true,
            usd_value: dec!(25),
            uncollected_fees_usd: Decimal::ZERO,
        }],
    };
    assert_eq!(snapshot.total_usd_value(), dec!(165.3));
}
