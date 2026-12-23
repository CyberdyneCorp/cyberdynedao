//! What a wallet may do, from the CyberdyneAccessNFT tokens it holds.

use async_trait::async_trait;

use crate::text::quoted;

/// Granted when any token of the wallet grants it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccessTraits {
    pub learning: bool,
    pub frontend: bool,
    pub backend: bool,
    pub blog_creator: bool,
    pub admin: bool,
    pub marketplace: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalletAccess {
    pub address: String,
    pub has_access_nft: bool,
    pub token_count: i64,
    pub traits: AccessTraits,
}

impl WalletAccess {
    /// A wallet without tokens may do nothing.
    pub fn none(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            has_access_nft: false,
            token_count: 0,
            traits: AccessTraits::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AccessError {
    #[error("not a valid EVM address: {}", quoted(.0))]
    InvalidAddress(String),
    /// The chain could not be read.
    #[error("{0}")]
    Unreadable(String),
}

/// `0x` and 40 hexadecimal digits, lowercased so that one wallet has one key.
pub fn normalize_wallet_address(address: &str) -> Result<String, AccessError> {
    let candidate = address.trim();
    let valid = candidate.strip_prefix("0x").is_some_and(|digits| {
        digits.len() == 40 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    if !valid {
        return Err(AccessError::InvalidAddress(address.to_owned()));
    }
    Ok(candidate.to_ascii_lowercase())
}

#[async_trait]
pub trait AccessReader: Send + Sync {
    /// `address` is already normalized.
    async fn read_access(&self, address: &str) -> Result<WalletAccess, AccessError>;
}
