"""Record the Python service's HTTP contract for the Rust one.

    backend/.venv/bin/python backend-rs/tools/export_contract.py

Writes the OpenAPI document and docs pages the Rust service publishes, and a set of requests
with the exact validation errors FastAPI gives for them, derived from every operation.
"""

from __future__ import annotations

import asyncio
import json
import os
import tempfile
from pathlib import Path
from typing import Any

os.environ.update(
    DATABASE_URL="sqlite+aiosqlite:///:memory:",
    ENVIRONMENT="ci",
    LOG_LEVEL="ERROR",
    MEDIA_ROOT=tempfile.mkdtemp(),
)

from fastapi.dependencies.utils import request_body_to_args, request_params_to_args
from fastapi.encoders import jsonable_encoder
from fastapi.routing import APIRoute
from fastapi.testclient import TestClient
from starlette.datastructures import QueryParams

from cyberdyne_backend.main import create_app

HTTP = Path(__file__).resolve().parent.parent / "crates" / "http"
UUID = "550e8400-e29b-41d4-a716-446655440000"
ODD_VALUES = (None, 5, 5.5, True, "", "x", "7", " 5 ", "2026-01-02T03:04:05Z", UUID, [], {}, ["x"])
ODD_QUERY = ("", "0", "5", "-1", "101", "100000", "abc", "5.0", "5.5", "true", "x" * 300, UUID)


def _resolve(schema: dict[str, Any], document: dict[str, Any]) -> dict[str, Any]:
    while "$ref" in schema:
        schema = document["components"]["schemas"][schema["$ref"].rsplit("/", 1)[-1]]
    return schema


def _example(schema: dict[str, Any], document: dict[str, Any]) -> Any:
    """A valid value, so that each case breaks one thing only."""
    schema = _resolve(schema, document)
    if "anyOf" in schema:
        return _example(schema["anyOf"][0], document)
    if "enum" in schema:
        return schema["enum"][0]
    if "const" in schema:
        return schema["const"]
    kind = schema.get("type")
    if kind == "object":
        properties = schema.get("properties", {})
        return {name: _example(value, document) for name, value in properties.items()}
    if kind == "array":
        return [_example(schema["items"], document)] * max(1, schema.get("minItems", 0))
    if kind == "string":
        if schema.get("format") in ("uuid", "date-time"):
            return UUID if schema["format"] == "uuid" else "2026-01-02T03:04:05Z"
        return "a@b.co" if "pattern" in schema else "x" * max(1, schema.get("minLength", 0))
    return {"integer": schema.get("minimum", 1), "number": 1.5, "boolean": True}.get(kind, "x")


def _bounds(schema: dict[str, Any], document: dict[str, Any]) -> list[Any]:
    schema = _resolve(schema, document)
    if "anyOf" in schema:
        schema = _resolve(schema["anyOf"][0], document)
    out: list[Any] = []
    if "maxLength" in schema and schema["maxLength"] <= 300:
        out.append("é" * (schema["maxLength"] + 1))
    if "maxItems" in schema and schema["maxItems"] <= 20:
        out.append([_example(schema["items"], document)] * (schema["maxItems"] + 1))
    out += [schema[key] + step for key, step in (("minimum", -1), ("maximum", 1)) if key in schema]
    if schema.get("type") == "array":
        items = _resolve(schema["items"], document)
        if items.get("type") == "object":
            out.append([{}])
    return out


def _bodies(schema: dict[str, Any], document: dict[str, Any]) -> list[Any]:
    valid = _example(schema, document)
    cases: list[Any] = [None, [], "x", {}, valid, {**valid, "unknownField": 1}]
    snake = {"".join("_" + c.lower() if c.isupper() else c for c in k): v for k, v in valid.items()}
    if snake != valid:
        cases.append(snake)
    for name, value in _resolve(schema, document).get("properties", {}).items():
        cases += [{**valid, name: odd} for odd in (*ODD_VALUES, *_bounds(value, document))]
        cases.append({key: item for key, item in valid.items() if key != name})
    return cases


async def _cases(route: APIRoute, document: dict[str, Any]) -> list[dict[str, Any]]:
    method = next(iter(route.methods - {"HEAD"}))
    operation = document["paths"][route.path_format][method.lower()]
    flat = route.dependant
    for dependency in route.dependant.dependencies:
        flat.query_params.extend(
            p for p in dependency.query_params if p.alias not in {q.alias for q in flat.query_params}
        )
    out = []

    def record(**case: Any) -> None:
        out.append({"method": method, "path": route.path_format, **case})

    for parameter in flat.path_params:
        for value in ("x", UUID, "5"):
            _, errors = request_params_to_args([parameter], {parameter.alias: value})
            record(param={parameter.alias: value}, errors=jsonable_encoder(errors))
    for parameter in flat.query_params:
        for value in ODD_QUERY:
            pairs = [(parameter.alias, value)]
            _, errors = request_params_to_args([parameter], QueryParams(pairs))
            record(query=pairs, errors=jsonable_encoder(errors))
    content = operation.get("requestBody", {}).get("content", {})
    if "application/json" in content:
        for body in _bodies(content["application/json"]["schema"], document):
            _, errors = await request_body_to_args(
                body_fields=flat.body_params,
                received_body=body,
                embed_body_fields=route._embed_body_fields,
            )
            record(body=body, errors=jsonable_encoder(errors))
    return out


async def main() -> None:
    app = create_app()
    client = TestClient(app)
    (HTTP / "contract" / "openapi.json").write_bytes(client.get("/openapi.json").content)
    (HTTP / "contract" / "docs.html").write_bytes(client.get("/docs").content)
    (HTTP / "contract" / "oauth2-redirect.html").write_bytes(
        client.get("/docs/oauth2-redirect").content
    )
    document = client.get("/openapi.json").json()
    cases = [c for r in app.routes if isinstance(r, APIRoute) for c in await _cases(r, document)]
    lines = ",\n".join(json.dumps(c, ensure_ascii=False, separators=(",", ":")) for c in cases)
    (HTTP / "tests" / "fixtures" / "validation.json").write_text(f"[\n{lines}\n]\n")
    print(f"{len(cases)} cases, {sum(1 for c in cases if c['errors'])} with errors")


if __name__ == "__main__":
    asyncio.run(main())
