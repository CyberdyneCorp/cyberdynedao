"""Regression: input the domain refuses is the caller's error, not a server fault."""

from __future__ import annotations

import uuid
from datetime import UTC, datetime

import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from cyberdyne_backend.adapters.inbound.middleware.auth import require_editor, require_principal
from cyberdyne_backend.domain.auth_identity import UserPrincipal

pytestmark = pytest.mark.integration

_EDITOR = UserPrincipal(
    user_id=uuid.uuid4(),
    username="editor",
    scopes=frozenset({"editor"}),
    audience=None,
    expires_at=datetime(2999, 1, 1, tzinfo=UTC),
)
_COURSE = {"slug": "course", "title": "Course", "description": "d", "level": "Beginner"}
_LESSON = {"title": "Lesson", "lessonType": "text", "textBody": "body", "sortOrder": 0}


@pytest.fixture
def client(app: FastAPI, _prepared_schema: None) -> TestClient:
    app.dependency_overrides[require_editor] = lambda: _EDITOR
    app.dependency_overrides[require_principal] = lambda: _EDITOR
    return TestClient(app)


def test_unknown_notebook_type_filter(client: TestClient) -> None:
    refused = client.get("/api/v1/notebook/notes?type=nope")
    assert refused.status_code == 422
    assert "unknown note type" in refused.json()["detail"]


@pytest.mark.parametrize("blank", [{"title": "  "}, {"bodyMd": "  "}])
def test_blank_blog_post(client: TestClient, blank: dict[str, str]) -> None:
    post = {"title": "Post", "bodyMd": "text", "excerpt": "e", "categorySlug": "news", **blank}
    assert client.post("/api/v1/admin/blog/posts", json=post).status_code == 422


def test_blank_course_and_lesson_titles(client: TestClient) -> None:
    blank = {"title": "  "}
    courses = "/api/v1/admin/courses"
    assert client.post(courses, json={**_COURSE, **blank}).status_code == 422
    assert client.post(courses, json=_COURSE).status_code == 201
    assert client.patch(f"{courses}/course", json=blank).status_code == 422
    assert client.post(f"{courses}/course/lessons", json={**_LESSON, **blank}).status_code == 422
    added = client.post(f"{courses}/course/lessons", json=_LESSON)
    assert added.status_code == 201, added.text
    lesson = added.json().get("lessons", [added.json()])[-1]["id"]
    assert client.patch(f"{courses}/course/lessons/{lesson}", json=blank).status_code == 422


def test_revoking_an_unknown_license(client: TestClient) -> None:
    path = f"/api/v1/admin/marketplace/licenses/{uuid.uuid4()}/revoke"
    assert client.post(path).status_code == 404
