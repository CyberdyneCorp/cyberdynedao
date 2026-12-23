"""Send the same requests to the Python and Rust services and compare the answers.

    PARITY_DATABASE_URL=postgresql://user:pass@host:port/seeded \\
        backend/.venv/bin/python backend-rs/tools/differential.py [--binary PATH]

The named database must be at Alembic's head and is only used as a template: each service gets
its own copy, dropped at the end. A step ``{"sql": ...}`` runs in both copies, to prepare rows or
to check those no answer shows. Exits non-zero when any answer differs, except in
steps whose ``accepted`` says why they may. A step's ``replies`` script the outside services (see
``stubs.py``), and the calls both services make to them are compared as well, unless
``accepted_calls`` says why they may differ. Operations the Rust service does not have yet are
counted, and fail the run only with ``--complete``.

``{"media": {"path": {"content" | "base64"}}}`` writes files below both media roots. ``hang_up``
closes the connection after that many events of a stream. Every request comes from an address of
its own, so that limits per address do not add up, unless ``address`` names one.
"""

from __future__ import annotations

import argparse
import asyncio
import hashlib
import hmac
import io
import itertools
import json
import os
import re
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from base64 import b64decode, urlsafe_b64decode
from collections.abc import Callable, Iterator
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from dataclasses import dataclass
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit, urlunsplit

import asyncpg
import httpx
import jwt
from cryptography.hazmat.primitives.asymmetric import rsa
from stubs import StubServer
from pypdf import PdfReader

ROOT = Path(__file__).resolve().parent.parent.parent
SCENARIOS = Path(__file__).resolve().parent / "scenarios"
OPENAPI = ROOT / "backend-rs" / "crates" / "http" / "contract" / "openapi.json"
HEADERS = ("content-type", "etag", "cache-control", "vary", "location", "content-disposition",
           "x-accel-buffering", "retry-after",
           "access-control-allow-origin", "access-control-allow-credentials",
           "access-control-allow-methods", "access-control-allow-headers", "access-control-max-age",
           "x-quota-meter", "x-quota-limit", "x-quota-remaining", "x-quota-reset")
METHODS = {"get", "post", "put", "patch", "delete", "options"}
STAMP = re.compile(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d{6})?(Z|\+00:00)")
# UUIDs, with and without hyphens, SHA-256 digests, and mock Stripe sessions.
IDENTIFIER = re.compile(
    r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|cs_mock_[0-9a-f]{24}"
    r"|\b(?:[0-9a-f]{64}|[0-9a-f]{32})\b"
)
CURSOR = re.compile(r'(?<="nextCursor": ")[\w=-]+(?=")')
# A signature of a digest of generated ids and times; that it verifies is a step of its own.
SIGNATURE = re.compile(r'(?<="signedPayload": ")[\w-]{43}(?=")')
STRIPE_SECRET = "whsec_parity"
# Credentials in the caller's shell would let a service reach the real thing.
INHERITED = ("PATH", "HOME", "LANG", "LC_ALL", "TMPDIR")


def stripe_signature(body: str, age: int) -> str:
    """What Stripe sends in ``Stripe-Signature`` for an event it signed ``age`` seconds ago."""
    then = int(time.time()) - age
    digest = hmac.new(STRIPE_SECRET.encode(), f"{then}.{body}".encode(), hashlib.sha256)
    return f"t={then},v1={digest.hexdigest()}"


def readable_cursor(match: re.Match[str]) -> str:
    """What a page cursor points at, so that generated ids and times in it compare as such."""
    return json.dumps(urlsafe_b64decode(match[0]).decode(), ensure_ascii=False)[1:-1]


class AuthServer:
    """Stands in for CyberdyneAuth: publishes a key set, signs tokens with it, and knows the
    profiles of the people it signs for."""

    def __init__(self) -> None:
        self.key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
        jwk = {**json.loads(jwt.algorithms.RSAAlgorithm.to_jwk(self.key.public_key())), "kid": "k"}
        document = json.dumps({"keys": [jwk]}).encode()

        auth = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                if self.path == "/.well-known/jwks.json":
                    answer = document
                elif self.path == "/api/v1/users/me":
                    answer = auth.profile(self.headers.get("authorization", ""))
                else:
                    answer = b""
                self.send_response(200 if answer else 404)
                self.end_headers()
                self.wfile.write(answer or b"{}")

            def log_message(self, *_: object) -> None:
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def profile(self, authorization: str) -> bytes:
        """``user2`` has none, as when the profile service fails."""
        token = authorization.removeprefix("Bearer ")
        claims = jwt.decode(token, options={"verify_signature": False})
        if claims.get("username") in (None, "user2"):
            return b""
        email = f"{claims['username']}@example.com"
        return json.dumps(
            {"id": claims["sub"], "email": email, "is_email_verified": True}
        ).encode()

    def token(self, who: str) -> str:
        """``user``, ``user2``, ``pro``, ``editor`` and ``admin`` are different, stable people;
        ``service`` is a machine."""
        now = int(time.time())
        claims: dict[str, Any] = {
            "iss": "cyberdyne-auth", "type": "access", "iat": now, "exp": now + 3600,
            "sub": str(uuid.uuid5(uuid.NAMESPACE_DNS, who)), "username": who,
        }
        if who == "editor":
            claims["scope"] = "editor"
        if who == "admin":
            claims["is_admin"] = True
        if who == "pro":
            claims["entitlements"] = ["pro"]
        if who == "service":
            claims |= {"type": "service", "sub": who, "client_id": who, "scope": "editor"}
            del claims["username"]
        return jwt.encode(claims, self.key, algorithm="RS256", headers={"kid": "k"})


def inherited_environment() -> dict[str, str]:
    return {name: os.environ[name] for name in INHERITED if name in os.environ}


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return int(probe.getsockname()[1])


@contextmanager
def service(command: list[str], port: int, env: dict[str, str], cwd: Path) -> Iterator[httpx.Client]:
    with tempfile.TemporaryFile() as log:
        process = subprocess.Popen(
            command, cwd=cwd, env={**inherited_environment(), **env}, stdout=log, stderr=log,
            start_new_session=True,
        )
        try:
            client = httpx.Client(base_url=f"http://127.0.0.1:{port}", timeout=20)
            deadline = time.monotonic() + 30
            while True:
                try:
                    client.get("/healthz").raise_for_status()
                    break
                except httpx.HTTPError:
                    if process.poll() is not None or time.monotonic() > deadline:
                        log.seek(0)
                        raise SystemExit(f"{command[0]} did not start:\n{log.read().decode()}")
                    time.sleep(0.1)
            yield client
        finally:
            os.killpg(process.pid, signal.SIGTERM)
            process.wait(10)


def scenarios() -> Iterator[tuple[str, list[dict[str, Any]]]]:
    """Every argument-free read as each kind of caller, then the hand-written flows."""
    document = json.loads(OPENAPI.read_bytes())
    for path, operations in document["paths"].items():
        if "get" in operations and "{" not in path:
            steps = [{"get": path, "as": who} for who in (None, "user", "editor")]
            yield f"read {path}", steps
    for file in sorted(SCENARIOS.glob("*.json")):
        for name, steps in json.loads(file.read_text()).items():
            yield f"{file.stem}: {name}", steps


def plain(value: Any) -> str:
    return value.isoformat() if isinstance(value, datetime) else str(value)


def query(url: str, sql: str) -> list[dict[str, Any]]:
    async def rows() -> list[dict[str, Any]]:
        connection = await asyncpg.connect(url)
        try:
            return [dict(row) for row in await connection.fetch(sql)]
        finally:
            await connection.close()

    # The caller already runs in an event loop.
    with ThreadPoolExecutor(1) as executor:
        return json.loads(json.dumps(executor.submit(asyncio.run, rows()).result(), default=plain))


@dataclass
class Service:
    client: httpx.Client
    stub: StubServer
    database: str
    media: Path


class Side:
    """One service with its database and outside services, and the values its answers gave to
    ``{names}`` used by later steps."""

    def __init__(self, service: Service, tokens: dict[str, str]) -> None:
        self.client, self.stub, self.tokens = service.client, service.stub, tokens
        self.database, self.media = service.database, service.media
        self.saved: dict[str, str] = {}
        self.identifiers: dict[str, str] = {}

    def _fill(self, value: Any) -> Any:
        text = json.dumps(value)
        for name, saved in self.saved.items():
            text = text.replace("{" + name + "}", saved)
        return json.loads(text)

    def write_media(self, files: dict[str, dict[str, Any]]) -> None:
        for path, file in files.items():
            target = self.media / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(file_content(**file))

    def send(self, step: dict[str, Any], address: str) -> httpx.Response:
        method = next(iter(METHODS & step.keys()))
        headers = {"X-Forwarded-For": step.get("address", address), **step.get("headers", {})}
        if step.get("as"):
            headers["Authorization"] = f"Bearer {self.tokens[step['as']]}"
        kwargs: dict[str, Any] = {"json": self._fill(step["json"])} if "json" in step else {}
        if "text" in step:
            kwargs["content"] = step["text"] * step.get("repeat", 1)
        if "stripe" in step:
            # An event signed with the secret both services know, ``age`` seconds ago.
            event = step["stripe"]
            body = event if isinstance(event, str) else json.dumps(self._fill(event))
            kwargs["content"] = body
            headers["Stripe-Signature"] = stripe_signature(body, step.get("age", 0))
        self.stub.script(step.get("replies", []))
        if "files" in step:
            kwargs["files"] = [form_file(**file) for file in step["files"]]
        request = self.client.build_request(
            method.upper(), self._fill(step[method]), headers=headers, **kwargs
        )
        if "hang_up" in step:
            return self._hang_up(request, step)
        response = self.client.send(request)
        self._save(step, response.json)
        return response

    def _hang_up(self, request: httpx.Request, step: dict[str, Any]) -> httpx.Response:
        response = self.client.send(request, stream=True)
        text = ""
        for chunk in response.iter_text():
            text += chunk
            if text.count("\n\n") >= step["hang_up"]:
                break
        response.close()
        # Long enough for a stream nobody stopped to reach its end.
        time.sleep(sum(r.get("pause", 0) * (len(r.get("sse", [])) + 1) for r in step["replies"]))
        events = "\n\n".join(text.split("\n\n")[: step["hang_up"]])
        headers = {k: v for k, v in response.headers.items() if k != "transfer-encoding"}
        return httpx.Response(response.status_code, headers=headers, text=events, request=request)

    def rows(self, step: dict[str, Any]) -> str:
        rows = query(self.database, self._fill(step["sql"]))
        self._save(step, lambda: rows)
        text = json.dumps(rows, ensure_ascii=False)
        return STAMP.sub("<time>", IDENTIFIER.sub(self._identifier, text))

    def _save(self, step: dict[str, Any], answer: Callable[[], Any]) -> None:
        for name, pointer in step.get("save", {}).items():
            value = answer()
            for part in pointer.strip("/").split("/"):
                value = value[int(part)] if isinstance(value, list) else value[part]
            self.saved[name] = str(value)

    def _identifier(self, match: re.Match[str]) -> str:
        # Generated ids differ, but must be the same id wherever they appear.
        return self.identifiers.setdefault(match[0], f"<id {len(self.identifiers)}>")

    def view(self, response: httpx.Response, step: dict[str, Any]) -> dict[str, Any]:
        exact = step.get("exact", False)
        headers = {name: response.headers.get(name) for name in HEADERS}
        if (location := headers["location"]) and not exact:
            # Python names its own address in redirects, which each side has a different one of.
            headers["location"] = location.removeprefix(str(response.request.url.copy_with(raw_path=b"/")).rstrip("/"))
        if not response.content:
            headers["content-type"] = None  # FastAPI names a type even for an empty 204.
        content_type = headers["content-type"] or ""
        if content_type.startswith("application/json"):
            body = response.text if exact else json.dumps(response.json(), ensure_ascii=False)
        elif content_type.startswith("application/pdf"):
            body = pdf_view(response.content)
        else:
            body = response.text
        if not exact:
            headers["etag"] = headers["etag"] and "present"
            body = SIGNATURE.sub("<signature>", CURSOR.sub(readable_cursor, body))
            if named := headers["content-disposition"]:
                headers["content-disposition"] = IDENTIFIER.sub(self._identifier, named)
            body = STAMP.sub("<time>", IDENTIFIER.sub(self._identifier, body))
        calls = [] if "accepted_calls" in step else self.stub.seen()
        # The order of keys means nothing to these services.
        sent = json.dumps(calls, ensure_ascii=False, sort_keys=True)
        sent = STAMP.sub("<time>", IDENTIFIER.sub(self._identifier, sent))
        return {"status": response.status_code, "headers": headers, "body": body, "calls": sent}


def difference(python: dict[str, Any], rust: dict[str, Any]) -> str:
    for part in ("status", "headers", "body", "calls"):
        if python[part] != rust[part]:
            a, b = str(python[part]), str(rust[part])
            at = next((i for i, (x, y) in enumerate(zip(a, b, strict=False)) if x != y), 0)
            start = max(0, at - 60)
            return f"{part}\n      python: {a[start : at + 160]}\n      rust:   {b[start : at + 160]}"
    return ""


def file_content(content: str = "", base64: str = "", size: int = 0) -> bytes:
    """``content``, or what ``base64`` encodes, padded to ``size``."""
    return (b64decode(base64) or content.encode()).ljust(size, b".")


def form_file(
    field: str, name: str | None, type: str, **content: Any
) -> tuple[str, tuple[str | None, bytes, str]]:
    """A part of a multipart form. Without a name it is text."""
    return field, (name, file_content(**content), type)


def pdf_view(content: bytes) -> str:
    """The page size, and each piece of text with its position, font and size."""
    pieces: list[tuple[int | None, int, str]] = []

    def visit(text: str, _: object, matrix: list[float], font: dict | None, size: float) -> None:
        if text.strip():
            name = font["/BaseFont"] if font else None
            # A centred line starts where the letters of its generated id say.
            left = None if IDENTIFIER.search(text) else round(matrix[4])
            pieces.append((left, round(matrix[5]), f"{text.strip()} {name} {size:g}"))

    pages = PdfReader(io.BytesIO(content)).pages
    sizes = [[round(float(side)) for side in page.mediabox] for page in pages]
    for page in pages:
        page.extract_text(visitor_text=visit)
    return f"{sizes} {pieces}"


def template_of(path: str) -> re.Pattern[str]:
    return re.compile(re.sub(r"\\\{[^}]+\\\}", "[^/]+", re.escape(path)) + "$")


def compare(python: Service, rust: Service, tokens: dict[str, str], only: str) -> tuple:
    document = json.loads(OPENAPI.read_bytes())
    operations = [(m, p) for p, ops in document["paths"].items() for m in ops if m in METHODS]
    # A literal path is a better match than a template: /courses/progress is not a {slug}.
    operations.sort(key=lambda operation: operation[1].count("{"))
    patterns = [(method, path, template_of(path)) for method, path in operations]
    covered, failures, accepted, compared = set(), [], [], 0
    addresses = (f"10.{n >> 16}.{n >> 8 & 255}.{n & 255}" for n in itertools.count(1))
    for name, steps in scenarios():
        if only not in name:
            continue
        left, right = Side(python, tokens), Side(rust, tokens)
        for number, step in enumerate(steps):
            if "sql" in step:
                a, b = left.rows(step), right.rows(step)
                compared += 1
                if a != b:
                    failures.append(f"{name} [{number}] rows differ\n      python: {a}\n"
                                    f"      rust:   {b}")
                continue
            if "media" in step:
                left.write_media(step["media"])
                right.write_media(step["media"])
                continue
            method, address = next(iter(METHODS & step.keys())), next(addresses)
            expected = left.send(step, address)
            path = urlsplit(str(expected.request.url)).path
            operation = next(
                ((m, p) for m, p, pattern in patterns if m == method and pattern.match(path)), None
            )
            try:
                actual = right.send(step, address)
            except (KeyError, IndexError, ValueError, TypeError) as error:
                failures.append(f"{name} [{number}] {method} {path}: could not save: {error!r}")
                break
            covered.add(operation)
            compared += 1
            found = difference(left.view(expected, step), right.view(actual, step))
            if "accepted_calls" in step:
                accepted.append(f"{name} [{number}] calls: {step['accepted_calls']}")
            if found and "accepted" in step:
                accepted.append(f"{name} [{number}]: {step['accepted']}")
            elif found:
                failures.append(f"{name} [{number}] {method.upper()} {path} differs in {found}")
    return {o for o in covered if o}, failures, accepted, compared, len(operations)


async def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", default=str(ROOT / "backend-rs/target/debug/cyberdyne-server"))
    parser.add_argument("--only", default="", help="run scenarios whose name contains this")
    parser.add_argument("--complete", action="store_true", help="fail on unported operations")
    args = parser.parse_args()

    source = urlsplit(os.environ["PARITY_DATABASE_URL"])
    template = source.path.lstrip("/")
    server = await asyncpg.connect(urlunsplit(source._replace(path="/postgres")))
    names = {side: f"parity_{side}_{uuid.uuid4().hex[:8]}" for side in ("python", "rust")}
    urls = {side: urlunsplit(source._replace(path=f"/{name}")) for side, name in names.items()}
    auth = AuthServer()
    tokens = {who: auth.token(who) for who in ("user", "user2", "pro", "editor", "admin", "service")}
    media = tempfile.TemporaryDirectory()
    common = {
        "ENVIRONMENT": "ci", "LOG_LEVEL": "WARNING", "CYBERDYNE_AUTH_BASE_URL": auth.url,
        "CERT_SIGNING_KEY": "parity", "TRANSLATION_WORKER_COUNT": "0",
        "PYTHONDONTWRITEBYTECODE": "1", "XDG_CACHE_HOME": media.name, "STRIPE_WEBHOOK_SECRET": STRIPE_SECRET,
        "DAO_TREASURY_ADDRESS": "0xABCdef0000000000000000000000000000000001",
        "DAO_HOLDERS_COUNT": "42",
    }
    ports = {side: str(free_port()) for side in names}
    stubs = {side: StubServer() for side in names}
    envs = {
        side: {**common, **stubs[side].environment(), "PORT": ports[side], "MEDIA_ROOT": f"{media.name}/{side}",
               "DATABASE_URL": url.replace("postgresql://", "postgresql+asyncpg://")}
        for side, url in urls.items()
    }
    try:
        for name in names.values():
            await server.execute(f'CREATE DATABASE "{name}" TEMPLATE "{template}"')
        subprocess.run([args.binary, "migrate"], check=True,
                       env={**inherited_environment(), **envs["rust"]})
        uvicorn = [str(ROOT / "backend/.venv/bin/uvicorn"), "python_service:app",
                   "--app-dir", str(Path(__file__).resolve().parent), "--host", "127.0.0.1", "--port", ports["python"]]
        with (
            service(uvicorn, int(ports["python"]), envs["python"], ROOT / "backend") as python,
            service([args.binary, "serve", "--host", "127.0.0.1"], int(ports["rust"]),
                    envs["rust"],
                    Path(media.name)) as rust,
        ):
            left, right = (
                Service(client, stubs[side], urls[side], Path(media.name) / side)
                for side, client in (("python", python), ("rust", rust))
            )
            covered, failures, accepted, compared, total = compare(
                left, right, tokens, args.only
            )
    finally:
        for name in names.values():
            await server.execute(f'DROP DATABASE IF EXISTS "{name}" WITH (FORCE)')
        await server.close()
        media.cleanup()

    for failure in failures:
        print(f"DIFFERENT {failure}")
    for reason in accepted:
        print(f"accepted  {reason}")
    print(f"{compared} answers compared, {len(failures)} different; "
          f"{len(covered)} of {total} operations covered")
    return 1 if failures or (args.complete and len(covered) < total) else 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
