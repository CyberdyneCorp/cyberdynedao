"""A learner's chat session opens for that learner only.

Goes through the app's own wiring, so forgetting to pass the caller on fails here.
"""

from __future__ import annotations

import uuid
from datetime import UTC, datetime

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from cyberdyne_backend.adapters.outbound.auth.jwks_verifier import JwksTokenVerifier
from cyberdyne_backend.adapters.outbound.auth.profile_client import CyberdyneAuthProfileClient
from cyberdyne_backend.domain.auth_identity import UserPrincipal

pytestmark = pytest.mark.integration

_OWNER = {"Authorization": f"Bearer {uuid.uuid4()}"}
_OTHER = {"Authorization": f"Bearer {uuid.uuid4()}"}
_ANONYMOUS: dict[str, str] = {}
_MESSAGE = {"content": "hello"}


@pytest.fixture
def client(app: FastAPI, _prepared_schema: None, monkeypatch: pytest.MonkeyPatch) -> TestClient:
    """The bearer token is the user's id."""

    async def introspect(_self: object, token: str) -> UserPrincipal:
        return UserPrincipal(
            user_id=uuid.UUID(token),
            username="learner",
            scopes=frozenset(),
            audience=None,
            expires_at=datetime(2999, 1, 1, tzinfo=UTC),
        )

    async def get_profile(_self: object, _token: str) -> None:
        return None

    monkeypatch.setattr(JwksTokenVerifier, "introspect", introspect)
    monkeypatch.setattr(CyberdyneAuthProfileClient, "get_profile", get_profile)
    return TestClient(app)


def _start(client: TestClient, prefix: str, headers: dict[str, str]) -> str:
    started = client.post(f"/api/v1/{prefix}/sessions", headers=headers)
    assert started.status_code == 201, started.text
    return f"/api/v1/{prefix}/sessions/{started.json()['sessionId']}"


@pytest.mark.parametrize("stranger", [_OTHER, _ANONYMOUS])
def test_tutor_session_is_closed_to_others(client: TestClient, stranger: dict[str, str]) -> None:
    session = _start(client, "chat", _OWNER)
    missing = f"/api/v1/chat/sessions/{uuid.uuid4()}"

    assert client.get(session, headers=stranger).status_code == 404
    assert client.post(f"{session}/messages", json=_MESSAGE, headers=stranger).status_code == 404
    streamed = client.post(f"{session}/messages/stream", json=_MESSAGE, headers=stranger)
    assert '"type": "error"' in streamed.text
    assert "no chat session" in streamed.text
    # Nothing tells a stranger's session from one that does not exist.
    assert client.get(missing, headers=stranger).status_code == 404
    # And nothing was written into it.
    assert client.get(session, headers=_OWNER).json()["messages"] == []


def test_owner_reads_and_continues(client: TestClient) -> None:
    session = _start(client, "chat", _OWNER)
    assert client.post(f"{session}/messages", json=_MESSAGE, headers=_OWNER).status_code == 200
    assert len(client.get(session, headers=_OWNER).json()["messages"]) == 2


def test_anonymous_session_opens_by_its_id(client: TestClient) -> None:
    # Also after signing in, so a conversation begun before is not lost.
    session = _start(client, "chat", _ANONYMOUS)
    assert client.post(f"{session}/messages", json=_MESSAGE).status_code == 200
    assert client.get(session).status_code == 200
    assert client.get(session, headers=_OWNER).status_code == 200


def test_agent_session_is_closed_to_others(client: TestClient) -> None:
    session = _start(client, "agent", _OWNER)
    assert client.get(session, headers=_OWNER).status_code == 200
    assert client.get(session, headers=_OTHER).status_code == 404
    assert client.post(f"{session}/messages", json=_MESSAGE, headers=_OTHER).status_code == 404
