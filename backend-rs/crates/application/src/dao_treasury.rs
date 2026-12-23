//! The overview behind the DAO screens.

use cyberdyne_domain::dao_treasury::{ChainReader, DaoOverview, TreasuryError};

pub async fn overview(
    reader: &dyn ChainReader,
    treasury_address: Option<&str>,
    holders: i64,
) -> Result<DaoOverview, TreasuryError> {
    let address = treasury_address
        .filter(|address| !address.is_empty())
        .ok_or(TreasuryError::Unconfigured)?;
    let snapshot = reader.read_snapshot(address).await?;
    Ok(DaoOverview { snapshot, holders })
}
