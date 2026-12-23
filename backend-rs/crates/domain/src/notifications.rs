//! Messages sent to people.

use async_trait::async_trait;

use crate::leads::Ask;

/// Tells the team about a new ask. Best effort: failures are only logged, so that no ask is
/// refused because a relay is down.
#[async_trait]
pub trait AskNotifier: Send + Sync {
    async fn ask_received(&self, ask: &Ask);
}

#[derive(Debug, Clone)]
pub struct LicenseDelivery {
    pub to_email: String,
    pub product_title: String,
    /// Stored nowhere else in the clear.
    pub plaintext_key: String,
    /// ISO 8601, or `None` for a perpetual license.
    pub expires_at: Option<String>,
}

#[derive(Debug, thiserror::Error)]
#[error("the license email could not be sent")]
pub struct UndeliveredLicense;

/// Gives a buyer the license key they paid for. The message is the key's only copy, so its loss
/// must be noticed.
#[async_trait]
pub trait LicenseNotifier: Send + Sync {
    async fn license_issued(&self, delivery: &LicenseDelivery) -> Result<(), UndeliveredLicense>;
}
