//! Messages sent to people. Delivery is best effort: adapters log failures and never return
//! them, so no request fails because a relay is down.

use async_trait::async_trait;

use crate::leads::Ask;

/// Tells the team about a new ask.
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

/// Gives a buyer the license key they paid for.
#[async_trait]
pub trait LicenseNotifier: Send + Sync {
    async fn license_issued(&self, delivery: &LicenseDelivery);
}
