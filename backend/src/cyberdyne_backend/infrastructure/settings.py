"""Application settings (pydantic-settings).

Single source of truth — every adapter and use case reads from
``get_settings()``. Phase 1 covers DB + CyberdyneAuth; the rest of the
env-var inventory in docs/backend-roadmap.md §9 lands per-phase.
"""

from __future__ import annotations

import logging
from functools import lru_cache
from typing import Literal

from pydantic import Field, SecretStr, field_validator
from pydantic_settings import BaseSettings, SettingsConfigDict

Environment = Literal["local", "ci", "staging", "production"]


class InsecureProductionConfigError(RuntimeError):
    """Raised when a staging/production process is configured with the
    dev-default mock adapters that must never run in a shared environment."""


class Settings(BaseSettings):
    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        case_sensitive=False,
        extra="ignore",
    )

    # ── Runtime ───────────────────────────────────────────────────────
    environment: Environment = "local"
    log_level: str = Field("INFO", description="Root log level — DEBUG / INFO / WARNING / ERROR")
    port: int = 8000

    # Full-catalog Academy seed on container boot. Default true keeps the
    # historical behaviour (the Dockerfile CMD runs the seed with --on-boot,
    # which honours this flag). Set false to take the seed OFF the blocking
    # boot path and run it as a release/deploy step instead — a manual
    # ``python -m cyberdyne_backend.cli.seed_academy`` (no --on-boot) always
    # seeds regardless of this flag. See issue #259 (cold start).
    seed_academy_on_boot: bool = True

    # Per-worker translation-worker pool size. The web process drains the
    # translation-job queue with this many concurrent workers; each claim
    # locks its row (FOR UPDATE SKIP LOCKED) so they never double-process.
    # With multiple uvicorn workers the effective LLM concurrency is
    # (uvicorn workers x this), so cap it here to bound upstream load.
    translation_worker_count: int = 4

    # When true, app startup HARD-FAILS in staging/production if any
    # dev-default mock adapter is still active (see ``mock_adapter_problems``).
    # Default false: the app still boots and only logs warnings, so a
    # partially-provisioned environment (e.g. real DB but the DAO multisig /
    # Stripe / OpenAI not wired yet) isn't blocked. Flip this on once every
    # production adapter is configured. See issue #7's Operational guardrails.
    enforce_production_adapters: bool = False

    # Comma-separated list of allowed origins for browser fetches.
    # Locally defaults to the SvelteKit dev server. In prod set to the
    # frontend FQDN(s) — e.g. ``https://cyberdyne.coolify.cyberdynecorp.ai``.
    cors_origins: str = "http://localhost:5173"

    # Public URL the frontend is served from. Used by the RSS feed to
    # build absolute post URLs. Should match the primary CORS origin
    # in prod.
    public_site_url: str = "http://localhost:5173"

    @property
    def cors_origin_list(self) -> list[str]:
        return [o.strip() for o in self.cors_origins.split(",") if o.strip()]

    # ── Database ──────────────────────────────────────────────────────
    # Default points at the compose.dev.yaml Postgres on the non-standard
    # 5433 port (avoids collision with other local sidecars). In prod
    # Coolify injects the sidecar DSN; in CI the env var points at the
    # `services: postgres:` container.
    database_url: str = Field(
        "postgresql+asyncpg://cyberdyne:cyberdyne@localhost:5433/cyberdyne",
        description="Async SQLAlchemy DSN. Override in prod to point at the Coolify Postgres sidecar.",
    )
    database_echo: bool = False
    database_pool_size: int = 10
    database_max_overflow: int = 20

    # ── CyberdyneAuth ─────────────────────────────────────────────────
    cyberdyne_auth_base_url: str = Field(
        "https://auth.backend.coolify.cyberdynecorp.ai",
        description="Upstream CyberdyneAuth root. Override locally to a mock.",
    )
    cyberdyne_auth_introspection_ttl_s: int = 30
    cyberdyne_auth_profile_ttl_s: int = 60
    cyberdyne_auth_request_timeout_s: float = 5.0

    # ── Access-token verification (JWKS) ──────────────────────────────
    # CyberdyneAuth issues RS256 access tokens and publishes its public
    # keys via JWKS. We verify tokens locally against those keys (looked
    # up by ``kid``) instead of calling the introspection endpoint, which
    # now requires the caller to authenticate. The key set is cached and
    # re-fetched on an unknown ``kid`` so key rotation doesn't break us.
    cyberdyne_auth_jwks_path: str = "/.well-known/jwks.json"
    # Issuers we trust on the ``iss`` claim. CyberdyneAuth currently signs
    # access tokens with ``iss="cyberdyne-auth"`` while its OIDC discovery
    # advertises the base URL — accept both so we tolerate either until
    # the two are aligned upstream (CyberdyneAuth#47).
    cyberdyne_auth_accepted_issuers: str = (
        "cyberdyne-auth https://auth.backend.coolify.cyberdynecorp.ai"
    )
    # Clock-skew tolerance (seconds) applied to exp/iat/nbf checks.
    cyberdyne_auth_token_leeway_s: int = 60
    # Minimum seconds between JWKS re-fetches triggered by an unknown
    # ``kid`` — a cheap guard against a bad token hammering the endpoint.
    cyberdyne_auth_jwks_min_refresh_s: float = 10.0

    # Client-credentials for this backend's own outbound calls.
    # Optional in v1 because Phase 1 endpoints are public reads; future
    # phases (chat agent calling CyberRAG, NFT-tier lookups) require them.
    cyberdyne_auth_client_id: str | None = None
    cyberdyne_auth_client_secret: SecretStr | None = None
    cyberdyne_auth_oauth_scopes: str = ""
    cyberdyne_auth_oauth_audience: str | None = None

    # ── Captcha (Phase 2 — Contact form) ──────────────────────────────
    # "mock" = always-pass (safe for dev / tests). "turnstile" = real
    # Cloudflare siteverify; requires captcha_secret.
    captcha_provider: Literal["mock", "turnstile"] = "mock"
    captcha_secret: SecretStr | None = None

    # ── Certificates (Phase 4 — Learning platform) ────────────────────
    # Signature scheme. ``hmac`` (default): shared-secret HMAC-SHA256 — our
    # backend verifies. ``ed25519``: keypair signatures so EXTERNAL verifiers
    # (partner LMS, NFT minting) verify with the published public key.
    cert_signer: Literal["hmac", "ed25519"] = "hmac"
    # HMAC-SHA256 shared secret (cert_signer=hmac). If unset the
    # EphemeralCertificateSigner kicks in — fine for local dev, loud in
    # staging/prod via a startup warning.
    cert_signing_key: SecretStr | None = None
    # Ed25519 private key — a base64url-encoded 32-byte seed (cert_signer=
    # ed25519). Generate with the signer's ``generate()`` helper.
    cert_ed25519_private_key: SecretStr | None = None

    # ── DAO treasury / Web3 (Phase 5) ─────────────────────────────────
    # ``fake`` ships deterministic data and is the default until a real
    # DAO multisig is registered. ``web3py`` activates the real RPC
    # reader (scaffolded; lands in a follow-up PR).
    chain_reader_provider: Literal["fake", "web3py"] = "fake"

    # The DAO multisig address on Base. The frontend never sees it
    # except through the /dao endpoints — keep it server-side so we can
    # rotate without a redeploy of the frontend.
    dao_treasury_address: str | None = None

    # Base mainnet RPC. Required when chain_reader_provider == "web3py".
    base_rpc_url: str | None = None

    # AAVE v3 + Uniswap v4 contract addresses on Base. Defaults pulled
    # from the canonical deployments (see docs/backend-roadmap.md §5.2).
    aave_pool_data_provider: str = "0x2A0979257105834789bC6b9E1B00446DFbA8dFBa"
    uniswap_v4_position_manager: str = "0x7C5f5A4bBd8fD63184577525326123B519429bDc"

    # CyberdyneAccessNFT contract on Base — backs the wallet access-tier
    # lookup (and the chat agent's get_user_tier tool). Mirrors the
    # frontend's VITE_CYBERDYNE_ACCESS_NFT_ADDRESS. Unset → the stub reader
    # reports "no access NFT" for every address; the real web3py reader
    # lands with BASE_RPC_URL + this address.
    cyberdyne_access_nft_address: str | None = None

    # Cache TTL for chain snapshots. Default 5 minutes; tune up for
    # rate-limited RPCs.
    dao_snapshot_ttl_s: int = 300

    # Background prewarm: when enabled AND a treasury address is set, a
    # worker re-reads the snapshot every ``dao_snapshot_ttl_s`` so requests
    # are served from a warm cache instead of paying a lazy on-chain read
    # on the first request after each expiry. Inert with no treasury
    # address (local/dev). Disable to fall back to purely-lazy caching.
    dao_snapshot_prewarm: bool = True

    # Optional: number of token holders, surfaced in /dao/overview.
    # Filled in by the governance subgraph once it ships; defaults to 0.
    dao_holders_count: int = 0

    # ── Course recommendations ────────────────────────────────────────
    # Per-user TTL (seconds) for the recommendation result. Each request to
    # /api/v1/recommendations/me otherwise pays a synchronous LLM round-trip
    # on the app-launch hot path (issue #257). Recommendations change rarely,
    # so a few hours of staleness is acceptable. Default 6h. The cache is
    # in-process, hence per-worker with ``--workers > 1`` (issue #259).
    recommendations_cache_ttl_s: int = 21_600

    # ── Marketplace / Stripe (Phase 6) ────────────────────────────────
    # Both unset = MockStripeCheckoutClient + MockStripeWebhookVerifier
    # (local-dev only). Settings hard-refuses to start with mocks in
    # staging/production via ``model_post_init``.
    stripe_secret_key: SecretStr | None = None
    stripe_webhook_secret: SecretStr | None = None
    # URLs Stripe redirects to after Checkout.
    stripe_success_url: str = "http://localhost:5173/marketplace?session={CHECKOUT_SESSION_ID}"
    stripe_cancel_url: str = "http://localhost:5173/marketplace?cancelled=1"

    # ── AI chat (Phase 6) ─────────────────────────────────────────────
    # Unset = StaticChatClient mock — local dev only.
    openai_api_key: SecretStr | None = None
    openai_model: str = "gpt-4o-mini"
    # Reasoning effort for gpt-5/o-series models. Defaults to "minimal" so a
    # switch to gpt-5-mini does not silently inflate cost with hidden
    # reasoning tokens on our short chat/translation calls. Ignored (field
    # not sent) for gpt-4o, which rejects it.
    openai_reasoning_effort: str = "minimal"
    # Vision model for describing / OCR-ing image attachments (issue #220).
    # Defaults to the cheap vision-capable chat model.
    openai_vision_model: str = "gpt-4o-mini"
    # Embedding model for Scan-to-Learn catalog matching (issue #231).
    # Falls back to a deterministic local embedder when no key is set.
    openai_embedding_model: str = "text-embedding-3-small"
    # CyberRAG MCP URL — stub fallback runs when unset. Real client is a
    # follow-up adapter (see docs/backend-roadmap.md §5.6).
    cyberrag_mcp_url: str | None = None

    # ── Quota free-tier cap overrides (issue #230) ────────────────────
    # Per-meter free-tier caps. Unset = the built-in policy default
    # (tutor_messages 10/mo, code_runs 20/day, scans 5/mo). Raise these in
    # staging/dev so testing isn't blocked by the production free caps,
    # without a code change or DB reset.
    quota_tutor_messages_free_limit: int | None = None
    quota_code_runs_free_limit: int | None = None
    quota_scans_free_limit: int | None = None

    # SERPAPI key for the open-web search endpoint (agent tool). When unset,
    # the /search endpoint returns 503 (capability off).
    serpapi_key: SecretStr | None = None

    # MATLAB-LLVM backend the chat agent's matlab_repl / matlab_plot
    # tools call (as the signed-in user). Same upstream the frontend's
    # matlabApi.ts proxies to.
    matlab_backend_url: str = "https://matlab-backend.coolify.cyberdynecorp.ai"

    # Python interpreter backend the chat agent's python_exec tool calls
    # (as the signed-in user). Same upstream the frontend's
    # interpreterApi.ts proxies to.
    python_interpreter_url: str = "https://interpreter.backend.coolify.cyberdynecorp.ai"

    # Cyberflies (meetings) backend the chat agent's ask_meetings /
    # list_meetings tools call (as the signed-in user).
    cyberflies_url: str = "https://cyberflies.backend.coolify.cyberdynecorp.ai"

    # ── Email delivery (Operational — issue #7) ───────────────────────
    # "logging" (default) just logs every notification — safe for dev and
    # tests. "smtp" delivers via the relay below: new-ask notifications to
    # ``email_admin_recipient`` and license keys to the buyer. Any SMTP
    # relay works (Postmark / SES / Mailgun / Gmail).
    email_provider: Literal["logging", "smtp"] = "logging"
    smtp_host: str | None = None
    smtp_port: int = 587
    smtp_username: str | None = None
    smtp_password: SecretStr | None = None
    # STARTTLS on the default submission port. Disable only for a local
    # test relay (e.g. MailHog) that speaks plaintext.
    smtp_use_tls: bool = True
    # Envelope From for outbound mail.
    email_from: str = "no-reply@cyberdynecorp.ai"
    # Team inbox that new-ask (lead/contact) notifications are sent to.
    # Required for SMTP ask notifications; unset → asks fall back to logging.
    email_admin_recipient: str | None = None

    # ── Uploads / media (Phase 8 — course content) ────────────────────
    # Where uploaded course/lesson media is written. In prod point this
    # at the Coolify persistent volume mount; locally it defaults to a
    # gitignored ./uploads dir. Served read-only under ``media_url_prefix``.
    media_root: str = "./uploads"
    media_url_prefix: str = "/media"

    # ── Error monitoring (Sentry) ─────────────────────────────────────
    # The DSN is the on/off switch: unset → ``init_sentry`` is a no-op and
    # every SDK call is inert. That is how local dev, CI and the test suite
    # stay off Sentry without any ``if production`` branching. A DSN is
    # write-only (it cannot read issues), so it belongs in config next to
    # the rest of these — unlike SENTRY_AUTH_TOKEN, which is read/write and
    # is not used by this service at all.
    #
    # NOTE on residency: the project DSN's ingest host fixes the region
    # (``ingest.de.…`` = EU). It cannot be changed after project creation.
    sentry_dsn: str | None = None
    # Ties an event to the code that produced it and powers regression
    # detection. Convention: ``backend@<git-sha>``. Unset is fine.
    sentry_release: str | None = None
    # Performance tracing. Errors are NEVER sampled — only transactions.
    # ``observability.traces_sampler`` zeroes infrastructure probes and
    # applies this rate to everything else.
    sentry_traces_sample_rate: float = Field(0.1, ge=0.0, le=1.0)
    # Fraction OF SAMPLED TRACES that are profiled, so it compounds with the
    # rate above.
    sentry_profiles_sample_rate: float = Field(0.1, ge=0.0, le=1.0)
    # Forward stdlib log records to Sentry Logs. Volume is controlled by
    # LOG_LEVEL and by the logger-level floor in ``observability``.
    sentry_enable_logs: bool = True
    # Attach request headers, cookies, body and client IP to events. OFF by
    # default; turning it on engages the header-redaction ``before_send``.
    sentry_send_pii: bool = False

    @field_validator("log_level")
    @classmethod
    def _upper_log_level(cls, value: str) -> str:
        return value.upper()

    def mock_adapter_problems(self) -> list[str]:
        """Dev-default mock adapters that should not run in a shared
        environment. Empty outside staging/production, so this is a pure,
        side-effect-free check (does NOT run on settings construction — it
        must not break ``alembic upgrade`` or other tooling that only needs
        the DB URL)."""
        if self.environment not in ("staging", "production"):
            return []

        problems: list[str] = []
        if self.chain_reader_provider == "fake":
            problems.append(
                "chain_reader_provider=fake (set CHAIN_READER_PROVIDER=web3py + BASE_RPC_URL)"
            )
        if self.captcha_provider == "mock":
            problems.append(
                "captcha_provider=mock (set CAPTCHA_PROVIDER=turnstile + CAPTCHA_SECRET)"
            )
        if self.stripe_secret_key is None:
            problems.append("STRIPE_SECRET_KEY is unset (MockStripeCheckoutClient)")
        if self.stripe_webhook_secret is None:
            problems.append(
                "STRIPE_WEBHOOK_SECRET is unset (MockStripeWebhookVerifier trusts every payload)"
            )
        if self.openai_api_key is None:
            problems.append("OPENAI_API_KEY is unset (StaticChatClient offline mode)")
        return problems

    def check_production_adapters(self, log: logging.Logger) -> None:
        """Gate app serving (call from the app factory, NOT from settings
        construction). Logs a warning per active mock adapter; raises
        ``InsecureProductionConfigError`` only when
        ``enforce_production_adapters`` is set, so a partially-provisioned
        environment still boots while a fully-provisioned one can be locked
        down. See issue #7's Operational guardrails."""
        problems = self.mock_adapter_problems()
        if not problems:
            return
        joined = "\n  - ".join(problems)
        if self.enforce_production_adapters:
            raise InsecureProductionConfigError(
                f"refusing to start in {self.environment!r} with dev-default "
                f"mock adapters active:\n  - {joined}"
            )
        log.warning(
            "running in %r with dev-default mock adapters active (set "
            "ENFORCE_PRODUCTION_ADAPTERS=true to hard-fail once provisioned):"
            "\n  - %s",
            self.environment,
            joined,
        )


@lru_cache
def get_settings() -> Settings:
    return Settings()


def reset_settings_cache() -> None:
    """Tests use this to apply env-var overrides between cases."""
    get_settings.cache_clear()
