//! Inbound HTTP adapter.

pub mod api;
pub mod auth;
pub mod contract;
pub mod cors;
pub mod docs;
pub mod error;
pub mod health;
pub mod http_cache;
pub mod input;
pub mod locale;
pub mod multipart;
pub mod quota;
pub mod rate_limit;
mod slashes;
pub mod wire;

use std::any::Any;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Request};
use axum::{Router, middleware};
use cyberdyne_adapters::database::{PgPool, UnitOfWork};
use cyberdyne_adapters::settings::Settings;
use cyberdyne_application::course_finder::CatalogIndex;
use cyberdyne_application::recommendations::RecommendationsCache;
use cyberdyne_domain::access::AccessReader;
use cyberdyne_domain::ai_chat::attachments::{DocumentRenderer, TextExtractor};
use cyberdyne_domain::ai_chat::llm::{ChatModel, VisionModel};
use cyberdyne_domain::auth_identity::{AuthPort, UserProfilePort};
use cyberdyne_domain::certificates::CertificateSigner;
use cyberdyne_domain::code_execution::{MatlabEngine, PythonSandbox};
use cyberdyne_domain::dao_treasury::ChainReader;
use cyberdyne_domain::leads::Captcha;
use cyberdyne_domain::marketplace::{CheckoutGateway, WebhookVerifier};
use cyberdyne_domain::meetings::Meetings;
use cyberdyne_domain::notifications::{AskNotifier, LicenseNotifier};
use cyberdyne_domain::uploads::FileStorage;
use cyberdyne_domain::websearch::WebSearch;
use cyberdyne_domain::youtube::YouTubeContent;
use sentry::integrations::tower::{NewSentryLayer, SentryHttpLayer};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::services::ServeDir;

pub use error::ApiError;

/// Bounds memory per request. Python had no limit; no legitimate JSON body comes close.
const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;

/// Long-lived adapters shared by every request.
#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: PgPool,
    pub auth: Arc<dyn AuthPort>,
    pub profiles: Arc<dyn UserProfilePort>,
    pub captcha: Arc<dyn Captcha>,
    pub ask_notifier: Arc<dyn AskNotifier>,
    pub license_notifier: Arc<dyn LicenseNotifier>,
    pub meetings: Arc<dyn Meetings>,
    pub certificate_signer: Arc<dyn CertificateSigner>,
    pub chat_model: Arc<dyn ChatModel>,
    pub recommendations: Arc<RecommendationsCache>,
    pub access: Arc<dyn AccessReader>,
    pub chain: Arc<dyn ChainReader>,
    pub checkout: Arc<dyn CheckoutGateway>,
    pub webhooks: Arc<dyn WebhookVerifier>,
    pub storage: Arc<dyn FileStorage>,
    pub vision_model: Arc<dyn VisionModel>,
    /// Embeds the catalog once, on first use.
    pub catalog_index: Arc<CatalogIndex>,
    pub text_extractor: Arc<dyn TextExtractor>,
    pub document_renderer: Arc<dyn DocumentRenderer>,
    pub matlab: Arc<dyn MatlabEngine>,
    pub python: Arc<dyn PythonSandbox>,
    /// `None` when no search engine is configured.
    pub web_search: Option<Arc<dyn WebSearch>>,
    pub youtube: Arc<dyn YouTubeContent>,
}

impl AppState {
    pub fn unit_of_work(&self) -> UnitOfWork {
        UnitOfWork::new(self.pool.clone())
    }
}

/// Reports each request's failures and timing to Sentry, when it runs, and answers panics.
///
/// `SentryHttpLayer::default` leaves out credential headers even when personal data is enabled.
pub fn observed(router: Router) -> Router {
    let panicked = |_: Box<dyn Any + Send>| error::internal_server_error();
    router
        .layer(CatchPanicLayer::custom(panicked))
        .layer(SentryHttpLayer::default().enable_transaction())
        .layer(NewSentryLayer::<Request>::new_from_top())
}

pub fn router(state: AppState) -> Router {
    let media = ServeDir::new(&state.settings.media_root).append_index_html_on_directories(false);
    let routes = Router::new()
        .merge(health::routes())
        .merge(docs::routes())
        .merge(api::routes())
        .nest_service(&state.settings.media_url_prefix, media)
        .fallback(slashes::redirect_or_not_found)
        .method_not_allowed_fallback(|| async { ApiError::method_not_allowed() })
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth::resolve_principal,
        ))
        .layer(middleware::from_fn_with_state(
            state.settings.clone(),
            cors::apply,
        ))
        .with_state(state);
    observed(routes)
}
