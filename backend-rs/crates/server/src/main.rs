//! The command line. `serve` is the default.

mod academy_api;
mod academy_backup;
mod observability;
mod seed;
mod tracks;
mod translation;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use academy_api::AcademyApi;
use anyhow::{Context, ensure};
use clap::{Parser, Subcommand};
use cyberdyne_adapters::access::StaticAccessReader;
use cyberdyne_adapters::auth::{JwksConfig, JwksVerifier, ProfileClient};
use cyberdyne_adapters::certificates;
use cyberdyne_adapters::code_execution::{MatlabClient, PythonClient};
use cyberdyne_adapters::cyberflies::CyberfliesClient;
use cyberdyne_adapters::documents::Documents;
use cyberdyne_adapters::llm::OpenAi;
use cyberdyne_adapters::llm::offline::{OfflineChat, OfflineEmbeddings, OfflineVision};
use cyberdyne_adapters::persistence::toolbox::PgCatalog;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_adapters::storage::LocalFileStorage;
use cyberdyne_adapters::websearch::SerpApi;
use cyberdyne_adapters::youtube::YouTubeClient;
use cyberdyne_adapters::{captcha, chain, database, email, stripe, web};
use cyberdyne_application::course_finder::CatalogIndex;
use cyberdyne_application::recommendations::RecommendationsCache;
use cyberdyne_domain::ai_chat::llm::{ChatModel, EmbeddingModel, VisionModel};
use cyberdyne_domain::websearch::WebSearch;
use cyberdyne_http::AppState;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::task::JoinHandle;

#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

const MODEL_TIMEOUT: Duration = Duration::from_secs(30);
const CODE_TIMEOUT: Duration = Duration::from_secs(60);
const SEARCH_TIMEOUT: Duration = Duration::from_secs(15);
const YOUTUBE_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a shutdown waits for unfinished translation jobs to return to the queue.
const HAND_BACK: Duration = Duration::from_secs(5);

#[derive(Parser)]
#[command(name = "cyberdyne-backend", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the HTTP API.
    Serve {
        #[arg(long, default_value_t = IpAddr::V4(Ipv4Addr::UNSPECIFIED))]
        host: IpAddr,
    },
    /// Apply pending database migrations.
    Migrate,
    /// Create or extend learning paths on a deployed Academy, configured by ACADEMY_* variables.
    ApplyTrack {
        /// Such as content/tracks/civil-engineering.toml.
        file: PathBuf,
    },
    /// Create or update the built-in Academy courses and categories.
    Seed(seed::Options),
    /// Save the courses of a deployed Academy to a file, or recreate them from one.
    ///
    /// Configured by ACADEMY_API_BASE, ACADEMY_AUTH_BASE, then ACADEMY_TOKEN or ACADEMY_EMAIL and
    /// ACADEMY_PASSWORD. ACADEMY_INSECURE_TLS=1 accepts any certificate.
    AcademyBackup(academy_backup::Options),
    /// Translate the Academy into its other languages, skipping what has not changed.
    TranslateAcademy(translation::Options),
    /// Exit successfully when the local server answers `/healthz`.
    Healthcheck,
}

fn main() -> anyhow::Result<ExitCode> {
    // A missing .env is normal; variables already set always win.
    dotenvy::dotenv().ok();
    let settings = Settings::from_env()?;
    // Before the runtime, so that every thread inherits the Sentry client.
    let _sentry = observability::start(&settings);
    tokio::runtime::Runtime::new()?.block_on(run(settings))
}

async fn run(settings: Settings) -> anyhow::Result<ExitCode> {
    let default = Command::Serve {
        host: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
    };
    match Cli::parse().command.unwrap_or(default) {
        Command::Serve { host } => serve(settings, host).await,
        Command::Migrate => migrate(&settings).await,
        Command::ApplyTrack { file } => tracks::apply(&AcademyApi::from_env().await?, &file).await,
        Command::Seed(options) => seed::run(&settings, &options).await,
        Command::AcademyBackup(options) => return academy_backup::run(&options).await,
        Command::TranslateAcademy(options) => translation::run(&settings, &options).await,
        Command::Healthcheck => healthcheck(&settings).await,
    }?;
    Ok(ExitCode::SUCCESS)
}

async fn migrate(settings: &Settings) -> anyhow::Result<()> {
    let pool = database::connect_lazy(settings)?;
    database::migrate(&pool).await?;
    tracing::info!("database is up to date");
    Ok(())
}

async fn healthcheck(settings: &Settings) -> anyhow::Result<()> {
    // The address, not `localhost`: name resolution can fail silently in slim images.
    let url = format!("http://127.0.0.1:{}/healthz", settings.port);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let status = client.get(url).send().await?.status();
    ensure!(status.is_success(), "unhealthy: {status}");
    Ok(())
}

async fn serve(settings: Settings, host: IpAddr) -> anyhow::Result<()> {
    settings.check_production_adapters()?;
    tokio::fs::create_dir_all(&settings.media_root)
        .await
        .context("creating the media root")?;
    let address = SocketAddr::new(host, settings.port);
    let state = build_state(settings).await?;
    let pool = state.pool.clone();
    let prewarmer = start_treasury_prewarmer(&state);
    let listener = tokio::net::TcpListener::bind(address).await?;
    let stop = announce_shutdown();
    // Workers do not wait for the last answer: a client may keep one streaming for longer than a
    // deployment waits, and their jobs would be left running.
    let workers = tokio::spawn(translation::run_workers(&state, stop.clone()));
    let app = cyberdyne_http::router(state).into_make_service_with_connect_info::<SocketAddr>();
    tracing::info!(%address, "listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = stop.clone().wait_for(|stop| *stop).await;
        })
        .await?;
    finish(workers).await;
    if let Some(prewarmer) = prewarmer {
        prewarmer.abort();
    }
    pool.close().await;
    Ok(())
}

async fn finish(workers: JoinHandle<()>) {
    if tokio::time::timeout(HAND_BACK, workers).await.is_err() {
        tracing::warn!("translation jobs may be left running until the next start");
    }
}

/// Builds the shared adapters and warms the connections the first requests will need.
async fn build_state(settings: Settings) -> anyhow::Result<AppState> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .connect_timeout(Duration::from_secs(5))
        .pool_max_idle_per_host(16)
        .build()?;
    let auth = Arc::new(JwksVerifier::new(http.clone(), jwks_config(&settings)));
    let captcha = captcha::from_settings(&settings, http.clone(), captcha::SITEVERIFY_URL);
    let meetings = Arc::new(CyberfliesClient::new(
        http.clone(),
        &settings.cyberflies_url,
    ));
    let recommendations = Arc::new(RecommendationsCache::new(Duration::from_secs(
        settings.recommendations_cache_ttl_s,
    )));
    let models = models(&settings).context("setting up the language models")?;
    let engines = web::client(CODE_TIMEOUT)?;
    let web_search = web_search(&settings)?;
    let youtube = YouTubeClient::new(web::client(YOUTUBE_TIMEOUT)?, &settings.youtube_base_url);
    let documents = Arc::new(Documents);
    let notifiers = email::from_settings(&settings).context("setting up email")?;
    let profiles = Arc::new(ProfileClient::new(
        http.clone(),
        &settings.cyberdyne_auth_base_url,
        Duration::from_secs(settings.cyberdyne_auth_profile_ttl_s),
        Duration::from_secs_f64(settings.cyberdyne_auth_request_timeout_s),
    ));
    let certificate_signer = certificates::select_signer(&settings);
    let storage = Arc::new(LocalFileStorage::new(&settings.media_root));
    let pool = database::connect_lazy(&settings)?;
    let chain = chain::reader(&settings)?;
    let checkout = stripe::checkout_gateway(&settings, http);
    let webhooks = stripe::webhook_verifier(&settings);

    auth.prewarm().await;
    if let Err(error) = database::ping(&pool).await {
        tracing::warn!(%error, "database prewarm failed; first request will connect");
    }

    Ok(AppState {
        catalog_index: Arc::new(CatalogIndex::new(
            Arc::new(PgCatalog(pool.clone())),
            models.embeddings,
        )),
        matlab: Arc::new(MatlabClient::new(
            engines.clone(),
            &settings.matlab_backend_url,
        )),
        python: Arc::new(PythonClient::new(engines, &settings.python_interpreter_url)),
        settings: Arc::new(settings),
        pool,
        auth,
        profiles,
        captcha,
        ask_notifier: notifiers.asks,
        license_notifier: notifiers.licenses,
        meetings,
        certificate_signer,
        recommendations,
        access: Arc::new(StaticAccessReader::default()),
        chain,
        checkout,
        webhooks,
        chat_model: models.chat,
        vision_model: models.vision,
        storage,
        text_extractor: documents.clone(),
        document_renderer: documents,
        web_search,
        youtube: Arc::new(youtube),
    })
}

/// Keeps the treasury snapshot cached, when there is a treasury.
fn start_treasury_prewarmer(state: &AppState) -> Option<JoinHandle<()>> {
    let settings = &state.settings;
    let address = settings
        .dao_treasury_address
        .clone()
        .filter(|address| settings.dao_snapshot_prewarm && !address.is_empty())?;
    let interval = Duration::from_secs(settings.dao_snapshot_ttl_s);
    let keep_warm = chain::keep_warm(state.chain.clone(), address, interval);
    Some(tokio::spawn(keep_warm))
}

struct Models {
    chat: Arc<dyn ChatModel>,
    vision: Arc<dyn VisionModel>,
    embeddings: Arc<dyn EmbeddingModel>,
}

/// The live models when a key is set, even an empty one, which then fails visibly. Without a
/// key, the models answer that they are offline.
fn models(settings: &Settings) -> reqwest::Result<Models> {
    let Some(key) = settings.openai_api_key.clone() else {
        return Ok(Models {
            chat: Arc::new(OfflineChat),
            vision: Arc::new(OfflineVision),
            embeddings: Arc::new(OfflineEmbeddings),
        });
    };
    let http = web::client(MODEL_TIMEOUT)?;
    let openai = OpenAi::new(http, &settings.openai_base_url, key);
    let effort = &settings.openai_reasoning_effort;
    Ok(Models {
        chat: Arc::new(openai.chat(&settings.openai_model, effort)),
        vision: Arc::new(openai.vision(&settings.openai_vision_model, effort)),
        embeddings: Arc::new(openai.embeddings(&settings.openai_embedding_model)),
    })
}

fn web_search(settings: &Settings) -> reqwest::Result<Option<Arc<dyn WebSearch>>> {
    let Some(key) = settings.serpapi_key.clone() else {
        return Ok(None);
    };
    let http = web::client(SEARCH_TIMEOUT)?;
    let search = SerpApi::new(http, &settings.serpapi_base_url, key);
    Ok(Some(Arc::new(search)))
}

fn jwks_config(settings: &Settings) -> JwksConfig {
    JwksConfig {
        base_url: settings.cyberdyne_auth_base_url.clone(),
        jwks_path: settings.cyberdyne_auth_jwks_path.clone(),
        accepted_issuers: settings
            .cyberdyne_auth_accepted_issuers
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        leeway: Duration::from_secs(settings.cyberdyne_auth_token_leeway_s),
        min_refresh: Duration::from_secs_f64(settings.cyberdyne_auth_jwks_min_refresh_s),
        timeout: Duration::from_secs_f64(settings.cyberdyne_auth_request_timeout_s),
        cache_ttl: Duration::from_secs(settings.cyberdyne_auth_introspection_ttl_s),
    }
}

/// Holds `true` once the process has been told to stop.
fn announce_shutdown() -> watch::Receiver<bool> {
    let (announce, stop) = watch::channel(false);
    tokio::spawn(async move {
        shutdown().await;
        announce.send_replace(true);
        announce.closed().await;
    });
    stop
}

async fn shutdown() {
    let interrupt = async { tokio::signal::ctrl_c().await.ok() };
    let terminate = async {
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => stream.recv().await,
            Err(_) => std::future::pending().await,
        }
    };
    tokio::select! { _ = interrupt => {}, _ = terminate => {} }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use cyberdyne_domain::ai_chat::llm::LlmRequest;

    use super::*;

    #[tokio::test]
    async fn without_a_key_the_model_is_offline() {
        let model = models(&Settings::from_vars([]).unwrap()).unwrap().chat;
        let request = LlmRequest {
            system_prompt: "",
            messages: &[],
            tools: &[],
        };
        assert_eq!(model.complete(request).await.unwrap().model, "mock-offline");
    }

    #[tokio::test]
    async fn starts_quickly_while_the_database_and_auth_server_are_down() {
        let settings = Settings::from_vars(
            [
                ("DATABASE_URL", "postgresql://x@127.0.0.1:1/x"),
                ("CYBERDYNE_AUTH_BASE_URL", "http://127.0.0.1:1"),
            ]
            .map(|(name, value)| (name.to_owned(), value.to_owned())),
        );
        let started = tokio::time::timeout(Duration::from_secs(10), build_state(settings.unwrap()));
        assert!(started.await.unwrap().is_ok());
    }
}
