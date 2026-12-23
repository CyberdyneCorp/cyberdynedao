//! Buying products, and acting on what Stripe reports about the payments.

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use cyberdyne_domain::marketplace::{
    License, MarketplaceError, MarketplaceRepository, Order, OrderStatus, PathEnroller,
    PaymentEvent, Product, ProductType,
};
use cyberdyne_domain::notifications::LicenseDelivery;
use rand::Rng;
use rand::rngs::OsRng;
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

const LICENSE_VALIDITY_DAYS: i64 = 365;
/// Without O/0 and I/1, which are easily confused.
const KEY_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub async fn product_for_sale(
    repository: &dyn MarketplaceRepository,
    slug: &str,
) -> Result<Product, MarketplaceError> {
    let product = repository.get_product(slug).await?;
    product.ensure_purchasable()?;
    Ok(product)
}

pub async fn revoke_license(
    repository: &dyn MarketplaceRepository,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<License, MarketplaceError> {
    let mut license = repository.lock_license(id).await?;
    license.revoke(now)?;
    repository.update_license(&license).await?;
    Ok(license)
}

pub enum EventOutcome {
    /// Send the license, if one was issued, then commit: the key exists nowhere else, so an
    /// event whose license could not be sent must be handled again.
    Handled(Option<LicenseDelivery>),
    /// Stripe delivers events more than once. Nothing was done.
    Duplicate,
}

/// Handles a verified event at most once, however often and however concurrently it arrives:
/// recording the event and its effects are one transaction.
pub async fn handle_event(
    repository: &dyn MarketplaceRepository,
    enroller: &dyn PathEnroller,
    event: &PaymentEvent,
    now: DateTime<Utc>,
) -> Result<EventOutcome, MarketplaceError> {
    if !repository.record_event(event, now).await? {
        tracing::info!(id = event.id, "stripe event already processed, skipping");
        return Ok(EventOutcome::Duplicate);
    }
    let delivery = apply_event(repository, enroller, event, now).await?;
    Ok(EventOutcome::Handled(delivery))
}

async fn apply_event(
    repository: &dyn MarketplaceRepository,
    enroller: &dyn PathEnroller,
    event: &PaymentEvent,
    now: DateTime<Utc>,
) -> Result<Option<LicenseDelivery>, MarketplaceError> {
    let object = || object(object(&event.payload, "data")?, "object");
    match event.kind.as_str() {
        "checkout.session.completed" | "checkout.session.async_payment_succeeded" => {
            return complete_order(repository, enroller, object()?, now).await;
        }
        "charge.refunded" => refund_order(repository, object()?, now).await?,
        "checkout.session.async_payment_failed" => fail_order(repository, object()?).await?,
        kind => tracing::info!(id = event.id, kind, "stripe event ignored"),
    }
    Ok(None)
}

/// The order a checkout event is about, unless it was settled before.
async fn pending_order(
    repository: &dyn MarketplaceRepository,
    session: &Value,
) -> Result<Option<Order>, MarketplaceError> {
    let Some(session_id) = text(session, "id")? else {
        tracing::warn!("a checkout event has no session id");
        return Ok(None);
    };
    let Some(order) = repository.lock_order_by_session(session_id).await? else {
        tracing::warn!(session_id, "checkout event for an unknown session");
        return Ok(None);
    };
    if order.status != OrderStatus::Pending {
        tracing::info!(order = %order.id, status = order.status.as_str(), "already settled");
        return Ok(None);
    }
    Ok(Some(order))
}

/// Delayed payment methods complete the checkout unpaid. The order then waits for the event
/// that tells whether the payment arrived.
async fn complete_order(
    repository: &dyn MarketplaceRepository,
    enroller: &dyn PathEnroller,
    session: &Value,
    now: DateTime<Utc>,
) -> Result<Option<LicenseDelivery>, MarketplaceError> {
    let Some(mut order) = pending_order(repository, session).await? else {
        return Ok(None);
    };
    if session["payment_status"] == "unpaid" {
        tracing::info!(order = %order.id, "checkout completed, payment still to come");
        return Ok(None);
    }
    order.mark_paid(text(session, "payment_intent")?.unwrap_or_default(), now)?;
    repository.update_order(&order).await?;
    let product = repository.get_product(&order.product_slug).await?;
    match product.kind {
        ProductType::Service => Ok(None),
        ProductType::Training => {
            enroll_buyer(enroller, &order, &product, now).await?;
            Ok(None)
        }
        ProductType::License => issue_license(repository, &order, product, session, now).await,
    }
}

async fn enroll_buyer(
    enroller: &dyn PathEnroller,
    order: &Order,
    product: &Product,
    now: DateTime<Utc>,
) -> Result<(), MarketplaceError> {
    let Some(path) = &product.linked_learning_path_slug else {
        tracing::warn!(product = product.slug, "training has no learning path");
        return Ok(());
    };
    enroller.enroll(order.user_id, path, now).await?;
    tracing::info!(user = %order.user_id, path, order = %order.id, "enrolled after purchase");
    Ok(())
}

async fn issue_license(
    repository: &dyn MarketplaceRepository,
    order: &Order,
    product: Product,
    session: &Value,
    now: DateTime<Utc>,
) -> Result<Option<LicenseDelivery>, MarketplaceError> {
    let key = new_license_key();
    let expires_at = now + Duration::days(LICENSE_VALIDITY_DAYS);
    let hash = hex::encode(Sha256::digest(&key));
    let license = License::new(order, hash, Some(expires_at), now);
    repository.create_license(&license).await?;

    let email = match text(session, "customer_email")? {
        Some(email) => Some(email),
        None => text(object(session, "customer_details")?, "email")?,
    };
    let Some(email) = email else {
        tracing::warn!(order = %order.id, "license issued, but the event has no customer email");
        return Ok(None);
    };
    Ok(Some(LicenseDelivery {
        to_email: email.to_owned(),
        product_title: product.title,
        plaintext_key: key,
        expires_at: Some(expires_at.to_rfc3339_opts(SecondsFormat::Micros, false)),
    }))
}

async fn refund_order(
    repository: &dyn MarketplaceRepository,
    charge: &Value,
    now: DateTime<Utc>,
) -> Result<(), MarketplaceError> {
    let Some(payment) = text(charge, "payment_intent")? else {
        return Ok(());
    };
    let Some(mut order) = repository.lock_order_by_payment_intent(payment).await? else {
        tracing::warn!(payment_intent = payment, "refund of an unknown payment");
        return Ok(());
    };
    // Stripe sets `refunded` only once the whole charge has been returned.
    if charge["refunded"] == false || order.status != OrderStatus::Paid {
        tracing::info!(order = %order.id, status = order.status.as_str(), "refund changes nothing");
        return Ok(());
    }
    order.mark_refunded()?;
    for mut license in repository.list_licenses(order.user_id).await? {
        if license.order_id == order.id && license.revoked_at.is_none() {
            license.revoke(now)?;
            repository.update_license(&license).await?;
        }
    }
    repository.update_order(&order).await
}

async fn fail_order(
    repository: &dyn MarketplaceRepository,
    session: &Value,
) -> Result<(), MarketplaceError> {
    let Some(mut order) = pending_order(repository, session).await? else {
        return Ok(());
    };
    order.mark_failed()?;
    repository.update_order(&order).await
}

/// Five groups of five characters: 125 random bits.
fn new_license_key() -> String {
    let groups: Vec<String> = (0..5)
        .map(|_| {
            (0..5)
                .map(|_| char::from(KEY_ALPHABET[OsRng.gen_range(0..KEY_ALPHABET.len())]))
                .collect()
        })
        .collect();
    groups.join("-")
}

/// A nested object; missing or null reads as empty. Anything else fails the event, so that
/// Stripe keeps retrying it, rather than passing as handled.
fn object<'a>(parent: &'a Value, name: &'static str) -> Result<&'a Value, MarketplaceError> {
    match parent.get(name) {
        None | Some(Value::Null) => Ok(&Value::Null),
        Some(value @ Value::Object(_)) => Ok(value),
        Some(_) => Err(MarketplaceError::MalformedEvent(name)),
    }
}

/// A string; missing, null or empty reads as `None`.
fn text<'a>(parent: &'a Value, name: &'static str) -> Result<Option<&'a str>, MarketplaceError> {
    match parent.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.as_str()).filter(|text| !text.is_empty())),
        Some(_) => Err(MarketplaceError::MalformedEvent(name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn license_keys_are_easy_to_type_and_unique() {
        let key = new_license_key();
        let groups: Vec<&str> = key.split('-').collect();
        assert_eq!(groups.len(), 5);
        for group in groups {
            assert_eq!(group.len(), 5);
            assert!(group.bytes().all(|byte| KEY_ALPHABET.contains(&byte)));
        }
        assert_ne!(key, new_license_key());
    }
}
