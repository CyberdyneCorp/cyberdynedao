//! Access tokens held by wallets.

use std::collections::HashMap;

use async_trait::async_trait;
use cyberdyne_domain::access::{AccessError, AccessReader, WalletAccess};

/// Reports no access for every wallet it was not told about. Reading the contract is not
/// implemented, and a stand-in must never invent a grant.
#[derive(Default)]
pub struct StaticAccessReader(HashMap<String, WalletAccess>);

impl StaticAccessReader {
    pub fn with_grants(grants: impl IntoIterator<Item = WalletAccess>) -> Self {
        let by_address = |grant: WalletAccess| (grant.address.to_ascii_lowercase(), grant);
        Self(grants.into_iter().map(by_address).collect())
    }
}

#[async_trait]
impl AccessReader for StaticAccessReader {
    async fn read_access(&self, address: &str) -> Result<WalletAccess, AccessError> {
        let known = self.0.get(address).cloned();
        Ok(known.unwrap_or_else(|| WalletAccess::none(address)))
    }
}
