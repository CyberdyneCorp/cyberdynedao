"""Missing secrets must refuse callers in shared environments, not wave them through."""

from __future__ import annotations

import json

import pytest

from cyberdyne_backend.domain.leads import CaptchaVerificationError
from cyberdyne_backend.domain.marketplace import StripeSignatureError
from cyberdyne_backend.infrastructure.container import Container
from cyberdyne_backend.infrastructure.settings import Settings

_EVENT = json.dumps({"id": "evt_1", "type": "checkout.session.completed"}).encode()


@pytest.mark.parametrize("environment", ["staging", "production"])
@pytest.mark.parametrize("secret", [None, ""])
def test_shared_environment_without_webhook_secret_refuses_events(
    environment: str, secret: str | None
) -> None:
    settings = Settings(environment=environment, stripe_webhook_secret=secret)
    with pytest.raises(StripeSignatureError, match="not configured"):
        Container(settings).stripe_webhook_verifier.verify(
            raw_body=_EVENT, signature_header="t=1,v1=00"
        )


def test_an_empty_webhook_secret_never_selects_the_mock() -> None:
    settings = Settings(environment="local", stripe_webhook_secret="")
    with pytest.raises(StripeSignatureError):
        Container(settings).stripe_webhook_verifier.verify(
            raw_body=_EVENT, signature_header="t=1,v1=00"
        )


def test_local_development_still_trusts_unsigned_events() -> None:
    settings = Settings(environment="local", stripe_webhook_secret=None)
    event = Container(settings).stripe_webhook_verifier.verify(
        raw_body=_EVENT, signature_header="t=1,v1=00"
    )
    assert event.stripe_event_id == "evt_1"


@pytest.mark.parametrize("secret", [None, ""])
async def test_turnstile_without_secret_refuses_every_token(secret: str | None) -> None:
    settings = Settings(captcha_provider="turnstile", captcha_secret=secret)
    with pytest.raises(CaptchaVerificationError, match="not configured"):
        await Container(settings).captcha_port.verify("any-token", None)
