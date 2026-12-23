#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use async_trait::async_trait;
use cyberdyne_application::dao_treasury::overview;
use cyberdyne_domain::dao_treasury::{ChainReader, TreasuryError, TreasurySnapshot};

struct Reader;

#[async_trait]
impl ChainReader for Reader {
    async fn read_snapshot(&self, address: &str) -> Result<TreasurySnapshot, TreasuryError> {
        Ok(TreasurySnapshot {
            treasury_address: address.to_owned(),
            chain_id: 8453,
            snapshot_at: "2026-01-01T00:00:00Z".parse().unwrap(),
            token_balances: Vec::new(),
            aave_positions: Vec::new(),
            uniswap_positions: Vec::new(),
        })
    }
}

#[tokio::test]
async fn the_overview_has_the_snapshot_and_the_holders() {
    let overview = overview(&Reader, Some("0xabc"), 42).await.unwrap();
    assert_eq!(overview.snapshot.treasury_address, "0xabc");
    assert_eq!(overview.holders, 42);
}

#[tokio::test]
async fn without_an_address_there_is_no_overview() {
    for address in [None, Some("")] {
        let result = overview(&Reader, address, 0).await;
        assert_eq!(result, Err(TreasuryError::Unconfigured));
    }
}
