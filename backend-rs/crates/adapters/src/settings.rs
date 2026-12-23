//! Configuration read once from the environment, with the same names and defaults as the
//! Python service.
//!
//! An empty value is *set*, not missing: Compose passes unset secrets as `""`. The real
//! adapter must then be selected so that it fails closed, never a permissive mock.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use crate::proxies::TrustedProxies;

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{name}: invalid value ({reason})")]
    Invalid { name: &'static str, reason: String },
    #[error(
        "refusing to start in {environment} with dev-default mock adapters active:\n  - {problems}"
    )]
    InsecureProduction {
        environment: Environment,
        problems: String,
    },
}

/// A value that must not reach logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(**)")
    }
}

/// An enum whose variants are spelled exactly one way in the environment.
macro_rules! choice {
    ($name:ident { $($variant:ident = $text:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $(Self::$variant => $text),+ })
            }
        }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
        }

        impl FromStr for $name {
            type Err = String;
            fn from_str(value: &str) -> Result<Self, String> {
                match value {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(format!("expected one of: {}", [$($text),+].join(", "))),
                }
            }
        }
    };
}

choice!(Environment { Local = "local", Ci = "ci", Staging = "staging", Production = "production" });
choice!(CaptchaProvider { Mock = "mock", Turnstile = "turnstile" });
choice!(CertSigner { Hmac = "hmac", Ed25519 = "ed25519" });
choice!(ChainReaderProvider { Fake = "fake", Web3 = "web3py" });
choice!(EmailProvider { Logging = "logging", Smtp = "smtp" });

#[derive(Debug, Clone)]
pub struct Settings {
    pub environment: Environment,
    pub log_level: String,
    pub port: u16,
    pub trusted_proxies: TrustedProxies,
    pub seed_academy_on_boot: bool,
    pub translation_worker_count: u32,
    pub enforce_production_adapters: bool,
    pub cors_origins: String,
    pub public_site_url: String,

    pub database_url: String,
    pub database_echo: bool,
    pub database_pool_size: u32,
    pub database_max_overflow: u32,

    pub cyberdyne_auth_base_url: String,
    pub cyberdyne_auth_introspection_ttl_s: u64,
    pub cyberdyne_auth_profile_ttl_s: u64,
    pub cyberdyne_auth_request_timeout_s: f64,
    pub cyberdyne_auth_jwks_path: String,
    pub cyberdyne_auth_accepted_issuers: String,
    pub cyberdyne_auth_token_leeway_s: u64,
    pub cyberdyne_auth_jwks_min_refresh_s: f64,
    pub cyberdyne_auth_client_id: Option<String>,
    pub cyberdyne_auth_client_secret: Option<Secret>,
    pub cyberdyne_auth_oauth_scopes: String,
    pub cyberdyne_auth_oauth_audience: Option<String>,

    pub captcha_provider: CaptchaProvider,
    pub captcha_secret: Option<Secret>,

    pub cert_signer: CertSigner,
    pub cert_signing_key: Option<Secret>,
    pub cert_ed25519_private_key: Option<Secret>,

    pub chain_reader_provider: ChainReaderProvider,
    pub dao_treasury_address: Option<String>,
    pub base_rpc_url: Option<String>,
    pub aave_pool_data_provider: String,
    pub uniswap_v4_position_manager: String,
    pub cyberdyne_access_nft_address: Option<String>,
    pub dao_snapshot_ttl_s: u64,
    pub dao_snapshot_prewarm: bool,
    pub dao_holders_count: i64,

    pub recommendations_cache_ttl_s: u64,

    pub stripe_secret_key: Option<Secret>,
    pub stripe_webhook_secret: Option<Secret>,
    pub stripe_success_url: String,
    pub stripe_cancel_url: String,

    pub openai_api_key: Option<Secret>,
    pub openai_base_url: String,
    pub openai_model: String,
    pub openai_reasoning_effort: String,
    pub openai_vision_model: String,
    pub openai_embedding_model: String,
    pub cyberrag_mcp_url: Option<String>,

    pub quota_tutor_messages_free_limit: Option<i64>,
    pub quota_code_runs_free_limit: Option<i64>,
    pub quota_scans_free_limit: Option<i64>,

    pub serpapi_key: Option<Secret>,
    pub serpapi_base_url: String,
    pub youtube_base_url: String,
    pub matlab_backend_url: String,
    pub python_interpreter_url: String,
    pub cyberflies_url: String,

    pub email_provider: EmailProvider,
    pub smtp_host: Option<String>,
    pub smtp_port: u16,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<Secret>,
    pub smtp_use_tls: bool,
    pub email_from: String,
    pub email_admin_recipient: Option<String>,

    pub media_root: String,
    pub media_url_prefix: String,

    pub sentry_dsn: Option<String>,
    pub sentry_release: Option<String>,
    pub sentry_traces_sample_rate: f32,
    pub sentry_profiles_sample_rate: f32,
    pub sentry_enable_logs: bool,
    pub sentry_send_pii: bool,
}

/// Case-insensitive view of the environment.
struct Source(HashMap<String, String>);

impl Source {
    fn optional(&self, name: &'static str) -> Option<String> {
        self.0.get(name).cloned()
    }

    fn text(&self, name: &'static str, default: &str) -> String {
        self.optional(name).unwrap_or_else(|| default.to_owned())
    }

    fn secret(&self, name: &'static str) -> Option<Secret> {
        self.optional(name).map(Secret)
    }

    fn parsed<T: FromStr<Err: fmt::Display>>(
        &self,
        name: &'static str,
    ) -> Result<Option<T>, SettingsError> {
        self.0
            .get(name)
            .map(|raw| raw.trim().parse())
            .transpose()
            .map_err(|error: T::Err| SettingsError::Invalid {
                name,
                reason: error.to_string(),
            })
    }

    fn or<T: FromStr<Err: fmt::Display>>(
        &self,
        name: &'static str,
        default: T,
    ) -> Result<T, SettingsError> {
        Ok(self.parsed(name)?.unwrap_or(default))
    }

    fn flag(&self, name: &'static str, default: bool) -> Result<bool, SettingsError> {
        let Some(raw) = self.0.get(name) else {
            return Ok(default);
        };
        match raw.to_ascii_lowercase().as_str() {
            "1" | "true" | "t" | "yes" | "y" | "on" => Ok(true),
            "0" | "false" | "f" | "no" | "n" | "off" => Ok(false),
            _ => Err(SettingsError::Invalid {
                name,
                reason: "expected a boolean".to_owned(),
            }),
        }
    }

    fn rate(&self, name: &'static str, default: f32) -> Result<f32, SettingsError> {
        let rate = self.or(name, default)?;
        if (0.0..=1.0).contains(&rate) {
            return Ok(rate);
        }
        Err(SettingsError::Invalid {
            name,
            reason: "expected a number from 0 to 1".to_owned(),
        })
    }
}

impl Settings {
    pub fn from_env() -> Result<Self, SettingsError> {
        Self::from_vars(std::env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }))
    }

    pub fn from_vars(
        vars: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, SettingsError> {
        let env = Source(
            vars.into_iter()
                .map(|(name, value)| (name.to_uppercase(), value))
                .collect(),
        );
        Ok(Self {
            environment: env.or("ENVIRONMENT", Environment::Local)?,
            log_level: env.text("LOG_LEVEL", "INFO").to_uppercase(),
            port: env.or("PORT", 8000)?,
            trusted_proxies: env.or("FORWARDED_ALLOW_IPS", TrustedProxies::default())?,
            seed_academy_on_boot: env.flag("SEED_ACADEMY_ON_BOOT", true)?,
            translation_worker_count: env.or("TRANSLATION_WORKER_COUNT", 4)?,
            enforce_production_adapters: env.flag("ENFORCE_PRODUCTION_ADAPTERS", false)?,
            cors_origins: env.text("CORS_ORIGINS", "http://localhost:5173"),
            public_site_url: env.text("PUBLIC_SITE_URL", "http://localhost:5173"),

            database_url: env.text(
                "DATABASE_URL",
                "postgresql+asyncpg://cyberdyne:cyberdyne@localhost:5433/cyberdyne",
            ),
            database_echo: env.flag("DATABASE_ECHO", false)?,
            database_pool_size: env.or("DATABASE_POOL_SIZE", 10)?,
            database_max_overflow: env.or("DATABASE_MAX_OVERFLOW", 20)?,

            cyberdyne_auth_base_url: env.text(
                "CYBERDYNE_AUTH_BASE_URL",
                "https://auth.backend.coolify.cyberdynecorp.ai",
            ),
            cyberdyne_auth_introspection_ttl_s: env.or("CYBERDYNE_AUTH_INTROSPECTION_TTL_S", 30)?,
            cyberdyne_auth_profile_ttl_s: env.or("CYBERDYNE_AUTH_PROFILE_TTL_S", 60)?,
            cyberdyne_auth_request_timeout_s: env.or("CYBERDYNE_AUTH_REQUEST_TIMEOUT_S", 5.0)?,
            cyberdyne_auth_jwks_path: env
                .text("CYBERDYNE_AUTH_JWKS_PATH", "/.well-known/jwks.json"),
            cyberdyne_auth_accepted_issuers: env.text(
                "CYBERDYNE_AUTH_ACCEPTED_ISSUERS",
                "cyberdyne-auth https://auth.backend.coolify.cyberdynecorp.ai",
            ),
            cyberdyne_auth_token_leeway_s: env.or("CYBERDYNE_AUTH_TOKEN_LEEWAY_S", 60)?,
            cyberdyne_auth_jwks_min_refresh_s: env.or("CYBERDYNE_AUTH_JWKS_MIN_REFRESH_S", 10.0)?,
            cyberdyne_auth_client_id: env.optional("CYBERDYNE_AUTH_CLIENT_ID"),
            cyberdyne_auth_client_secret: env.secret("CYBERDYNE_AUTH_CLIENT_SECRET"),
            cyberdyne_auth_oauth_scopes: env.text("CYBERDYNE_AUTH_OAUTH_SCOPES", ""),
            cyberdyne_auth_oauth_audience: env.optional("CYBERDYNE_AUTH_OAUTH_AUDIENCE"),

            captcha_provider: env.or("CAPTCHA_PROVIDER", CaptchaProvider::Mock)?,
            captcha_secret: env.secret("CAPTCHA_SECRET"),

            cert_signer: env.or("CERT_SIGNER", CertSigner::Hmac)?,
            cert_signing_key: env.secret("CERT_SIGNING_KEY"),
            cert_ed25519_private_key: env.secret("CERT_ED25519_PRIVATE_KEY"),

            chain_reader_provider: env.or("CHAIN_READER_PROVIDER", ChainReaderProvider::Fake)?,
            dao_treasury_address: env.optional("DAO_TREASURY_ADDRESS"),
            base_rpc_url: env.optional("BASE_RPC_URL"),
            aave_pool_data_provider: env.text(
                "AAVE_POOL_DATA_PROVIDER",
                "0x2A0979257105834789bC6b9E1B00446DFbA8dFBa",
            ),
            uniswap_v4_position_manager: env.text(
                "UNISWAP_V4_POSITION_MANAGER",
                "0x7C5f5A4bBd8fD63184577525326123B519429bDc",
            ),
            cyberdyne_access_nft_address: env.optional("CYBERDYNE_ACCESS_NFT_ADDRESS"),
            dao_snapshot_ttl_s: env.or("DAO_SNAPSHOT_TTL_S", 300)?,
            dao_snapshot_prewarm: env.flag("DAO_SNAPSHOT_PREWARM", true)?,
            dao_holders_count: env.or("DAO_HOLDERS_COUNT", 0)?,

            recommendations_cache_ttl_s: env.or("RECOMMENDATIONS_CACHE_TTL_S", 21_600)?,

            stripe_secret_key: env.secret("STRIPE_SECRET_KEY"),
            stripe_webhook_secret: env.secret("STRIPE_WEBHOOK_SECRET"),
            stripe_success_url: env.text(
                "STRIPE_SUCCESS_URL",
                "http://localhost:5173/marketplace?session={CHECKOUT_SESSION_ID}",
            ),
            stripe_cancel_url: env.text(
                "STRIPE_CANCEL_URL",
                "http://localhost:5173/marketplace?cancelled=1",
            ),

            openai_api_key: env.secret("OPENAI_API_KEY"),
            openai_base_url: env.text("OPENAI_BASE_URL", "https://api.openai.com/v1"),
            openai_model: env.text("OPENAI_MODEL", "gpt-4o-mini"),
            openai_reasoning_effort: env.text("OPENAI_REASONING_EFFORT", "minimal"),
            openai_vision_model: env.text("OPENAI_VISION_MODEL", "gpt-4o-mini"),
            openai_embedding_model: env.text("OPENAI_EMBEDDING_MODEL", "text-embedding-3-small"),
            cyberrag_mcp_url: env.optional("CYBERRAG_MCP_URL"),

            quota_tutor_messages_free_limit: env.parsed("QUOTA_TUTOR_MESSAGES_FREE_LIMIT")?,
            quota_code_runs_free_limit: env.parsed("QUOTA_CODE_RUNS_FREE_LIMIT")?,
            quota_scans_free_limit: env.parsed("QUOTA_SCANS_FREE_LIMIT")?,

            serpapi_key: env.secret("SERPAPI_KEY"),
            serpapi_base_url: env.text("SERPAPI_BASE_URL", "https://serpapi.com"),
            youtube_base_url: env.text("YOUTUBE_BASE_URL", "https://www.youtube.com"),
            matlab_backend_url: env.text(
                "MATLAB_BACKEND_URL",
                "https://matlab-backend.coolify.cyberdynecorp.ai",
            ),
            python_interpreter_url: env.text(
                "PYTHON_INTERPRETER_URL",
                "https://interpreter.backend.coolify.cyberdynecorp.ai",
            ),
            cyberflies_url: env.text(
                "CYBERFLIES_URL",
                "https://cyberflies.backend.coolify.cyberdynecorp.ai",
            ),

            email_provider: env.or("EMAIL_PROVIDER", EmailProvider::Logging)?,
            smtp_host: env.optional("SMTP_HOST"),
            smtp_port: env.or("SMTP_PORT", 587)?,
            smtp_username: env.optional("SMTP_USERNAME"),
            smtp_password: env.secret("SMTP_PASSWORD"),
            smtp_use_tls: env.flag("SMTP_USE_TLS", true)?,
            email_from: env.text("EMAIL_FROM", "no-reply@cyberdynecorp.ai"),
            email_admin_recipient: env.optional("EMAIL_ADMIN_RECIPIENT"),

            media_root: env.text("MEDIA_ROOT", "./uploads"),
            media_url_prefix: env.text("MEDIA_URL_PREFIX", "/media"),

            sentry_dsn: env.optional("SENTRY_DSN"),
            sentry_release: env.optional("SENTRY_RELEASE"),
            sentry_traces_sample_rate: env.rate("SENTRY_TRACES_SAMPLE_RATE", 0.1)?,
            sentry_profiles_sample_rate: env.rate("SENTRY_PROFILES_SAMPLE_RATE", 0.1)?,
            sentry_enable_logs: env.flag("SENTRY_ENABLE_LOGS", true)?,
            sentry_send_pii: env.flag("SENTRY_SEND_PII", false)?,
        })
    }

    pub fn cors_origin_list(&self) -> Vec<&str> {
        self.cors_origins
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .collect()
    }

    /// The deployed DSN names SQLAlchemy's driver, which only Python understands.
    pub fn postgres_url(&self) -> String {
        self.database_url
            .replacen("postgresql+asyncpg://", "postgresql://", 1)
    }

    /// Dev-default mocks that must not run in a shared environment.
    pub fn mock_adapter_problems(&self) -> Vec<&'static str> {
        if !matches!(
            self.environment,
            Environment::Staging | Environment::Production
        ) {
            return Vec::new();
        }
        [
            (
                self.chain_reader_provider == ChainReaderProvider::Fake,
                "chain_reader_provider=fake (set CHAIN_READER_PROVIDER=web3py + BASE_RPC_URL)",
            ),
            (
                self.captcha_provider == CaptchaProvider::Mock,
                "captcha_provider=mock (set CAPTCHA_PROVIDER=turnstile + CAPTCHA_SECRET)",
            ),
            (
                self.stripe_secret_key.is_none(),
                "STRIPE_SECRET_KEY is unset (mock checkout client)",
            ),
            (
                self.stripe_webhook_secret.is_none(),
                "STRIPE_WEBHOOK_SECRET is unset (every Stripe event is refused)",
            ),
            (
                self.openai_api_key.is_none(),
                "OPENAI_API_KEY is unset (offline chat client)",
            ),
        ]
        .into_iter()
        .filter_map(|(active, problem)| active.then_some(problem))
        .collect()
    }

    /// Warns about active mocks, or refuses to start when enforcement is on. Called only when
    /// serving, so migrations and tools still run in a partly configured environment.
    pub fn check_production_adapters(&self) -> Result<(), SettingsError> {
        let problems = self.mock_adapter_problems().join("\n  - ");
        if problems.is_empty() {
            return Ok(());
        }
        if self.enforce_production_adapters {
            return Err(SettingsError::InsecureProduction {
                environment: self.environment,
                problems,
            });
        }
        tracing::warn!(
            environment = %self.environment,
            "running with dev-default mock adapters active (set \
             ENFORCE_PRODUCTION_ADAPTERS=true to hard-fail once provisioned):\n  - {problems}"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL: [(&str, &str); 5] = [
        ("CHAIN_READER_PROVIDER", "web3py"),
        ("CAPTCHA_PROVIDER", "turnstile"),
        ("STRIPE_SECRET_KEY", "sk_live_x"),
        ("STRIPE_WEBHOOK_SECRET", "whsec_x"),
        ("OPENAI_API_KEY", "sk-openai-x"),
    ];

    fn settings(vars: &[(&str, &str)]) -> Settings {
        load(vars).unwrap()
    }

    fn load(vars: &[(&str, &str)]) -> Result<Settings, SettingsError> {
        Settings::from_vars(vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())))
    }

    #[test]
    fn construction_never_fails_in_production() {
        assert_eq!(
            settings(&[("ENVIRONMENT", "production")]).environment,
            Environment::Production
        );
    }

    #[test]
    fn sentry_is_off_and_sparing_by_default() {
        let settings = settings(&[]);
        assert_eq!(settings.sentry_dsn, None);
        assert_eq!(settings.sentry_traces_sample_rate, 0.1);
        assert_eq!(settings.sentry_profiles_sample_rate, 0.1);
        assert!(!settings.sentry_send_pii);
    }

    #[test]
    fn sentry_rates_are_between_zero_and_one() {
        for name in ["SENTRY_TRACES_SAMPLE_RATE", "SENTRY_PROFILES_SAMPLE_RATE"] {
            for value in ["-0.1", "1.5"] {
                let error = load(&[(name, value)]).unwrap_err().to_string();
                assert!(error.contains(name), "{error}");
            }
        }
    }

    #[test]
    fn local_has_no_problems() {
        assert!(
            settings(&[("ENVIRONMENT", "local")])
                .mock_adapter_problems()
                .is_empty()
        );
        assert!(
            settings(&[("ENVIRONMENT", "ci")])
                .mock_adapter_problems()
                .is_empty()
        );
    }

    #[test]
    fn production_lists_every_active_mock() {
        let joined = settings(&[("ENVIRONMENT", "production")])
            .mock_adapter_problems()
            .join("\n");
        for fragment in [
            "chain_reader_provider=fake",
            "captcha_provider=mock",
            "STRIPE_SECRET_KEY",
            "STRIPE_WEBHOOK_SECRET",
            "OPENAI_API_KEY",
        ] {
            assert!(joined.contains(fragment), "{fragment}");
        }
    }

    #[test]
    fn fully_configured_production_has_no_problems() {
        let mut vars = REAL.to_vec();
        vars.extend([
            ("ENVIRONMENT", "production"),
            ("ENFORCE_PRODUCTION_ADAPTERS", "true"),
        ]);
        let settings = settings(&vars);
        assert!(settings.mock_adapter_problems().is_empty());
        assert!(settings.check_production_adapters().is_ok());
    }

    #[test]
    fn check_only_warns_by_default_and_fails_when_enforced() {
        assert!(
            settings(&[("ENVIRONMENT", "production")])
                .check_production_adapters()
                .is_ok()
        );
        let enforced = settings(&[
            ("ENVIRONMENT", "production"),
            ("ENFORCE_PRODUCTION_ADAPTERS", "true"),
        ]);
        assert!(matches!(
            enforced.check_production_adapters(),
            Err(SettingsError::InsecureProduction { .. })
        ));
    }

    #[test]
    fn local_check_is_a_noop_even_when_enforced() {
        let local = settings(&[
            ("ENVIRONMENT", "local"),
            ("ENFORCE_PRODUCTION_ADAPTERS", "true"),
        ]);
        assert!(local.check_production_adapters().is_ok());
    }

    #[test]
    fn an_empty_secret_is_set_not_missing() {
        let settings = settings(&[("STRIPE_WEBHOOK_SECRET", ""), ("OPENAI_API_KEY", "")]);
        assert_eq!(settings.stripe_webhook_secret, Some(Secret::new("")));
        assert_eq!(settings.openai_api_key, Some(Secret::new("")));
        assert_eq!(settings.serpapi_key, None);
    }

    #[test]
    fn secrets_are_not_printed() {
        let printed = format!("{:?}", settings(&[("STRIPE_SECRET_KEY", "sk_live_x")]));
        assert!(!printed.contains("sk_live_x"));
    }

    #[test]
    fn names_ignore_case_and_bad_values_name_the_variable() {
        assert_eq!(settings(&[("log_level", "debug")]).log_level, "DEBUG");
        let error = load(&[("SENTRY_TRACES_SAMPLE_RATE", "1.5")]).unwrap_err();
        assert!(error.to_string().starts_with("SENTRY_TRACES_SAMPLE_RATE"));
        assert!(load(&[("ENVIRONMENT", "prod")]).is_err());
    }

    #[test]
    fn sqlalchemy_driver_is_removed_from_the_dsn() {
        let settings = settings(&[("DATABASE_URL", "postgresql+asyncpg://u:p@h:5432/d")]);
        assert_eq!(settings.postgres_url(), "postgresql://u:p@h:5432/d");
    }
}
