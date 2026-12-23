//! Made-up holdings, equal to the frontend's fallback data, for use until a treasury exists.

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_domain::dao_treasury::{
    AavePosition, ChainReader, TokenBalance, TreasuryError, TreasurySnapshot, UniswapPosition,
};
use rust_decimal::{Decimal, dec};

const BASE_CHAIN_ID: i64 = 8453;

pub struct SampleChainReader;

#[async_trait]
impl ChainReader for SampleChainReader {
    async fn read_snapshot(
        &self,
        treasury_address: &str,
    ) -> Result<TreasurySnapshot, TreasuryError> {
        Ok(TreasurySnapshot {
            treasury_address: treasury_address.to_owned(),
            chain_id: BASE_CHAIN_ID,
            snapshot_at: Utc::now(),
            token_balances: tokens(),
            aave_positions: aave(),
            uniswap_positions: uniswap(),
        })
    }
}

fn tokens() -> Vec<TokenBalance> {
    let token = |symbol: &str, name: &str, address: &str, icon: &str, amounts: [Decimal; 3]| {
        let [balance, usd_value, change_24h_pct] = amounts;
        TokenBalance {
            symbol: symbol.to_owned(),
            name: name.to_owned(),
            address: address.to_owned(),
            balance,
            usd_value,
            change_24h_pct,
            icon: icon.to_owned(),
        }
    };
    vec![
        token(
            "ETH",
            "Ethereum",
            "0x0000000000000000000000000000000000000000",
            "⟠",
            [dec!(1247.83), dec!(2847352.45), dec!(2.34)],
        ),
        token(
            "USDC",
            "USD Coin",
            "0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913",
            "💲",
            [dec!(425780.12), dec!(425780.12), dec!(-0.01)],
        ),
        token(
            "cbBTC",
            "Coinbase Wrapped BTC",
            "0xcbB7C0000aB88B473b1f5aFd9ef808440eed33Bf",
            "₿",
            [dec!(12.45), dec!(567845.23), dec!(1.87)],
        ),
    ]
}

fn aave() -> Vec<AavePosition> {
    let position = |symbol: &str, amounts: [Decimal; 4]| {
        let [a_token_balance, usd_value_supplied, supply_apy, borrow_apy] = amounts;
        AavePosition {
            symbol: symbol.to_owned(),
            a_token_balance,
            variable_debt: Decimal::ZERO,
            supply_apy,
            borrow_apy,
            usd_value_supplied,
            usd_value_borrowed: Decimal::ZERO,
        }
    };
    vec![
        position(
            "USDC",
            [dec!(250000), dec!(250000), dec!(0.0423), dec!(0.0612)],
        ),
        position(
            "WETH",
            [dec!(125.5), dec!(286430), dec!(0.0185), dec!(0.0291)],
        ),
    ]
}

fn uniswap() -> Vec<UniswapPosition> {
    vec![
        UniswapPosition {
            position_id: "3014821".to_owned(),
            pool_id: "0xabc123".to_owned(),
            token0_symbol: "WETH".to_owned(),
            token1_symbol: "USDC".to_owned(),
            token0_amount: dec!(3.2),
            token1_amount: dec!(316.96),
            fee_tier_bps: 30,
            tick_lower: -887_220,
            tick_upper: 887_220,
            in_range: false,
            usd_value: dec!(12607.79),
            uncollected_fees_usd: dec!(7.91),
        },
        UniswapPosition {
            position_id: "3014822".to_owned(),
            pool_id: "0xdef456".to_owned(),
            token0_symbol: "USDC".to_owned(),
            token1_symbol: "USDT".to_owned(),
            token0_amount: dec!(7500.25),
            token1_amount: dec!(7499.75),
            fee_tier_bps: 5,
            tick_lower: -100,
            tick_upper: 100,
            in_range: true,
            usd_value: dec!(15000),
            uncollected_fees_usd: dec!(12.34),
        },
    ]
}
