"""Sentry wiring: the DSN is the only on/off switch, infrastructure traffic is
never traced, and credentials never leave the process.

No network anywhere — the SDK is inert without a DSN, and the one test that
asserts real reporting installs a capturing transport.
"""

from __future__ import annotations

from typing import Any

import pytest
import sentry_sdk
from pydantic import ValidationError
from sentry_sdk.transport import Transport
from starlette.requests import ClientDisconnect

from cyberdyne_backend.infrastructure.observability import (
    REDACTED,
    UNTRACED_PATHS,
    before_send,
    build_traces_sampler,
    init_sentry,
)
from cyberdyne_backend.infrastructure.settings import Settings


def _asgi_context(path: str, method: str = "GET") -> dict[str, Any]:
    return {
        "asgi_scope": {"type": "http", "method": method, "path": path},
        "transaction_context": {"name": f"{method} {path}"},
    }


class _CapturingTransport(Transport):
    """Collects envelopes instead of sending them."""

    def __init__(self, options: dict[str, Any] | None = None) -> None:
        super().__init__(options)
        self.envelopes: list[Any] = []

    def capture_envelope(self, envelope: Any) -> None:
        self.envelopes.append(envelope)


@pytest.fixture
def _uninitialised_sentry() -> Any:
    """Restore the global client so an init here can't leak into other tests."""
    previous = sentry_sdk.get_global_scope().client
    try:
        yield
    finally:
        sentry_sdk.get_global_scope().set_client(previous)


# ── The DSN is the switch ─────────────────────────────────────────────────


def test_no_dsn_starts_no_client(_uninitialised_sentry: None) -> None:
    started = init_sentry(Settings(environment="local"))

    assert started is False
    assert not sentry_sdk.get_client().is_active()


def test_empty_dsn_is_treated_as_unset(_uninitialised_sentry: None) -> None:
    # Coolify materialises an unset variable as an empty string, not as a
    # missing key — that must stay "off", not crash on an invalid DSN.
    assert init_sentry(Settings(environment="production", sentry_dsn="")) is False


def test_dsn_starts_a_client(_uninitialised_sentry: None) -> None:
    settings = Settings(
        environment="staging",
        sentry_dsn="https://public@example.invalid/1",
        sentry_release="backend@abc123",
    )

    assert init_sentry(settings) is True
    client = sentry_sdk.get_client()
    assert client.is_active()
    assert client.options["environment"] == "staging"
    assert client.options["release"] == "backend@abc123"
    # Errors must not be sampled, and the sampler — not a flat rate — decides
    # transactions.
    assert client.options["traces_sample_rate"] is None
    assert callable(client.options["traces_sampler"])


def test_pii_is_off_by_default(_uninitialised_sentry: None) -> None:
    init_sentry(Settings(sentry_dsn="https://public@example.invalid/1"))

    assert sentry_sdk.get_client().options["send_default_pii"] is False


# ── Trace sampling ────────────────────────────────────────────────────────


@pytest.mark.parametrize("path", sorted(UNTRACED_PATHS))
def test_infrastructure_probes_are_never_traced(path: str) -> None:
    sampler = build_traces_sampler(Settings(sentry_traces_sample_rate=1.0))

    assert sampler(_asgi_context(path)) == 0.0


def test_media_mount_is_never_traced() -> None:
    sampler = build_traces_sampler(
        Settings(sentry_traces_sample_rate=1.0, media_url_prefix="/media")
    )

    assert sampler(_asgi_context("/media/courses/x/diagram.png")) == 0.0
    assert sampler(_asgi_context("/media")) == 0.0
    # Not the media mount, despite the shared prefix.
    assert sampler(_asgi_context("/mediation")) == 1.0


def test_cors_preflight_is_never_traced() -> None:
    sampler = build_traces_sampler(Settings(sentry_traces_sample_rate=1.0))

    assert sampler(_asgi_context("/api/v1/learning/courses", method="OPTIONS")) == 0.0


def test_api_requests_use_the_configured_rate() -> None:
    sampler = build_traces_sampler(Settings(sentry_traces_sample_rate=0.25))

    assert sampler(_asgi_context("/api/v1/learning/courses")) == 0.25


def test_sampler_falls_back_to_the_transaction_name() -> None:
    """Transactions started outside a request carry no asgi_scope."""
    sampler = build_traces_sampler(Settings(sentry_traces_sample_rate=0.5))

    assert sampler({"transaction_context": {"name": "GET /healthz"}}) == 0.0
    assert sampler({"transaction_context": {"name": "translate_course"}}) == 0.5
    assert sampler({}) == 0.5


# ── before_send ───────────────────────────────────────────────────────────


def test_credential_headers_are_redacted() -> None:
    event = {
        "request": {
            "url": "https://dao.backend.example/api/v1/me",
            "headers": {
                "Authorization": "Bearer super-secret-token",
                "Cookie": "access_token=super-secret-cookie",
                "X-Api-Key": "k-123",
                "X-CSRF-Token": "c-123",
                "User-Agent": "curl/8.6",
            },
        }
    }

    result = before_send(event, {})

    assert result is not None
    headers = result["request"]["headers"]
    assert headers["Authorization"] == REDACTED
    assert headers["Cookie"] == REDACTED
    assert headers["X-Api-Key"] == REDACTED
    assert headers["X-CSRF-Token"] == REDACTED
    # Non-sensitive context is preserved — a scrubbed event is still useful.
    assert headers["User-Agent"] == "curl/8.6"
    assert result["request"]["url"] == "https://dao.backend.example/api/v1/me"


def test_events_without_a_request_pass_through() -> None:
    event = {"message": "translation worker crashed"}

    assert before_send(event, {}) == event


def test_client_disconnects_are_dropped() -> None:
    exc = ClientDisconnect()

    assert before_send({"message": "x"}, {"exc_info": (type(exc), exc, None)}) is None


def test_real_exceptions_are_kept() -> None:
    exc = ValueError("boom")

    assert before_send({"message": "x"}, {"exc_info": (type(exc), exc, None)}) is not None


# ── Settings validation ───────────────────────────────────────────────────


@pytest.mark.parametrize(
    "field",
    ["sentry_traces_sample_rate", "sentry_profiles_sample_rate"],
)
@pytest.mark.parametrize("value", [-0.1, 1.5])
def test_out_of_range_sample_rates_are_rejected(field: str, value: float) -> None:
    with pytest.raises(ValidationError):
        Settings(**{field: value})


def test_sample_rate_defaults_are_conservative() -> None:
    settings = Settings()

    assert settings.sentry_dsn is None
    assert settings.sentry_traces_sample_rate == 0.1
    assert settings.sentry_profiles_sample_rate == 0.1
    assert settings.sentry_send_pii is False


def test_missing_dsn_is_not_a_production_guardrail_problem() -> None:
    """Running without error monitoring is deliberate, not a broken mock."""
    settings = Settings(
        environment="production",
        chain_reader_provider="web3py",
        captcha_provider="turnstile",
        stripe_secret_key="sk_live_x",
        stripe_webhook_secret="whsec_x",
        openai_api_key="sk-openai-x",
    )

    assert settings.sentry_dsn is None
    assert settings.mock_adapter_problems() == []


# ── End to end through the app ────────────────────────────────────────────


def test_unhandled_route_error_is_captured_once(_uninitialised_sentry: None) -> None:
    from fastapi import FastAPI
    from starlette.testclient import TestClient

    transport = _CapturingTransport()
    sentry_sdk.init(
        dsn="https://public@example.invalid/1",
        environment="ci",
        transport=transport,
        before_send=before_send,
    )

    app = FastAPI()

    @app.get("/boom")
    async def boom() -> None:
        raise RuntimeError("deliberate")

    with TestClient(app, raise_server_exceptions=False) as client:
        client.get("/boom")

    sentry_sdk.flush(timeout=2.0)

    error_events = [
        item.payload.json
        for envelope in transport.envelopes
        for item in envelope.items
        if item.type == "event" and (item.payload.json or {}).get("exception")
    ]
    assert len(error_events) == 1
    assert error_events[0]["environment"] == "ci"
