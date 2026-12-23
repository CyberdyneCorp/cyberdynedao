//! Logs on standard output, and Sentry when `SENTRY_DSN` is set.
//!
//! Nothing else mentions Sentry: errors logged at `error!` and panics become issues, warnings
//! become Sentry logs, and lower levels become breadcrumbs. Reporting an error explicitly as
//! well would file it twice.

use cyberdyne_adapters::settings::Settings;
use sentry::integrations::tracing::{BreadcrumbLayer, ErrorLayer, LogLayer, SpanLayer};
use sentry::{ClientInitGuard, ClientOptions, TransactionContext};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, Layer, registry};

/// Probed every few seconds; tracing them would only spend quota.
const UNTRACED_PATHS: [&str; 3] = ["/healthz", "/readyz", "/metrics"];

/// Keep the guard until the process ends: dropping it sends what is still queued.
#[must_use]
pub fn start(settings: &Settings) -> Option<ClientInitGuard> {
    let sentry = sentry_options(settings).map(sentry::init);
    let logs = settings.sentry_enable_logs.then_some(());
    let issues = sentry.as_ref().map(|_| {
        SpanLayer::new()
            .with_filter(LevelFilter::INFO)
            .and_then(ErrorLayer::new().with_filter(LevelFilter::ERROR))
            .and_then(BreadcrumbLayer::new().with_filter(LevelFilter::INFO))
            .and_then(logs.map(|()| LogLayer::new().with_filter(LevelFilter::WARN)))
    });
    let output = tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_filter(log_filter(&settings.log_level));
    registry().with(output).with(issues).init();
    if sentry.is_some() {
        tracing::info!(
            environment = settings.environment.as_str(),
            release = settings.sentry_release.as_deref().unwrap_or("unset"),
            "sentry started"
        );
    }
    sentry
}

/// Accepts Python's level names, which deployments already use.
fn log_filter(level: &str) -> EnvFilter {
    let level = match level {
        "WARNING" => "warn",
        "CRITICAL" => "error",
        other => other,
    };
    EnvFilter::try_new(level).unwrap_or_else(|_| EnvFilter::new("info"))
}

/// `None` without a DSN. Deployments pass unset variables as empty, so that means off too.
fn sentry_options(settings: &Settings) -> Option<ClientOptions> {
    let dsn = settings
        .sentry_dsn
        .as_deref()
        .filter(|dsn| !dsn.is_empty())?;
    let release = settings
        .sentry_release
        .clone()
        .filter(|release| !release.is_empty());
    let rate = settings.sentry_traces_sample_rate;
    let media = settings.media_url_prefix.trim_end_matches('/').to_owned();
    Some(
        ClientOptions::new()
            .dsn(dsn)
            .environment(settings.environment.as_str())
            .maybe_release(release)
            .traces_sampler(move |context: &TransactionContext| {
                if is_traced(context.name(), &media) {
                    rate
                } else {
                    0.0
                }
            })
            .send_default_pii(settings.sentry_send_pii)
            .in_app_include(["cyberdyne_"]),
    )
}

/// `name` is `METHOD /path` for requests.
fn is_traced(name: &str, media: &str) -> bool {
    let (method, path) = name.split_once(' ').unwrap_or(("", name));
    let is_media = !media.is_empty()
        && path
            .strip_prefix(media)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    method != "OPTIONS" && !UNTRACED_PATHS.contains(&path) && !is_media
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use axum::routing::get;
    use axum::{Router, http::StatusCode};
    use cyberdyne_http::ApiError;
    use sentry::TracesSamplingStrategy;
    use sentry::protocol::{EnvelopeItem, Event};
    use sentry::test::with_captured_envelopes_options;
    use tower::ServiceExt;

    use super::*;

    const DSN: (&str, &str) = ("SENTRY_DSN", "https://public@example.invalid/1");

    fn options(vars: &[(&str, &str)]) -> Option<ClientOptions> {
        let vars = vars
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
        sentry_options(&Settings::from_vars(vars).unwrap())
    }

    #[test]
    fn the_dsn_is_the_switch() {
        assert!(options(&[]).is_none());
        assert!(options(&[("SENTRY_DSN", "")]).is_none());
        let on = options(&[
            DSN,
            ("ENVIRONMENT", "staging"),
            ("SENTRY_RELEASE", "backend@abc"),
        ]);
        let on = on.unwrap();
        assert_eq!(on.environment.as_deref(), Some("staging"));
        assert_eq!(on.release.as_deref(), Some("backend@abc"));
        assert!(!on.send_default_pii);
    }

    #[test]
    fn probes_media_and_preflights_are_never_traced() {
        for name in [
            "GET /healthz",
            "GET /readyz",
            "GET /metrics",
            "GET /media/x.png",
            "GET /media",
            "OPTIONS /api/v1/courses",
        ] {
            assert!(!is_traced(name, "/media"), "{name}");
        }
        for name in [
            "GET /mediation",
            "GET /api/v1/courses",
            "translate_course",
            "",
        ] {
            assert!(is_traced(name, "/media"), "{name}");
        }
    }

    #[test]
    fn requests_are_sampled_at_the_configured_rate() {
        let options = options(&[DSN, ("SENTRY_TRACES_SAMPLE_RATE", "0.25")]).unwrap();
        let TracesSamplingStrategy::Function(sampler) = options.traces_sampling_strategy else {
            panic!("a flat rate would trace probes too");
        };
        let rate = |name| sampler(&TransactionContext::new(name, "http.server"));
        assert_eq!(rate("GET /api/v1/courses"), 0.25);
        assert_eq!(rate("GET /healthz"), 0.0);
    }

    #[test]
    fn python_level_names_are_understood() {
        assert_eq!(log_filter("WARNING").to_string(), "warn");
        assert_eq!(log_filter("CRITICAL").to_string(), "error");
        assert_eq!(log_filter("INFO").to_string().to_lowercase(), "info");
    }

    /// Sends one request to a failing route, and returns the reported issues.
    fn issues_from(path: &'static str, pii: &str) -> Vec<Event<'static>> {
        let options = options(&[DSN, ("ENVIRONMENT", "ci"), ("SENTRY_SEND_PII", pii)]).unwrap();
        let envelopes = with_captured_envelopes_options(
            || {
                let layer = ErrorLayer::new().with_filter(LevelFilter::ERROR);
                let _logs = tracing::subscriber::set_default(registry().with(layer));
                let app = Router::new()
                    .route(
                        "/error",
                        get(|| async { ApiError::Internal("deliberate".to_owned()) }),
                    )
                    .route("/refusal", get(|| async { ApiError::not_found("no") }));
                let app = cyberdyne_http::observed(app);
                let request = Request::get(path)
                    .header("host", "api.example")
                    .header("authorization", "Bearer secret")
                    .header("cookie", "access_token=secret")
                    .header("user-agent", "curl/8")
                    .body(Body::empty())
                    .unwrap();
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .build()
                    .unwrap();
                let status = runtime.block_on(app.oneshot(request)).unwrap().status();
                assert_ne!(status, StatusCode::OK);
            },
            options,
        );
        let items = envelopes.iter().flat_map(|envelope| envelope.items());
        items
            .filter_map(|item| match item {
                EnvelopeItem::Event(event) => Some((**event).clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn an_unhandled_error_is_reported_once_without_credentials() {
        for pii in ["false", "true"] {
            let issues = issues_from("/error", pii);
            assert_eq!(issues.len(), 1);
            assert_eq!(issues[0].environment.as_deref(), Some("ci"));
            let request = issues[0].request.as_ref().unwrap();
            assert_eq!(request.url.as_ref().unwrap().path(), "/error");
            assert_eq!(request.headers["user-agent"], "curl/8");
            assert!(!format!("{:?}", issues[0]).contains("secret"));
        }
    }

    #[test]
    fn expected_refusals_are_not_reported() {
        assert!(issues_from("/refusal", "false").is_empty());
    }
}
