mod redaction;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::marketplace::{
    License, MarketplaceError, MarketplaceRepository, Order, PaymentEvent, Product,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use super::{json_text, known};
use crate::database::UnitOfWork;

pub struct PgMarketplaceRepository(pub UnitOfWork);

#[derive(FromRow)]
struct ProductRow {
    slug: String,
    r#type: String,
    title: String,
    description_md: String,
    price_cents: i32,
    currency: String,
    duration_label: String,
    features: Json<Vec<String>>,
    category: String,
    subcategory: Option<String>,
    image_url: String,
    popular: bool,
    status: String,
    stripe_price_id: Option<String>,
    linked_learning_path_slug: Option<String>,
}

#[derive(FromRow)]
struct OrderRow {
    id: Uuid,
    user_id: Uuid,
    product_slug: String,
    amount_cents: i32,
    currency: String,
    stripe_checkout_session_id: String,
    stripe_payment_intent_id: Option<String>,
    status: String,
    created_at: DateTime<Utc>,
    paid_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct LicenseRow {
    id: Uuid,
    order_id: Uuid,
    user_id: Uuid,
    product_slug: String,
    key_hash: String,
    issued_at: DateTime<Utc>,
    expires_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
}

impl TryFrom<ProductRow> for Product {
    type Error = MarketplaceError;

    fn try_from(row: ProductRow) -> Result<Self, MarketplaceError> {
        Self {
            kind: known(&row.r#type)?,
            status: known(&row.status)?,
            slug: row.slug,
            title: row.title,
            description_md: row.description_md,
            price_cents: row.price_cents,
            currency: row.currency,
            duration_label: row.duration_label,
            features: row.features.0,
            category: row.category,
            subcategory: row.subcategory,
            image_url: row.image_url,
            popular: row.popular,
            stripe_price_id: row.stripe_price_id,
            linked_learning_path_slug: row.linked_learning_path_slug,
        }
        .validated()
    }
}

impl TryFrom<OrderRow> for Order {
    type Error = MarketplaceError;

    fn try_from(row: OrderRow) -> Result<Self, MarketplaceError> {
        Ok(Self {
            status: known(&row.status)?,
            id: row.id,
            user_id: row.user_id,
            product_slug: row.product_slug,
            amount_cents: row.amount_cents,
            currency: row.currency,
            stripe_checkout_session_id: row.stripe_checkout_session_id,
            stripe_payment_intent_id: row.stripe_payment_intent_id,
            created_at: row.created_at,
            paid_at: row.paid_at,
        })
    }
}

impl From<LicenseRow> for License {
    fn from(row: LicenseRow) -> Self {
        Self {
            id: row.id,
            order_id: row.order_id,
            user_id: row.user_id,
            product_slug: row.product_slug,
            key_hash: row.key_hash,
            issued_at: row.issued_at,
            expires_at: row.expires_at,
            revoked_at: row.revoked_at,
        }
    }
}

type Query<'q> = sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments>;
type QueryAs<'q, T> = sqlx::query::QueryAs<'q, sqlx::Postgres, T, sqlx::postgres::PgArguments>;

impl PgMarketplaceRepository {
    async fn execute(&self, query: Query<'_>) -> Result<u64, StorageError> {
        let done = self.0.run(async |db| query.execute(db).await).await?;
        Ok(done.rows_affected())
    }

    /// Fails rather than guess when several orders match: money moves on the answer.
    async fn at_most_one(
        &self,
        query: QueryAs<'_, OrderRow>,
    ) -> Result<Option<Order>, MarketplaceError> {
        let mut rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        if rows.len() > 1 {
            return Err(StorageError::new("several orders share one payment").into());
        }
        rows.pop().map(Order::try_from).transpose()
    }
}

#[async_trait]
impl MarketplaceRepository for PgMarketplaceRepository {
    async fn list_products(
        &self,
        category: Option<&str>,
        kind: Option<&str>,
    ) -> Result<Vec<Product>, MarketplaceError> {
        let query = sqlx::query_as::<_, ProductRow>(
            "SELECT * FROM marketplace_products
             WHERE ($1::text IS NULL OR category = $1) AND ($2::text IS NULL OR type = $2)
             ORDER BY sort_order, slug",
        )
        .bind(category.filter(|text| !text.is_empty()))
        .bind(kind.filter(|text| !text.is_empty()));
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(Product::try_from).collect()
    }

    async fn get_product(&self, slug: &str) -> Result<Product, MarketplaceError> {
        let query =
            sqlx::query_as::<_, ProductRow>("SELECT * FROM marketplace_products WHERE slug = $1")
                .bind(slug);
        self.0
            .run(async |db| query.fetch_optional(db).await)
            .await?
            .ok_or_else(|| MarketplaceError::ProductNotFound(slug.to_owned()))?
            .try_into()
    }

    async fn create_order(&self, order: &Order) -> Result<(), MarketplaceError> {
        let query = sqlx::query(
            "INSERT INTO marketplace_orders (id, user_id, product_slug, amount_cents, currency,
                    stripe_checkout_session_id, stripe_payment_intent_id, status, created_at,
                    paid_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(order.id)
        .bind(order.user_id)
        .bind(&order.product_slug)
        .bind(order.amount_cents)
        .bind(&order.currency)
        .bind(&order.stripe_checkout_session_id)
        .bind(&order.stripe_payment_intent_id)
        .bind(order.status.as_str())
        .bind(order.created_at)
        .bind(order.paid_at);
        self.execute(query).await?;
        Ok(())
    }

    async fn update_order(&self, order: &Order) -> Result<(), MarketplaceError> {
        let query = sqlx::query(
            "UPDATE marketplace_orders
             SET stripe_payment_intent_id = $2, status = $3, paid_at = $4 WHERE id = $1",
        )
        .bind(order.id)
        .bind(&order.stripe_payment_intent_id)
        .bind(order.status.as_str())
        .bind(order.paid_at);
        self.execute(query).await?;
        Ok(())
    }

    async fn lock_order_by_session(
        &self,
        session_id: &str,
    ) -> Result<Option<Order>, MarketplaceError> {
        let query = sqlx::query_as(
            "SELECT * FROM marketplace_orders WHERE stripe_checkout_session_id = $1 FOR UPDATE",
        );
        self.at_most_one(query.bind(session_id)).await
    }

    async fn lock_order_by_payment_intent(
        &self,
        payment_intent_id: &str,
    ) -> Result<Option<Order>, MarketplaceError> {
        let query = sqlx::query_as(
            "SELECT * FROM marketplace_orders WHERE stripe_payment_intent_id = $1 FOR UPDATE",
        );
        self.at_most_one(query.bind(payment_intent_id)).await
    }

    async fn list_orders(&self, user_id: Uuid) -> Result<Vec<Order>, MarketplaceError> {
        let query = sqlx::query_as::<_, OrderRow>(
            "SELECT * FROM marketplace_orders WHERE user_id = $1 ORDER BY created_at DESC",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        rows.into_iter().map(Order::try_from).collect()
    }

    async fn create_license(&self, license: &License) -> Result<(), MarketplaceError> {
        let query = sqlx::query(
            "INSERT INTO marketplace_licenses (id, order_id, user_id, product_slug, key_hash,
                    issued_at, expires_at, revoked_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(license.id)
        .bind(license.order_id)
        .bind(license.user_id)
        .bind(&license.product_slug)
        .bind(&license.key_hash)
        .bind(license.issued_at)
        .bind(license.expires_at)
        .bind(license.revoked_at);
        self.execute(query).await?;
        Ok(())
    }

    async fn update_license(&self, license: &License) -> Result<(), MarketplaceError> {
        let query = sqlx::query("UPDATE marketplace_licenses SET revoked_at = $2 WHERE id = $1")
            .bind(license.id)
            .bind(license.revoked_at);
        self.execute(query).await?;
        Ok(())
    }

    async fn lock_license(&self, id: Uuid) -> Result<License, MarketplaceError> {
        let query = sqlx::query_as::<_, LicenseRow>(
            "SELECT * FROM marketplace_licenses WHERE id = $1 FOR UPDATE",
        )
        .bind(id);
        let row = self
            .0
            .run(async |db| query.fetch_optional(db).await)
            .await?;
        row.map(License::from)
            .ok_or(MarketplaceError::LicenseNotFound(id))
    }

    async fn list_licenses(&self, user_id: Uuid) -> Result<Vec<License>, MarketplaceError> {
        let query = sqlx::query_as::<_, LicenseRow>(
            "SELECT * FROM marketplace_licenses WHERE user_id = $1 ORDER BY issued_at DESC",
        )
        .bind(user_id);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(License::from).collect())
    }

    async fn record_event(
        &self,
        event: &PaymentEvent,
        now: DateTime<Utc>,
    ) -> Result<bool, MarketplaceError> {
        let query = sqlx::query(
            "INSERT INTO stripe_webhook_events (stripe_event_id, type, payload, processed_at)
             VALUES ($1, $2, $3::json, $4) ON CONFLICT (stripe_event_id) DO NOTHING",
        )
        .bind(&event.id)
        .bind(&event.kind)
        .bind(json_text(redaction::redacted(&event.payload)))
        .bind(now);
        Ok(self.execute(query).await? == 1)
    }
}
