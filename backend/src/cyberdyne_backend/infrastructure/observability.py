"""Sentry error monitoring.

Configuration-only, like ``logging.configure_logging``: the app factory calls
``init_sentry(settings)`` once, **before** the ``FastAPI`` object exists, and
nothing else in the codebase touches ``sentry_sdk``. In particular no call site
adds its own ``capture_exception`` — the FastAPI/Starlette integration already
reports unhandled exceptions, and doing both files two issues per failure.

The DSN is the on/off switch. Unset (local dev, CI, tests) → ``init_sentry`` is
a no-op and every SDK call is inert, so there is no ``if production`` branching
anywhere. See openspec/specs/observability.
"""

from __future__ import annotations

import logging
from collections.abc import Callable
from typing import TYPE_CHECKING, Any

import sentry_sdk
from sentry_sdk.integrations.logging import LoggingIntegration
from starlette.requests import ClientDisconnect

from cyberdyne_backend.infrastructure.settings import Settings

if TYPE_CHECKING:
    # Only defined under TYPE_CHECKING by the SDK itself; ``Event`` is the
    # TypedDict that ``before_send`` is contractually handed.
    from sentry_sdk._types import Event, Hint

logger = logging.getLogger("cyberdyne_backend.observability")

#: Infrastructure endpoints that must never open a transaction. The container
#: healthcheck alone hits ``/healthz`` every 30s per worker — tracing that is
#: pure quota burn with zero diagnostic value.
UNTRACED_PATHS: frozenset[str] = frozenset({"/healthz", "/readyz", "/metrics"})

#: Request headers redacted before an event leaves the process. Only reachable
#: when ``sentry_send_pii`` is on (headers aren't collected otherwise), but the
#: hook runs unconditionally so enabling PII can never leak a bearer token.
SENSITIVE_HEADERS: frozenset[str] = frozenset(
    {
        "authorization",
        "proxy-authorization",
        "cookie",
        "set-cookie",
        "x-api-key",
        "x-csrf-token",
    }
)

REDACTED = "[Filtered]"

_SamplingContext = dict[str, Any]


def _request_target(context: _SamplingContext) -> tuple[str | None, str]:
    """``(method, path)`` for a sampling decision.

    The ASGI integration puts the raw scope in the sampling context; falling
    back to the transaction name (``"GET /healthz"``) keeps the sampler correct
    for transactions started outside a request.
    """
    scope = context.get("asgi_scope") or {}
    method = scope.get("method")
    path = scope.get("path")
    if method and path:
        return method, path

    name = str((context.get("transaction_context") or {}).get("name") or "")
    head, _, tail = name.partition(" ")
    if tail:
        return head, tail
    return method, name


def build_traces_sampler(settings: Settings) -> Callable[[_SamplingContext], float]:
    """Per-request trace sampling: zero for infrastructure traffic, the
    configured rate for everything else.

    A sampler rather than a flat ``traces_sample_rate`` because the noisy paths
    here are known and fixed — spending the transaction budget on health probes,
    static media and CORS preflights is the usual way a Sentry quota evaporates.
    """
    rate = settings.sentry_traces_sample_rate
    media_prefix = settings.media_url_prefix.rstrip("/")

    def traces_sampler(context: _SamplingContext) -> float:
        method, path = _request_target(context)
        if method == "OPTIONS":
            return 0.0
        if path in UNTRACED_PATHS:
            return 0.0
        if media_prefix and (path == media_prefix or path.startswith(f"{media_prefix}/")):
            return 0.0
        return rate

    return traces_sampler


def _is_client_disconnect(hint: Hint) -> bool:
    exc_info = hint.get("exc_info")
    if not exc_info:
        return False
    return isinstance(exc_info[1], ClientDisconnect)


def before_send(event: Event, hint: Hint) -> Event | None:
    """Last gate before an event leaves the process.

    Drops client disconnects (normal traffic, not a fault) and redacts
    credential-bearing request headers. This is the only layer that protects
    against Sentry-side exposure — server-side scrubbing rules are a backstop,
    not a substitute.
    """
    if _is_client_disconnect(hint):
        return None

    headers = event.get("request", {}).get("headers")
    if isinstance(headers, dict):
        for name in list(headers):
            if name.lower() in SENSITIVE_HEADERS:
                headers[name] = REDACTED
    return event


def init_sentry(settings: Settings) -> bool:
    """Start the Sentry SDK. Returns whether it was started.

    Must run before the ``FastAPI`` object is constructed: the FastAPI,
    Starlette, SQLAlchemy, asyncpg and httpx integrations patch their targets at
    init time, so initialising from a router or a lifespan handler yields errors
    without transactions — and misses anything that fails during app assembly.
    """
    if not settings.sentry_dsn:
        return False

    sentry_sdk.init(
        dsn=settings.sentry_dsn,
        environment=settings.environment,
        release=settings.sentry_release,
        # Errors are never sampled; only transactions are. The sampler wins
        # over traces_sample_rate, so only one of the two is defined.
        traces_sampler=build_traces_sampler(settings),
        profile_session_sample_rate=settings.sentry_profiles_sample_rate,
        profile_lifecycle="trace",
        send_default_pii=settings.sentry_send_pii,
        before_send=before_send,
        enable_logs=settings.sentry_enable_logs,
        integrations=[
            LoggingIntegration(
                # Breadcrumbs from INFO up; `logger.error` still becomes an
                # issue (event_level default) — that is deliberate, it is how
                # handled-but-wrong situations surface.
                level=logging.INFO,
                # Sentry Logs floor. LOG_LEVEL=INFO plus per-worker translation
                # workers makes INFO log streaming expensive for little gain.
                sentry_logs_level=logging.WARNING,
            )
        ],
        # Mark our own frames as in-app so stack traces open on our code
        # rather than on a Starlette internal.
        in_app_include=["cyberdyne_backend"],
    )
    logger.info(
        "sentry initialised (environment=%s release=%s traces_rate=%s pii=%s)",
        settings.environment,
        settings.sentry_release or "unset",
        settings.sentry_traces_sample_rate,
        settings.sentry_send_pii,
    )
    return True
