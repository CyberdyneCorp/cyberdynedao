#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashSet;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_application::marketplace::{
    EventOutcome, handle_event, product_for_sale, revoke_license,
};
use cyberdyne_domain::marketplace::{
    License, MarketplaceError, MarketplaceRepository, Order, OrderStatus, PathEnroller,
    PaymentEvent, Product, ProductStatus, ProductType,
};
use cyberdyne_domain::notifications::LicenseDelivery;
use cyberdyne_domain::storage::StorageError;
use serde_json::{Value, json};
use uuid::Uuid;

const BUYER: Uuid = Uuid::from_u128(7);

#[derive(Default)]
struct State {
    products: Vec<Product>,
    orders: Vec<Order>,
    licenses: Vec<License>,
    events: HashSet<String>,
    enrollments: Vec<(Uuid, String)>,
}

#[derive(Default)]
struct Shop(Mutex<State>);

fn replace<T>(items: &mut [T], new: &T, same: impl Fn(&T) -> bool)
where
    T: Clone,
{
    *items.iter_mut().find(|item| same(item)).unwrap() = new.clone();
}

#[async_trait]
impl MarketplaceRepository for Shop {
    async fn list_products(
        &self,
        _: Option<&str>,
        _: Option<&str>,
    ) -> Result<Vec<Product>, MarketplaceError> {
        Ok(self.0.lock().unwrap().products.clone())
    }

    async fn get_product(&self, slug: &str) -> Result<Product, MarketplaceError> {
        let state = self.0.lock().unwrap();
        let found = state.products.iter().find(|product| product.slug == slug);
        found
            .cloned()
            .ok_or_else(|| MarketplaceError::ProductNotFound(slug.to_owned()))
    }

    async fn create_order(&self, order: &Order) -> Result<(), MarketplaceError> {
        self.0.lock().unwrap().orders.push(order.clone());
        Ok(())
    }

    async fn update_order(&self, order: &Order) -> Result<(), MarketplaceError> {
        replace(&mut self.0.lock().unwrap().orders, order, |o| {
            o.id == order.id
        });
        Ok(())
    }

    async fn lock_order_by_session(
        &self,
        session_id: &str,
    ) -> Result<Option<Order>, MarketplaceError> {
        let state = self.0.lock().unwrap();
        let mut orders = state.orders.iter();
        Ok(orders
            .find(|order| order.stripe_checkout_session_id == session_id)
            .cloned())
    }

    async fn lock_order_by_payment_intent(
        &self,
        payment_intent_id: &str,
    ) -> Result<Option<Order>, MarketplaceError> {
        let state = self.0.lock().unwrap();
        let mut orders = state.orders.iter();
        Ok(orders
            .find(|order| order.stripe_payment_intent_id.as_deref() == Some(payment_intent_id))
            .cloned())
    }

    async fn list_orders(&self, _: Uuid) -> Result<Vec<Order>, MarketplaceError> {
        Ok(self.0.lock().unwrap().orders.clone())
    }

    async fn create_license(&self, license: &License) -> Result<(), MarketplaceError> {
        self.0.lock().unwrap().licenses.push(license.clone());
        Ok(())
    }

    async fn update_license(&self, license: &License) -> Result<(), MarketplaceError> {
        replace(&mut self.0.lock().unwrap().licenses, license, |l| {
            l.id == license.id
        });
        Ok(())
    }

    async fn lock_license(&self, id: Uuid) -> Result<License, MarketplaceError> {
        let state = self.0.lock().unwrap();
        let found = state.licenses.iter().find(|license| license.id == id);
        found.cloned().ok_or(MarketplaceError::LicenseNotFound(id))
    }

    async fn list_licenses(&self, _: Uuid) -> Result<Vec<License>, MarketplaceError> {
        Ok(self.0.lock().unwrap().licenses.clone())
    }

    async fn record_event(
        &self,
        event: &PaymentEvent,
        _: DateTime<Utc>,
    ) -> Result<bool, MarketplaceError> {
        Ok(self.0.lock().unwrap().events.insert(event.id.clone()))
    }
}

#[async_trait]
impl PathEnroller for Shop {
    async fn enroll(
        &self,
        user_id: Uuid,
        path_slug: &str,
        _: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let mut state = self.0.lock().unwrap();
        state.enrollments.push((user_id, path_slug.to_owned()));
        Ok(())
    }
}

fn now() -> DateTime<Utc> {
    "2026-06-15T12:00:00Z".parse().unwrap()
}

fn product(slug: &str, kind: ProductType) -> Product {
    Product {
        slug: slug.to_owned(),
        kind,
        title: "Item".to_owned(),
        description_md: String::new(),
        price_cents: 29_900,
        currency: "USD".to_owned(),
        duration_label: String::new(),
        features: Vec::new(),
        category: String::new(),
        subcategory: None,
        image_url: String::new(),
        popular: false,
        status: ProductStatus::Available,
        stripe_price_id: Some("price_x".to_owned()),
        linked_learning_path_slug: (kind == ProductType::Training)
            .then(|| "blockchain-developer".to_owned()),
    }
}

/// A shop with one pending order, for session `cs_1`.
async fn ordered(kind: ProductType) -> Shop {
    let shop = Shop::default();
    let product = product("item", kind);
    let order = Order::new(BUYER, &product, "cs_1", now()).unwrap();
    shop.0.lock().unwrap().products.push(product);
    shop.create_order(&order).await.unwrap();
    shop
}

fn event(id: &str, kind: &str, object: Value) -> PaymentEvent {
    PaymentEvent {
        id: id.to_owned(),
        kind: kind.to_owned(),
        payload: json!({ "id": id, "type": kind, "data": { "object": object } }),
    }
}

fn completed(id: &str, session: &str) -> PaymentEvent {
    let object = json!({ "id": session, "payment_intent": "pi_1", "customer_email": "a@x.io" });
    event(id, "checkout.session.completed", object)
}

impl Shop {
    async fn handle(&self, event: &PaymentEvent) -> Result<EventOutcome, MarketplaceError> {
        handle_event(self, self, event, now()).await
    }

    /// Handles an event that must be new, and returns the license to deliver.
    async fn deliver(&self, event: &PaymentEvent) -> Option<LicenseDelivery> {
        match self.handle(event).await.unwrap() {
            EventOutcome::Handled(delivery) => delivery,
            EventOutcome::Duplicate => panic!("the event was new"),
        }
    }

    fn order(&self) -> Order {
        self.0.lock().unwrap().orders[0].clone()
    }

    fn licenses(&self) -> Vec<License> {
        self.0.lock().unwrap().licenses.clone()
    }
}

#[tokio::test]
async fn only_known_purchasable_products_are_for_sale() {
    let shop = Shop::default();
    let service = product("svc", ProductType::Service);
    let training = product("train", ProductType::Training);
    shop.0.lock().unwrap().products = vec![service, training];
    assert!(product_for_sale(&shop, "train").await.is_ok());
    assert!(matches!(
        product_for_sale(&shop, "svc").await,
        Err(MarketplaceError::NotForSale(_))
    ));
    assert!(matches!(
        product_for_sale(&shop, "nope").await,
        Err(MarketplaceError::ProductNotFound(_))
    ));
}

#[tokio::test]
async fn a_paid_training_enrolls_the_buyer() {
    let shop = ordered(ProductType::Training).await;
    assert!(shop.deliver(&completed("evt_1", "cs_1")).await.is_none());
    assert_eq!(shop.order().status, OrderStatus::Paid);
    let enrollments = shop.0.lock().unwrap().enrollments.clone();
    assert_eq!(enrollments, [(BUYER, "blockchain-developer".to_owned())]);
    assert!(shop.licenses().is_empty());
}

#[tokio::test]
async fn a_training_without_a_path_is_only_paid() {
    let shop = ordered(ProductType::Training).await;
    shop.0.lock().unwrap().products[0].linked_learning_path_slug = None;
    shop.deliver(&completed("evt_1", "cs_1")).await;
    assert_eq!(shop.order().status, OrderStatus::Paid);
    assert!(shop.0.lock().unwrap().enrollments.is_empty());
}

#[tokio::test]
async fn a_paid_license_is_issued_and_delivered() {
    let shop = ordered(ProductType::License).await;
    let delivery = shop.deliver(&completed("evt_1", "cs_1")).await.unwrap();
    assert_eq!(shop.order().status, OrderStatus::Paid);
    assert_eq!(delivery.to_email, "a@x.io");
    assert_eq!(delivery.product_title, "Item");
    assert_eq!(
        delivery.expires_at.as_deref(),
        Some("2027-06-15T12:00:00.000000+00:00")
    );
    let [license] = &shop.licenses()[..] else {
        panic!("expected one license");
    };
    assert_eq!(license.order_id, shop.order().id);
    // Only a hash is stored.
    assert_eq!(license.key_hash.len(), 64);
    assert!(!license.key_hash.contains(&delivery.plaintext_key));
}

#[tokio::test]
async fn the_buyers_address_may_be_in_the_customer_details() {
    let shop = ordered(ProductType::License).await;
    let object = json!({
        "id": "cs_1", "customer_email": null, "customer_details": { "email": "b@x.io" },
    });
    let paid = event("evt_1", "checkout.session.completed", object);
    assert_eq!(shop.deliver(&paid).await.unwrap().to_email, "b@x.io");
}

#[tokio::test]
async fn a_license_without_an_address_is_still_issued() {
    let shop = ordered(ProductType::License).await;
    let paid = event(
        "evt_1",
        "checkout.session.completed",
        json!({ "id": "cs_1" }),
    );
    assert!(shop.deliver(&paid).await.is_none());
    assert_eq!(shop.licenses().len(), 1);
}

#[tokio::test]
async fn a_repeated_event_does_nothing() {
    let shop = ordered(ProductType::License).await;
    let paid = completed("evt_1", "cs_1");
    assert!(shop.deliver(&paid).await.is_some());
    let again = shop.handle(&paid).await.unwrap();
    assert!(matches!(again, EventOutcome::Duplicate));
    assert_eq!(shop.licenses().len(), 1);
}

#[tokio::test]
async fn a_second_payment_event_for_an_order_changes_nothing() {
    let shop = ordered(ProductType::License).await;
    shop.deliver(&completed("evt_1", "cs_1")).await;
    assert!(shop.deliver(&completed("evt_2", "cs_1")).await.is_none());
    assert_eq!(shop.order().status, OrderStatus::Paid);
    assert_eq!(shop.licenses().len(), 1);
}

fn checkout(id: &str, outcome: &str, payment_status: &str) -> PaymentEvent {
    let object = json!({
        "id": "cs_1", "payment_status": payment_status, "payment_intent": "pi_1",
        "customer_email": "a@x.io",
    });
    event(id, &format!("checkout.session.{outcome}"), object)
}

#[tokio::test]
async fn an_unpaid_checkout_waits_for_the_payment() {
    let shop = ordered(ProductType::License).await;
    let unpaid = checkout("evt_1", "completed", "unpaid");
    assert!(shop.deliver(&unpaid).await.is_none());
    assert_eq!(shop.order().status, OrderStatus::Pending);
    assert!(shop.licenses().is_empty());

    let arrived = checkout("evt_2", "async_payment_succeeded", "paid");
    assert!(shop.deliver(&arrived).await.is_some());
    assert_eq!(shop.order().status, OrderStatus::Paid);
    assert_eq!(shop.licenses().len(), 1);
}

#[tokio::test]
async fn a_failed_delayed_payment_fails_the_order() {
    // Regression: the order was looked up by a payment it did not know yet.
    let shop = ordered(ProductType::License).await;
    shop.deliver(&checkout("evt_1", "completed", "unpaid"))
        .await;
    let failed = checkout("evt_2", "async_payment_failed", "unpaid");
    shop.deliver(&failed).await;
    assert_eq!(shop.order().status, OrderStatus::Failed);
    assert!(shop.licenses().is_empty());
}

#[tokio::test]
async fn a_partial_refund_keeps_the_license_and_a_repeated_one_changes_nothing() {
    let shop = ordered(ProductType::License).await;
    shop.deliver(&completed("evt_1", "cs_1")).await;
    let refund = |id, whole: bool| {
        let charge = json!({ "id": "ch_1", "payment_intent": "pi_1", "refunded": whole });
        event(id, "charge.refunded", charge)
    };
    shop.deliver(&refund("evt_2", false)).await;
    assert_eq!(shop.order().status, OrderStatus::Paid);
    assert_eq!(shop.licenses()[0].revoked_at, None);
    for id in ["evt_3", "evt_4"] {
        shop.deliver(&refund(id, true)).await;
        assert_eq!(shop.order().status, OrderStatus::Refunded);
        assert!(shop.licenses()[0].revoked_at.is_some());
    }
}

#[tokio::test]
async fn a_refund_marks_the_order_and_revokes_only_its_license() {
    let shop = ordered(ProductType::License).await;
    shop.deliver(&completed("evt_1", "cs_1")).await;
    let other_order = Order {
        id: Uuid::new_v4(),
        ..shop.order()
    };
    let other = License::new(&other_order, "h".to_owned(), None, now());
    shop.create_license(&other).await.unwrap();

    let refund = event(
        "evt_2",
        "charge.refunded",
        json!({ "id": "ch_1", "payment_intent": "pi_1" }),
    );
    shop.deliver(&refund).await;
    assert_eq!(shop.order().status, OrderStatus::Refunded);
    let revoked: Vec<bool> = shop
        .licenses()
        .iter()
        .map(|l| l.revoked_at.is_some())
        .collect();
    assert_eq!(revoked, [true, false]);
}

#[tokio::test]
async fn events_about_unknown_payments_change_nothing() {
    let shop = ordered(ProductType::License).await;
    for event in [
        completed("evt_1", "cs_orphan"),
        event("evt_2", "checkout.session.completed", json!({})),
        event(
            "evt_3",
            "charge.refunded",
            json!({ "payment_intent": "pi_orphan" }),
        ),
        event("evt_4", "charge.refunded", json!({})),
        event("evt_5", "customer.created", json!({ "id": "cus_1" })),
    ] {
        assert!(shop.deliver(&event).await.is_none());
    }
    assert_eq!(shop.order().status, OrderStatus::Pending);
}

#[tokio::test]
async fn a_malformed_event_fails_so_that_it_is_retried() {
    let shop = ordered(ProductType::License).await;
    let malformed = event("evt_1", "checkout.session.completed", json!("text"));
    assert!(matches!(
        shop.handle(&malformed).await,
        Err(MarketplaceError::MalformedEvent("object"))
    ));
}

#[tokio::test]
async fn revoking_a_license() {
    let shop = ordered(ProductType::License).await;
    let license = License::new(&shop.order(), "h".to_owned(), None, now());
    shop.create_license(&license).await.unwrap();
    let revoked = revoke_license(&shop, license.id, now()).await.unwrap();
    assert_eq!(revoked.revoked_at, Some(now()));
    assert_eq!(shop.licenses(), [revoked]);
    assert!(matches!(
        revoke_license(&shop, license.id, now()).await,
        Err(MarketplaceError::AlreadyRevoked(_))
    ));
}
