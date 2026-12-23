//! The catalogue, checkout, the buyer's orders and licenses, and Stripe's webhook.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::learning::PgLearnerRepository;
use cyberdyne_adapters::persistence::marketplace::PgMarketplaceRepository;
use cyberdyne_application::marketplace::{self as use_cases, EventOutcome};
use cyberdyne_domain::auth_identity::Principal;
use cyberdyne_domain::marketplace::{
    CheckoutError, License, MarketplaceError, MarketplaceRepository, Order, PaymentEvent, Product,
    WebhookError,
};
use cyberdyne_domain::notifications::UndeliveredLicense;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::{Authenticated, Editor};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

/// Stripe's events are a few kilobytes. The route is public, so this bounds what a stranger can
/// make the service hold before the signature is checked.
const MAX_EVENT_BYTES: usize = 256 * 1024;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/marketplace/products", get(products))
        .route("/api/v1/marketplace/checkout", post(checkout))
        .route("/api/v1/me/orders", get(my_orders))
        .route("/api/v1/me/licenses", get(my_licenses))
        .route("/api/v1/stripe/webhook", post(webhook))
        .route(
            "/api/v1/admin/marketplace/licenses/{license_id}/revoke",
            post(revoke),
        )
}

#[derive(Deserialize)]
struct Browse {
    category: Option<String>,
    type_: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckoutRequest {
    product_slug: String,
}

#[derive(Deserialize)]
struct ByLicense {
    license_id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductResponse {
    slug: String,
    r#type: &'static str,
    title: String,
    description_md: String,
    price_cents: i32,
    currency: String,
    duration_label: String,
    features: Vec<String>,
    category: String,
    subcategory: Option<String>,
    image_url: String,
    popular: bool,
    status: &'static str,
    is_purchasable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckoutResponse {
    session_id: String,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OrderResponse {
    id: Uuid,
    product_slug: String,
    amount_cents: i32,
    currency: String,
    status: &'static str,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    paid_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LicenseResponse {
    id: Uuid,
    product_slug: String,
    #[serde(with = "wire::timestamp")]
    issued_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    expires_at: Option<DateTime<Utc>>,
    #[serde(with = "wire::optional_timestamp")]
    revoked_at: Option<DateTime<Utc>>,
    is_active: bool,
    /// Always null: the key is only ever emailed. Clients expect the field.
    plaintext_key: Option<String>,
}

impl From<Product> for ProductResponse {
    fn from(product: Product) -> Self {
        Self {
            is_purchasable: product.is_purchasable(),
            slug: product.slug,
            r#type: product.kind.as_str(),
            title: product.title,
            description_md: product.description_md,
            price_cents: product.price_cents,
            currency: product.currency,
            duration_label: product.duration_label,
            features: product.features,
            category: product.category,
            subcategory: product.subcategory,
            image_url: product.image_url,
            popular: product.popular,
            status: product.status.as_str(),
        }
    }
}

impl From<Order> for OrderResponse {
    fn from(order: Order) -> Self {
        Self {
            id: order.id,
            product_slug: order.product_slug,
            amount_cents: order.amount_cents,
            currency: order.currency,
            status: order.status.as_str(),
            created_at: order.created_at,
            paid_at: order.paid_at,
        }
    }
}

impl From<License> for LicenseResponse {
    fn from(license: License) -> Self {
        Self {
            is_active: license.is_active(Utc::now()),
            id: license.id,
            product_slug: license.product_slug,
            issued_at: license.issued_at,
            expires_at: license.expires_at,
            revoked_at: license.revoked_at,
            plaintext_key: None,
        }
    }
}

impl From<MarketplaceError> for ApiError {
    fn from(error: MarketplaceError) -> Self {
        let detail = error.to_string();
        match error {
            MarketplaceError::ProductNotFound(_) | MarketplaceError::LicenseNotFound(_) => {
                Self::not_found(detail)
            }
            MarketplaceError::NotForSale(_) | MarketplaceError::AlreadyRevoked(_) => {
                Self::conflict(detail)
            }
            // For events, 500 makes Stripe retry.
            MarketplaceError::InvalidProduct(_)
            | MarketplaceError::InvalidTransition { .. }
            | MarketplaceError::MalformedEvent(_) => Self::Internal(detail),
            MarketplaceError::Storage(error) => error.into(),
        }
    }
}

impl From<CheckoutError> for ApiError {
    fn from(error: CheckoutError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<UndeliveredLicense> for ApiError {
    fn from(error: UndeliveredLicense) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<WebhookError> for ApiError {
    fn from(error: WebhookError) -> Self {
        match error {
            WebhookError::Rejected(reason) => {
                tracing::warn!(reason, "stripe webhook rejected");
                Self::new(StatusCode::BAD_REQUEST, reason)
            }
            WebhookError::Unconfigured => {
                tracing::error!("STRIPE_WEBHOOK_SECRET is not set; refusing the event");
                Self::new(StatusCode::BAD_REQUEST, error.to_string())
            }
            WebhookError::Unreadable(_) => Self::Internal(error.to_string()),
        }
    }
}

fn repository(state: &AppState) -> PgMarketplaceRepository {
    PgMarketplaceRepository(state.unit_of_work())
}

fn user_id(principal: Principal) -> Result<Uuid, ApiError> {
    match principal {
        Principal::User(user) => Ok(user.user_id),
        Principal::Service(_) => Err(ApiError::forbidden("user token required")),
    }
}

async fn products(
    State(state): State<AppState>,
    input: Input<Nothing, Browse>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    let Browse { category, type_ } = input.query;
    let products = repository(&state)
        .list_products(category.as_deref(), type_.as_deref())
        .await?;
    Ok(Json(products.into_iter().map(Into::into).collect()))
}

async fn checkout(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
    input: Input<Nothing, Nothing, CheckoutRequest>,
) -> Result<(StatusCode, Json<CheckoutResponse>), ApiError> {
    let user_id = user_id(principal)?;
    let product =
        use_cases::product_for_sale(&repository(&state), &input.body.product_slug).await?;
    // The lookup's connection is already released, so none is held while waiting on Stripe.
    let settings = &state.settings;
    let session = state
        .checkout
        .create_session(
            &product,
            user_id,
            &settings.stripe_success_url,
            &settings.stripe_cancel_url,
        )
        .await?;
    // The payment event finds the buyer through this order, so it is saved before the browser
    // learns where to pay.
    let work = state.unit_of_work();
    let order = Order::new(user_id, &product, &session.session_id, Utc::now())?;
    PgMarketplaceRepository(work.clone())
        .create_order(&order)
        .await?;
    work.commit().await?;
    let body = CheckoutResponse {
        session_id: session.session_id,
        url: session.url,
    };
    Ok((StatusCode::CREATED, Json(body)))
}

async fn my_orders(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
) -> Result<Json<Vec<OrderResponse>>, ApiError> {
    let orders = repository(&state).list_orders(user_id(principal)?).await?;
    Ok(Json(orders.into_iter().map(Into::into).collect()))
}

async fn my_licenses(
    State(state): State<AppState>,
    Authenticated(principal): Authenticated,
) -> Result<Json<Vec<LicenseResponse>>, ApiError> {
    let licenses = repository(&state)
        .list_licenses(user_id(principal)?)
        .await?;
    Ok(Json(licenses.into_iter().map(Into::into).collect()))
}

async fn revoke(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLicense>,
) -> Result<Json<LicenseResponse>, ApiError> {
    let work = state.unit_of_work();
    let repository = PgMarketplaceRepository(work.clone());
    let license = use_cases::revoke_license(&repository, input.path.license_id, Utc::now()).await?;
    work.commit().await?;
    Ok(Json(license.into()))
}

async fn webhook(State(state): State<AppState>, request: Request) -> Result<Json<Value>, ApiError> {
    let (parts, body) = request.into_parts();
    let too_large = || ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "webhook payload too large");
    if declared_length(&parts.headers).is_some_and(|length| length > MAX_EVENT_BYTES) {
        return Err(too_large());
    }
    // The other way this fails is a broken connection, where no answer arrives anyway.
    let body = axum::body::to_bytes(body, MAX_EVENT_BYTES)
        .await
        .map_err(|_| too_large())?;
    let signature = parts
        .headers
        .get("stripe-signature")
        .map(|value| String::from_utf8_lossy(value.as_bytes()))
        .filter(|signature| !signature.is_empty())
        .ok_or_else(|| ApiError::new(StatusCode::BAD_REQUEST, "missing Stripe-Signature header"))?;
    let event = state.webhooks.verify(&body, &signature, Utc::now())?;
    // A task of its own: if Stripe hangs up once the key was emailed, the license must still be
    // saved, or the buyer would hold a key that is not valid.
    let status = tokio::spawn(process(state, event))
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))??;
    Ok(Json(json!({ "status": status })))
}

fn declared_length(headers: &HeaderMap) -> Option<usize> {
    headers
        .get(header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

async fn process(state: AppState, event: PaymentEvent) -> Result<&'static str, ApiError> {
    let work = state.unit_of_work();
    let repository = PgMarketplaceRepository(work.clone());
    let enroller = PgLearnerRepository(work.clone());
    let outcome = use_cases::handle_event(&repository, &enroller, &event, Utc::now()).await?;
    let status = match outcome {
        EventOutcome::Duplicate => "duplicate",
        EventOutcome::Handled(delivery) => {
            if let Some(delivery) = delivery {
                state.license_notifier.license_issued(&delivery).await?;
            }
            "ok"
        }
    };
    work.commit().await?;
    Ok(status)
}
