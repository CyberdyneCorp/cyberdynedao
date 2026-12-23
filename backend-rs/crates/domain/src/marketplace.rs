//! Products, orders, licenses, and the payment events that move them.
//!
//! Three kinds of product behave differently: services route to lead capture and are never
//! charged, trainings enroll the buyer in a learning path, and licenses issue a key.
//! Money is integer cents.

use std::fmt;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::storage::StorageError;
use crate::text::quoted;
use crate::text_enum;

text_enum!(ProductType { Service = "service", Training = "training", License = "license" });
text_enum!(ProductStatus {
    Available = "available",
    Beta = "beta",
    ComingSoon = "coming_soon",
    Retired = "retired",
});
text_enum!(OrderStatus {
    Pending = "pending",
    Paid = "paid",
    Refunded = "refunded",
    Failed = "failed",
});

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub slug: String,
    pub kind: ProductType,
    pub title: String,
    pub description_md: String,
    pub price_cents: i32,
    pub currency: String,
    pub duration_label: String,
    pub features: Vec<String>,
    pub category: String,
    pub subcategory: Option<String>,
    pub image_url: String,
    pub popular: bool,
    pub status: ProductStatus,
    /// Everything but a service has one.
    pub stripe_price_id: Option<String>,
    /// What buying a training enrolls in.
    pub linked_learning_path_slug: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: Uuid,
    pub user_id: Uuid,
    pub product_slug: String,
    pub amount_cents: i32,
    pub currency: String,
    pub stripe_checkout_session_id: String,
    pub stripe_payment_intent_id: Option<String>,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
    pub paid_at: Option<DateTime<Utc>>,
}

/// Only the key's hash is kept. The key itself exists once, in the email to the buyer.
#[derive(Debug, Clone, PartialEq)]
pub struct License {
    pub id: Uuid,
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub product_slug: String,
    pub key_hash: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, thiserror::Error)]
pub enum MarketplaceError {
    #[error("no product with slug={}", quoted(.0))]
    ProductNotFound(String),
    #[error("no license with id={0}")]
    LicenseNotFound(Uuid),
    #[error("{0}")]
    InvalidProduct(String),
    #[error("{0}")]
    NotForSale(String),
    #[error("cannot transition order {order} from {} to {}", from.as_str(), to.as_str())]
    InvalidTransition {
        order: Uuid,
        from: OrderStatus,
        to: OrderStatus,
    },
    #[error("license {0} already revoked")]
    AlreadyRevoked(Uuid),
    /// A trusted event whose field has the wrong type.
    #[error("malformed payment event: unexpected type for {0}")]
    MalformedEvent(&'static str),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl Product {
    pub fn validated(self) -> Result<Self, MarketplaceError> {
        let needs_price = self.kind != ProductType::Service;
        if needs_price
            && self
                .stripe_price_id
                .as_deref()
                .unwrap_or_default()
                .is_empty()
        {
            return Err(MarketplaceError::InvalidProduct(format!(
                "product {}: {} requires stripe_price_id",
                self.slug,
                self.kind.as_str()
            )));
        }
        Ok(self)
    }

    pub fn is_purchasable(&self) -> bool {
        self.kind != ProductType::Service
            && matches!(self.status, ProductStatus::Available | ProductStatus::Beta)
    }

    pub fn ensure_purchasable(&self) -> Result<(), MarketplaceError> {
        if self.is_purchasable() {
            return Ok(());
        }
        let slug = &self.slug;
        Err(MarketplaceError::NotForSale(match self.kind {
            ProductType::Service => {
                format!("product {slug} is a service — use lead capture instead")
            }
            _ => format!(
                "product {slug} is not purchasable (status={})",
                self.status.as_str()
            ),
        }))
    }
}

impl Order {
    /// A pending order; the payment event finds it by its checkout session.
    pub fn new(
        user_id: Uuid,
        product: &Product,
        checkout_session_id: &str,
        now: DateTime<Utc>,
    ) -> Result<Self, MarketplaceError> {
        product.ensure_purchasable()?;
        Ok(Self {
            id: Uuid::new_v4(),
            user_id,
            product_slug: product.slug.clone(),
            amount_cents: product.price_cents,
            currency: product.currency.clone(),
            stripe_checkout_session_id: checkout_session_id.to_owned(),
            stripe_payment_intent_id: None,
            status: OrderStatus::Pending,
            created_at: now,
            paid_at: None,
        })
    }

    pub fn mark_paid(
        &mut self,
        payment_intent_id: &str,
        now: DateTime<Utc>,
    ) -> Result<(), MarketplaceError> {
        self.transition(OrderStatus::Paid)?;
        self.stripe_payment_intent_id = Some(payment_intent_id.to_owned());
        self.paid_at = Some(now);
        Ok(())
    }

    pub fn mark_failed(&mut self) -> Result<(), MarketplaceError> {
        self.transition(OrderStatus::Failed)
    }

    pub fn mark_refunded(&mut self) -> Result<(), MarketplaceError> {
        self.transition(OrderStatus::Refunded)
    }

    fn transition(&mut self, to: OrderStatus) -> Result<(), MarketplaceError> {
        use OrderStatus::{Failed, Paid, Pending, Refunded};
        if !matches!(
            (self.status, to),
            (Pending, Paid | Failed) | (Paid, Refunded)
        ) {
            return Err(MarketplaceError::InvalidTransition {
                order: self.id,
                from: self.status,
                to,
            });
        }
        self.status = to;
        Ok(())
    }
}

impl License {
    pub fn new(
        order: &Order,
        key_hash: String,
        expires_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            order_id: order.id,
            user_id: order.user_id,
            product_slug: order.product_slug.clone(),
            key_hash,
            issued_at: now,
            expires_at,
            revoked_at: None,
        }
    }

    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && self.expires_at.is_none_or(|expiry| expiry > now)
    }

    pub fn revoke(&mut self, now: DateTime<Utc>) -> Result<(), MarketplaceError> {
        if self.revoked_at.is_some() {
            return Err(MarketplaceError::AlreadyRevoked(self.id));
        }
        self.revoked_at = Some(now);
        Ok(())
    }
}

/// Where the browser goes to pay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutSession {
    pub session_id: String,
    pub url: String,
}

/// A payment event whose origin was verified.
///
/// The payload holds personal data, so it must not be logged; `Debug` leaves it out.
#[derive(Clone, PartialEq)]
pub struct PaymentEvent {
    pub id: String,
    pub kind: String,
    pub payload: Value,
}

impl fmt::Debug for PaymentEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PaymentEvent")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CheckoutError {
    #[error("STRIPE_SECRET_KEY is set but empty")]
    Unconfigured,
    #[error("stripe checkout failed: {0}")]
    Failed(String),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WebhookError {
    /// Not proven to come from Stripe, or not an event.
    #[error("{0}")]
    Rejected(&'static str),
    #[error("STRIPE_WEBHOOK_SECRET is set but empty")]
    Unconfigured,
    /// Correctly signed, yet unreadable.
    #[error("unreadable stripe event: {0}")]
    Unreadable(String),
}

#[async_trait]
pub trait CheckoutGateway: Send + Sync {
    async fn create_session(
        &self,
        product: &Product,
        user_id: Uuid,
        success_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession, CheckoutError>;
}

pub trait WebhookVerifier: Send + Sync {
    fn verify(
        &self,
        body: &[u8],
        signature: &str,
        now: DateTime<Utc>,
    ) -> Result<PaymentEvent, WebhookError>;
}

/// The part of the learning context that a paid training needs.
#[async_trait]
pub trait PathEnroller: Send + Sync {
    /// Does nothing when the user is already enrolled.
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError>;
}

/// `lock_…` reads keep the row to this transaction until it ends, so that two events about one
/// order, or two revocations of one license, are handled one after the other.
#[async_trait]
pub trait MarketplaceRepository: Send + Sync {
    /// In display order. Empty filters are ignored.
    async fn list_products(
        &self,
        category: Option<&str>,
        kind: Option<&str>,
    ) -> Result<Vec<Product>, MarketplaceError>;
    async fn get_product(&self, slug: &str) -> Result<Product, MarketplaceError>;

    async fn create_order(&self, order: &Order) -> Result<(), MarketplaceError>;
    /// Saves the status and payment of an existing order.
    async fn update_order(&self, order: &Order) -> Result<(), MarketplaceError>;
    async fn lock_order_by_session(
        &self,
        session_id: &str,
    ) -> Result<Option<Order>, MarketplaceError>;
    async fn lock_order_by_payment_intent(
        &self,
        payment_intent_id: &str,
    ) -> Result<Option<Order>, MarketplaceError>;
    /// Newest first.
    async fn list_orders(&self, user_id: Uuid) -> Result<Vec<Order>, MarketplaceError>;

    async fn create_license(&self, license: &License) -> Result<(), MarketplaceError>;
    /// Saves the revocation of an existing license.
    async fn update_license(&self, license: &License) -> Result<(), MarketplaceError>;
    async fn lock_license(&self, id: Uuid) -> Result<License, MarketplaceError>;
    /// Newest first.
    async fn list_licenses(&self, user_id: Uuid) -> Result<Vec<License>, MarketplaceError>;

    /// Remembers the event, without personal data. `false` when it was already handled; while
    /// another transaction is handling it, waits for the outcome.
    async fn record_event(
        &self,
        event: &PaymentEvent,
        now: DateTime<Utc>,
    ) -> Result<bool, MarketplaceError>;
}
