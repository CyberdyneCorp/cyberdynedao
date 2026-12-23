#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, Duration, Utc};
use cyberdyne_domain::marketplace::{
    License, MarketplaceError, Order, OrderStatus, Product, ProductStatus, ProductType,
};
use uuid::Uuid;

fn now() -> DateTime<Utc> {
    "2026-06-15T12:00:00Z".parse().unwrap()
}

fn product(kind: ProductType, status: ProductStatus, price_id: Option<&str>) -> Product {
    Product {
        slug: "item".to_owned(),
        kind,
        title: "Item".to_owned(),
        description_md: String::new(),
        price_cents: 249_900,
        currency: "USD".to_owned(),
        duration_label: "1 year".to_owned(),
        features: Vec::new(),
        category: "Licenses".to_owned(),
        subcategory: None,
        image_url: String::new(),
        popular: false,
        status,
        stripe_price_id: price_id.map(str::to_owned),
        linked_learning_path_slug: None,
    }
}

fn order() -> Order {
    let license = product(
        ProductType::License,
        ProductStatus::Available,
        Some("price_y"),
    );
    Order::new(Uuid::new_v4(), &license, "cs_1", now()).unwrap()
}

#[test]
fn trainings_and_licenses_need_a_stripe_price() {
    use ProductType::{License, Service, Training};
    for (kind, price, valid) in [
        (Training, None, false),
        (License, None, false),
        (License, Some(""), false),
        (Training, Some("price_x"), true),
        (Service, None, true),
    ] {
        let result = product(kind, ProductStatus::Available, price).validated();
        assert_eq!(result.is_ok(), valid, "{kind:?} {price:?}");
    }
    let error = product(Training, ProductStatus::Available, None)
        .validated()
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "product item: training requires stripe_price_id"
    );
}

#[test]
fn only_available_and_beta_products_other_than_services_can_be_bought() {
    use ProductStatus::{Available, Beta, ComingSoon, Retired};
    use ProductType::{License, Service, Training};
    for (kind, status, refusal) in [
        (Training, Available, None),
        (License, Beta, None),
        (
            Service,
            Available,
            Some("product item is a service — use lead capture instead"),
        ),
        (
            License,
            ComingSoon,
            Some("product item is not purchasable (status=coming_soon)"),
        ),
        (
            License,
            Retired,
            Some("product item is not purchasable (status=retired)"),
        ),
    ] {
        let product = product(kind, status, Some("price_x"));
        assert_eq!(product.is_purchasable(), refusal.is_none());
        let error = product.ensure_purchasable().err().map(|e| e.to_string());
        assert_eq!(error.as_deref(), refusal);
        let ordered = Order::new(Uuid::nil(), &product, "cs_x", now());
        assert_eq!(ordered.is_ok(), refusal.is_none());
    }
}

#[test]
fn a_new_order_is_pending_and_copies_the_price() {
    let order = order();
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!((order.amount_cents, order.paid_at), (249_900, None));
    assert_eq!(order.stripe_payment_intent_id, None);
}

#[test]
fn orders_are_paid_then_refunded() {
    let mut order = order();
    order.mark_paid("pi_abc", now()).unwrap();
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(order.paid_at, Some(now()));
    assert_eq!(order.stripe_payment_intent_id.as_deref(), Some("pi_abc"));
    order.mark_refunded().unwrap();
    assert_eq!(order.status, OrderStatus::Refunded);
}

#[test]
fn a_pending_order_can_fail() {
    let mut order = order();
    order.mark_failed().unwrap();
    assert_eq!(order.status, OrderStatus::Failed);
}

#[test]
fn a_pending_order_cannot_be_refunded() {
    let mut order = order();
    assert!(matches!(
        order.mark_refunded(),
        Err(MarketplaceError::InvalidTransition { .. })
    ));
    assert_eq!(order.status, OrderStatus::Pending);
}

#[test]
fn an_order_cannot_be_paid_twice() {
    let mut order = order();
    order.mark_paid("pi_abc", now()).unwrap();
    let error = order.mark_paid("pi_xyz", now()).unwrap_err();
    let expected = format!("cannot transition order {} from paid to paid", order.id);
    assert_eq!(error.to_string(), expected);
    assert_eq!(order.stripe_payment_intent_id.as_deref(), Some("pi_abc"));
}

#[test]
fn licenses_are_active_until_they_expire() {
    let license = |expiry| License::new(&order(), "h".to_owned(), expiry, now());
    assert!(license(None).is_active(now()));
    assert!(license(Some(now() + Duration::days(10))).is_active(now()));
    assert!(!license(Some(now() - Duration::days(1))).is_active(now()));
    assert!(!license(Some(now())).is_active(now()));
}

#[test]
fn a_revoked_license_is_inactive_and_cannot_be_revoked_again() {
    let mut license = License::new(&order(), "h".to_owned(), None, now());
    license.revoke(now()).unwrap();
    assert!(!license.is_active(now()));
    assert_eq!(license.revoked_at, Some(now()));
    let error = license.revoke(now()).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("license {} already revoked", license.id)
    );
}
