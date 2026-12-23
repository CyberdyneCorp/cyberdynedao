"""Thin DI container.

Not a framework — just lazily-cached factories so adapters share
``httpx`` clients and caches. Same shape as ``geo_dashboard``'s
container module: explicit, testable, no magic.
"""

from __future__ import annotations

from collections.abc import Callable

import httpx

from cyberdyne_backend.adapters.outbound.access.fake_reader import FakeAccessReader
from cyberdyne_backend.adapters.outbound.attachments import MultiFormatTextExtractor
from cyberdyne_backend.adapters.outbound.auth.caching_auth_port import CachingAuthPort
from cyberdyne_backend.adapters.outbound.auth.jwks_verifier import JwksTokenVerifier
from cyberdyne_backend.adapters.outbound.auth.profile_client import CyberdyneAuthProfileClient
from cyberdyne_backend.adapters.outbound.auth.service_token_provider import ServiceTokenProvider
from cyberdyne_backend.adapters.outbound.captcha.providers import (
    AlwaysPassCaptchaProvider,
    CloudflareTurnstileProvider,
)
from cyberdyne_backend.adapters.outbound.certificates.pdf import (
    ReportlabCertificateRenderer,
)
from cyberdyne_backend.adapters.outbound.certificates.signer import (
    Ed25519CertificateSigner,
    EphemeralCertificateSigner,
    HmacCertificateSigner,
)
from cyberdyne_backend.adapters.outbound.chain.caching_reader import CachingChainReader
from cyberdyne_backend.adapters.outbound.chain.fake_reader import FakeChainReader
from cyberdyne_backend.adapters.outbound.chain.web3py_reader import Web3PyChainReader
from cyberdyne_backend.adapters.outbound.cyberflies.client import CyberfliesClient
from cyberdyne_backend.adapters.outbound.documents.pdf import ReportlabDocumentRenderer
from cyberdyne_backend.adapters.outbound.email.notifiers import (
    LoggingEmailNotifier,
    LoggingLicenseEmailNotifier,
)
from cyberdyne_backend.adapters.outbound.email.smtp import (
    SmtpEmailNotifier,
    SmtpLicenseEmailNotifier,
    SmtpMailer,
    SmtpSettings,
)
from cyberdyne_backend.adapters.outbound.llm.embedding_client import (
    OpenAIEmbeddingClient,
    StaticEmbeddingClient,
)
from cyberdyne_backend.adapters.outbound.llm.openai_client import (
    OpenAIChatClient,
    StaticChatClient,
    StubKnowledgeSearch,
)
from cyberdyne_backend.adapters.outbound.llm.vision_client import (
    OpenAIVisionClient,
    StaticVisionClient,
)
from cyberdyne_backend.adapters.outbound.matlab.client import MatlabBackendClient
from cyberdyne_backend.adapters.outbound.python_interpreter.client import (
    PythonInterpreterClient,
)
from cyberdyne_backend.adapters.outbound.stripe.checkout_client import (
    MockStripeCheckoutClient,
    StripeCheckoutClient,
)
from cyberdyne_backend.adapters.outbound.stripe.webhook_verifier import (
    MockStripeWebhookVerifier,
    StripeWebhookVerifier,
    UnconfiguredStripeWebhookVerifier,
)
from cyberdyne_backend.adapters.outbound.websearch.serpapi_client import SerpApiClient
from cyberdyne_backend.adapters.outbound.youtube.client import YouTubeContentClient
from cyberdyne_backend.application.course_finder import CatalogSearchIndex
from cyberdyne_backend.application.recommendations import RecommendationsCache
from cyberdyne_backend.domain.access import AccessReaderPort
from cyberdyne_backend.domain.ai_chat import (
    ChatLLMPort,
    CyberfliesPort,
    DocumentRendererPort,
    KnowledgeSearchPort,
    MatlabPort,
    PythonInterpreterPort,
    TextExtractorPort,
    VisionPort,
)
from cyberdyne_backend.domain.auth_identity import AuthPort, UserProfilePort
from cyberdyne_backend.domain.course_finder import EmbeddingPort
from cyberdyne_backend.domain.dao_treasury import ChainReaderPort
from cyberdyne_backend.domain.leads import CaptchaPort, EmailNotifierPort
from cyberdyne_backend.domain.learning import CertificateSigner
from cyberdyne_backend.domain.marketplace import (
    LicenseEmailNotifierPort,
    StripeCheckoutPort,
    StripeWebhookVerifierPort,
)
from cyberdyne_backend.domain.websearch import WebSearchPort
from cyberdyne_backend.domain.youtube import YouTubeContentPort
from cyberdyne_backend.infrastructure.settings import Settings


class Container:
    """Per-process singleton of long-lived clients + adapters."""

    def __init__(self, settings: Settings) -> None:
        self._settings = settings
        self._http_client: httpx.AsyncClient | None = None
        self._auth_port: AuthPort | None = None
        # Ref to the inner JWKS verifier the auth_port wraps, so startup can
        # prewarm its key cache without widening the AuthPort protocol.
        self._jwks_verifier: JwksTokenVerifier | None = None
        self._user_profile_port: UserProfilePort | None = None
        self._service_token_provider: ServiceTokenProvider | None = None
        self._captcha_port: CaptchaPort | None = None
        self._email_notifier: EmailNotifierPort | None = None
        self._smtp_mailer: SmtpMailer | None = None
        self._certificate_signer: CertificateSigner | None = None
        self._certificate_pdf_renderer: ReportlabCertificateRenderer | None = None
        self._chain_reader: ChainReaderPort | None = None
        self._access_reader: AccessReaderPort | None = None
        self._youtube: YouTubeContentPort | None = None
        self._web_search: WebSearchPort | None = None
        self._stripe_checkout: StripeCheckoutPort | None = None
        self._stripe_webhook_verifier: StripeWebhookVerifierPort | None = None
        self._license_email_notifier: LicenseEmailNotifierPort | None = None
        self._chat_llm: ChatLLMPort | None = None
        self._vision: VisionPort | None = None
        self._embedding: EmbeddingPort | None = None
        # Scan-to-Learn catalog index — one per process so the catalog is
        # embedded once (cached in memory), not per scan. Set lazily by
        # main.py's scan dep via ``set_catalog_index``.
        self._catalog_index: CatalogSearchIndex | None = None
        self._text_extractor: TextExtractorPort | None = None
        self._knowledge_search: KnowledgeSearchPort | None = None
        self._matlab: MatlabPort | None = None
        self._python: PythonInterpreterPort | None = None
        self._cyberflies: CyberfliesPort | None = None
        self._document_renderer: DocumentRendererPort | None = None
        self._recommendations_cache: RecommendationsCache | None = None

    # ── HTTP ──────────────────────────────────────────────────────────
    @property
    def http_client(self) -> httpx.AsyncClient:
        if self._http_client is None:
            # Single client; connection pool reused across all outbound
            # adapters that don't bring their own.
            self._http_client = httpx.AsyncClient(
                timeout=httpx.Timeout(10.0, connect=5.0),
                limits=httpx.Limits(max_connections=64, max_keepalive_connections=16),
            )
        return self._http_client

    # ── Auth ──────────────────────────────────────────────────────────
    @property
    def auth_port(self) -> AuthPort:
        if self._auth_port is None:
            # Verify RS256 access tokens locally against CyberdyneAuth's
            # JWKS. Introspection now requires the caller to authenticate,
            # so local verification is both correct and cheaper than a
            # per-request upstream round-trip (issue #222).
            accepted_issuers = frozenset(self._settings.cyberdyne_auth_accepted_issuers.split())
            inner = JwksTokenVerifier(
                base_url=str(self._settings.cyberdyne_auth_base_url),
                http_client=self.http_client,
                accepted_issuers=accepted_issuers,
                jwks_path=self._settings.cyberdyne_auth_jwks_path,
                leeway_s=self._settings.cyberdyne_auth_token_leeway_s,
                jwks_min_refresh_s=self._settings.cyberdyne_auth_jwks_min_refresh_s,
                timeout_s=self._settings.cyberdyne_auth_request_timeout_s,
            )
            self._jwks_verifier = inner
            self._auth_port = CachingAuthPort(
                inner=inner,
                ttl_s=self._settings.cyberdyne_auth_introspection_ttl_s,
            )
        return self._auth_port

    async def prewarm_auth(self) -> None:
        """Build the auth port and fetch its JWKS once so the first
        authenticated request doesn't pay the cold round-trip (issue #259).
        Best-effort: the inner verifier's ``prewarm`` swallows an unreachable
        auth server."""
        _ = self.auth_port  # ensure the inner verifier is built
        if self._jwks_verifier is not None:
            await self._jwks_verifier.prewarm()

    @property
    def user_profile_port(self) -> UserProfilePort:
        """Best-effort ``/users/me`` lookup for personalizing the chat
        agent. Carries its own TTL cache; failures resolve to None."""
        if self._user_profile_port is None:
            self._user_profile_port = CyberdyneAuthProfileClient(
                base_url=str(self._settings.cyberdyne_auth_base_url),
                http_client=self.http_client,
                ttl_s=self._settings.cyberdyne_auth_profile_ttl_s,
                timeout_s=self._settings.cyberdyne_auth_request_timeout_s,
            )
        return self._user_profile_port

    @property
    def service_token_provider(self) -> ServiceTokenProvider | None:
        """``None`` until the backend is registered as an OAuth client.

        Phase 1's public endpoints don't need an outbound bearer; the
        provider only spins up when both ``CYBERDYNE_AUTH_CLIENT_ID``
        and ``CYBERDYNE_AUTH_CLIENT_SECRET`` are set.
        """
        if self._service_token_provider is not None:
            return self._service_token_provider
        client_id = self._settings.cyberdyne_auth_client_id
        secret = self._settings.cyberdyne_auth_client_secret
        if not client_id or secret is None:
            return None
        self._service_token_provider = ServiceTokenProvider(
            base_url=str(self._settings.cyberdyne_auth_base_url),
            client_id=client_id,
            client_secret=secret.get_secret_value(),
            http_client=self.http_client,
            scopes=self._settings.cyberdyne_auth_oauth_scopes,
            audience=self._settings.cyberdyne_auth_oauth_audience,
            timeout_s=self._settings.cyberdyne_auth_request_timeout_s,
        )
        return self._service_token_provider

    # ── Leads (Phase 2) ──────────────────────────────────────────────
    @property
    def captcha_port(self) -> CaptchaPort:
        if self._captcha_port is not None:
            return self._captcha_port
        if self._settings.captcha_provider == "turnstile":
            # Without a secret it refuses every token rather than pass them all.
            secret = self._settings.captcha_secret
            self._captcha_port = CloudflareTurnstileProvider(
                secret=secret.get_secret_value() if secret is not None else "",
                http_client=self.http_client,
                timeout_s=self._settings.cyberdyne_auth_request_timeout_s,
            )
        else:
            # Default: always-pass. Logs a warning in non-local envs so a
            # misconfigured production deploy doesn't silently accept
            # any body.
            self._captcha_port = AlwaysPassCaptchaProvider(environment=self._settings.environment)
        return self._captcha_port

    def _build_smtp_mailer(self) -> SmtpMailer | None:
        """The shared SMTP mailer when ``email_provider=smtp`` and a host is
        configured; ``None`` otherwise (callers fall back to logging)."""
        if self._settings.email_provider != "smtp" or not self._settings.smtp_host:
            return None
        if self._smtp_mailer is None:
            password = self._settings.smtp_password
            self._smtp_mailer = SmtpMailer(
                SmtpSettings(
                    host=self._settings.smtp_host,
                    port=self._settings.smtp_port,
                    from_addr=self._settings.email_from,
                    username=self._settings.smtp_username,
                    password=password.get_secret_value() if password else None,
                    use_tls=self._settings.smtp_use_tls,
                )
            )
        return self._smtp_mailer

    @property
    def email_notifier(self) -> EmailNotifierPort:
        if self._email_notifier is not None:
            return self._email_notifier
        mailer = self._build_smtp_mailer()
        recipient = self._settings.email_admin_recipient
        if mailer is not None and recipient:
            self._email_notifier = SmtpEmailNotifier(mailer, recipient=recipient)
        else:
            # Default (or SMTP requested without a team inbox): log only.
            self._email_notifier = LoggingEmailNotifier()
        return self._email_notifier

    # ── Learning (Phase 4) ───────────────────────────────────────────
    @property
    def certificate_signer(self) -> CertificateSigner:
        if self._certificate_signer is not None:
            return self._certificate_signer
        if self._settings.cert_signer == "ed25519":
            key = self._settings.cert_ed25519_private_key
            if key is None:
                raise ValueError("cert_signer=ed25519 requires CERT_ED25519_PRIVATE_KEY")
            self._certificate_signer = Ed25519CertificateSigner(key.get_secret_value())
        elif self._settings.cert_signing_key is not None:
            self._certificate_signer = HmacCertificateSigner(
                secret=self._settings.cert_signing_key.get_secret_value()
            )
        else:
            self._certificate_signer = EphemeralCertificateSigner(
                environment=self._settings.environment
            )
        return self._certificate_signer

    @property
    def certificate_pdf_renderer(self) -> ReportlabCertificateRenderer:
        # Concrete type intentional: the renderer's structural cert view
        # satisfies both the learning and courses PDF renderer ports, so
        # the one instance wires into both contexts' use cases.
        if self._certificate_pdf_renderer is None:
            self._certificate_pdf_renderer = ReportlabCertificateRenderer()
        return self._certificate_pdf_renderer

    # ── DAO treasury (Phase 5) ───────────────────────────────────────
    @property
    def chain_reader(self) -> ChainReaderPort:
        if self._chain_reader is not None:
            return self._chain_reader
        if self._settings.chain_reader_provider == "web3py" and self._settings.base_rpc_url:
            inner: ChainReaderPort = Web3PyChainReader(
                rpc_url=self._settings.base_rpc_url,
                aave_pool_data_provider=self._settings.aave_pool_data_provider,
                uniswap_position_manager=self._settings.uniswap_v4_position_manager,
            )
        else:
            inner = FakeChainReader()
        self._chain_reader = CachingChainReader(
            inner=inner,
            ttl_s=self._settings.dao_snapshot_ttl_s,
        )
        return self._chain_reader

    # ── YouTube content (agent source material) ──────────────────────
    @property
    def youtube(self) -> YouTubeContentPort:
        if self._youtube is None:
            self._youtube = YouTubeContentClient()
        return self._youtube

    # ── Web search (SERPAPI — agent tool) ────────────────────────────
    @property
    def web_search(self) -> WebSearchPort | None:
        """SERPAPI client when a key is configured; ``None`` otherwise, so
        the /search endpoint degrades to 503 rather than failing opaquely."""
        if self._web_search is None and self._settings.serpapi_key is not None:
            self._web_search = SerpApiClient(
                api_key=self._settings.serpapi_key.get_secret_value(),
                http_client=self.http_client,
            )
        return self._web_search

    @property
    def access_reader(self) -> AccessReaderPort:
        # Stub reader (no access NFT for any address) until the web3py-backed
        # reader is wired — that needs BASE_RPC_URL + the access-NFT address.
        if self._access_reader is None:
            self._access_reader = FakeAccessReader()
        return self._access_reader

    # ── Marketplace / Stripe (Phase 6) ───────────────────────────────
    @property
    def stripe_checkout(self) -> StripeCheckoutPort:
        if self._stripe_checkout is not None:
            return self._stripe_checkout
        key = self._settings.stripe_secret_key
        if key is not None:
            self._stripe_checkout = StripeCheckoutClient(
                secret_key=key.get_secret_value(),
                http_client=self.http_client,
            )
        else:
            self._stripe_checkout = MockStripeCheckoutClient()
        return self._stripe_checkout

    @property
    def stripe_webhook_verifier(self) -> StripeWebhookVerifierPort:
        if self._stripe_webhook_verifier is not None:
            return self._stripe_webhook_verifier
        secret = self._settings.stripe_webhook_secret
        if secret is not None and secret.get_secret_value():
            self._stripe_webhook_verifier = StripeWebhookVerifier(
                signing_secret=secret.get_secret_value()
            )
        elif secret is None and self._settings.environment in ("local", "ci"):
            self._stripe_webhook_verifier = MockStripeWebhookVerifier()
        else:
            self._stripe_webhook_verifier = UnconfiguredStripeWebhookVerifier()
        return self._stripe_webhook_verifier

    @property
    def license_email_notifier(self) -> LicenseEmailNotifierPort:
        if self._license_email_notifier is not None:
            return self._license_email_notifier
        mailer = self._build_smtp_mailer()
        if mailer is not None:
            self._license_email_notifier = SmtpLicenseEmailNotifier(mailer)
        else:
            self._license_email_notifier = LoggingLicenseEmailNotifier()
        return self._license_email_notifier

    # ── AI chat (Phase 6) ─────────────────────────────────────────────
    @property
    def chat_llm(self) -> ChatLLMPort:
        if self._chat_llm is not None:
            return self._chat_llm
        key = self._settings.openai_api_key
        if key is not None:
            self._chat_llm = OpenAIChatClient(
                api_key=key.get_secret_value(),
                http_client=self.http_client,
                model=self._settings.openai_model,
                reasoning_effort=self._settings.openai_reasoning_effort,
            )
        else:
            self._chat_llm = StaticChatClient()
        return self._chat_llm

    @property
    def recommendations_cache(self) -> RecommendationsCache:
        # Process-scoped per-user TTL cache so app launch doesn't pay an LLM
        # round-trip on every /recommendations/me request (issue #257). Shared
        # by the endpoint and the chat-agent recommend tool so the same user
        # hits one cache.
        if self._recommendations_cache is None:
            self._recommendations_cache = RecommendationsCache(
                ttl_s=self._settings.recommendations_cache_ttl_s,
            )
        return self._recommendations_cache

    @property
    def vision(self) -> VisionPort:
        """OpenAI vision client when a key is configured; the static fallback
        otherwise (mirrors ``chat_llm``)."""
        if self._vision is not None:
            return self._vision
        key = self._settings.openai_api_key
        if key is not None:
            self._vision = OpenAIVisionClient(
                api_key=key.get_secret_value(),
                http_client=self.http_client,
                model=self._settings.openai_vision_model,
                reasoning_effort=self._settings.openai_reasoning_effort,
            )
        else:
            self._vision = StaticVisionClient()
        return self._vision

    @property
    def embedding(self) -> EmbeddingPort:
        """OpenAI embedding client when a key is configured; the deterministic
        static fallback otherwise (mirrors ``vision``). Used by Scan-to-Learn
        to embed the catalog + the query (issue #231)."""
        if self._embedding is not None:
            return self._embedding
        key = self._settings.openai_api_key
        if key is not None:
            self._embedding = OpenAIEmbeddingClient(
                api_key=key.get_secret_value(),
                http_client=self.http_client,
                model=self._settings.openai_embedding_model,
            )
        else:
            self._embedding = StaticEmbeddingClient()
        return self._embedding

    def catalog_index(self, build: Callable[[], CatalogSearchIndex]) -> CatalogSearchIndex:
        """The process-wide Scan-to-Learn index, built once via ``build`` and
        cached so the catalog is embedded a single time across requests."""
        if self._catalog_index is None:
            self._catalog_index = build()
        return self._catalog_index

    @property
    def text_extractor(self) -> TextExtractorPort:
        if self._text_extractor is None:
            self._text_extractor = MultiFormatTextExtractor()
        return self._text_extractor

    @property
    def matlab(self) -> MatlabPort:
        if self._matlab is None:
            self._matlab = MatlabBackendClient(
                base_url=self._settings.matlab_backend_url,
                http_client=self.http_client,
            )
        return self._matlab

    @property
    def python(self) -> PythonInterpreterPort:
        if self._python is None:
            self._python = PythonInterpreterClient(
                base_url=self._settings.python_interpreter_url,
                http_client=self.http_client,
            )
        return self._python

    @property
    def cyberflies(self) -> CyberfliesPort:
        if self._cyberflies is None:
            self._cyberflies = CyberfliesClient(
                base_url=self._settings.cyberflies_url,
                http_client=self.http_client,
            )
        return self._cyberflies

    @property
    def document_renderer(self) -> DocumentRendererPort:
        if self._document_renderer is None:
            self._document_renderer = ReportlabDocumentRenderer()
        return self._document_renderer

    @property
    def knowledge_search(self) -> KnowledgeSearchPort:
        if self._knowledge_search is None:
            # Real CyberRAG MCP client lands in a follow-up adapter; the
            # stub keeps the tool callable in v1.
            self._knowledge_search = StubKnowledgeSearch()
        return self._knowledge_search

    async def aclose(self) -> None:
        if self._service_token_provider is not None:
            await self._service_token_provider.stop()
        if self._http_client is not None:
            await self._http_client.aclose()
