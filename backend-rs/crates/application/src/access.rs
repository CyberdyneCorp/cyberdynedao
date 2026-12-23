//! Looking up what a wallet may do.

use cyberdyne_domain::access::{AccessError, AccessReader, WalletAccess, normalize_wallet_address};

pub async fn wallet_access(
    reader: &dyn AccessReader,
    address: &str,
) -> Result<WalletAccess, AccessError> {
    reader
        .read_access(&normalize_wallet_address(address)?)
        .await
}
