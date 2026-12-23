"""Compare the translation workers and the Academy commands of the Python and Rust services.

    PARITY_DATABASE_URL=postgresql://user:pass@host:port/seeded \\
        backend/.venv/bin/python backend-rs/tools/academy_parity.py [--binary PATH]

Both sides translate the same courses with a scripted model, one job at a time so that the order
is certain; jobs, stored translations and requests to the model must be equal. Then each tool
backs up the same Academy and restores the other's file. The named database is only a template.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import uuid
from collections.abc import AsyncIterator, Iterator
from contextlib import asynccontextmanager, contextmanager
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit, urlunsplit

import asyncpg
import httpx
from differential import ROOT, AuthServer, free_port, inherited_environment
from stubs import StubServer

TOOLS = Path(__file__).resolve().parent
PYTHON = str(ROOT / "backend/.venv/bin/python")
CHAT = "/openai/chat/completions"
ECHO = {"path": CHAT, "always": True, "echo": "[T] "}
# The rest of the catalogue only costs time.
COURSES = ("mongodb", "matlab-basics", "react-basics", "git-basics")
TABLES = {
    "course_translations": "course_id, language, title, description, source_hash",
    "lesson_translations": "lesson_id, language, title, text_body, source_hash",
    "quiz_question_translations": "question_id, language, prompt, explanation, source_hash",
    "quiz_option_translations": "option_id, language, text, source_hash",
}
JOBS = "SELECT course_slug, language, status, attempts, error FROM translation_jobs ORDER BY 1, 2"
problems: list[str] = []


def check(what: str, holds: bool, detail: object = "") -> None:
    print(f"{'ok       ' if holds else 'DIFFERENT'} {what}" + ("" if holds else f": {detail}"), flush=True)
    if not holds:
        problems.append(what)


def same(what: str, python: Any, rust: Any) -> None:
    detail = ""
    if python != rust:
        a, b = str(python), str(rust)
        at = next((i for i, (x, y) in enumerate(zip(a, b, strict=False)) if x != y), 0)
        start = max(0, at - 80)
        detail = f"\n  python: {a[start : at + 200]}\n  rust:   {b[start : at + 200]}"
    check(what, python == rust, detail)


class Side:
    """One implementation, over its own copy of the database and its own model."""

    def __init__(self, name: str, binary: str, url: str, auth: AuthServer, media: str) -> None:
        self.name, self.binary, self.url, self.auth = name, binary, url, auth
        self.stub = StubServer()
        self.port = str(free_port())
        self.base = f"http://127.0.0.1:{self.port}"
        self.environment = {
            **inherited_environment(), **self.stub.environment(),
            "ENVIRONMENT": "ci", "LOG_LEVEL": "WARNING", "CYBERDYNE_AUTH_BASE_URL": auth.url,
            "CERT_SIGNING_KEY": "parity", "PYTHONDONTWRITEBYTECODE": "1", "PORT": self.port,
            "PYTHONPATH": str(TOOLS), "MEDIA_ROOT": f"{media}/{name}",
            "DATABASE_URL": url.replace("postgresql://", "postgresql+asyncpg://"),
        }

    def command(self, name: str, *arguments: str) -> list[str]:
        if self.name == "rust":
            return [self.binary, name, *arguments]
        module = f"cyberdyne_backend.cli.{name.replace('-', '_')}"
        # `python_service` points the model's client at the stub.
        run = ("import asyncio, importlib, inspect, sys, python_service\n"
               "result = importlib.import_module(sys.argv[1]).main(sys.argv[2:])\n"
               "sys.exit(asyncio.run(result) if inspect.isawaitable(result) else result)")
        return [PYTHON, "-c", run, module, *arguments]

    def run(self, name: str, *arguments: str, **environment: str) -> tuple[int, str, str]:
        with tempfile.TemporaryDirectory() as folder:
            done = subprocess.run(
                self.command(name, *arguments), env={**self.environment, **environment},
                cwd=folder, capture_output=True, text=True, timeout=90,
            )
        # Logs are JSON lines; what the command says is not.
        said = [line for line in done.stdout.splitlines() if not line.startswith("{")]
        return done.returncode, "\n".join(said), done.stderr

    @contextmanager
    def serving(self, workers: int, end: signal.Signals = signal.SIGTERM) -> Iterator[httpx.Client]:
        serve = [self.binary, "serve", "--host", "127.0.0.1"] if self.name == "rust" else [
            str(ROOT / "backend/.venv/bin/uvicorn"), "python_service:app", "--host", "127.0.0.1",
            "--port", self.port]
        environment = {**self.environment, "TRANSLATION_WORKER_COUNT": str(workers)}
        with tempfile.TemporaryFile() as log:
            process = subprocess.Popen(serve, env=environment, cwd=ROOT / "backend", stdout=log,
                                       stderr=log, start_new_session=True)
            try:
                headers = {"Authorization": f"Bearer {self.auth.token('editor')}"}
                with httpx.Client(base_url=self.base, headers=headers, timeout=20) as client:
                    self.wait_until_up(client, process, log)
                    yield client
            finally:
                os.killpg(process.pid, end)
                process.wait(10)

    @staticmethod
    def wait_until_up(client: httpx.Client, process: subprocess.Popen[bytes], log: Any) -> None:
        for _ in range(300):
            try:
                client.get("/healthz").raise_for_status()
                return
            except httpx.HTTPError:
                if process.poll() is not None:
                    break
                time.sleep(0.1)
        log.seek(0)
        raise SystemExit(f"the service did not start:\n{log.read().decode()}")

    async def rows(self, query: str) -> list[tuple[Any, ...]]:
        connection = await asyncpg.connect(self.url)
        try:
            return [tuple(row) for row in await connection.fetch(query)]
        finally:
            await connection.close()

    async def translations(self) -> dict[str, list[tuple[Any, ...]]]:
        return {table: await self.rows(f"SELECT {columns} FROM {table} ORDER BY 2, 1")
                for table, columns in TABLES.items()}

    async def wait_for_jobs(self, unfinished: str = "status IN ('pending', 'running')") -> None:
        for _ in range(600):
            if not await self.rows(f"SELECT 1 FROM translation_jobs WHERE {unfinished}"):
                return
            await asyncio.sleep(0.1)
        raise SystemExit(f"{self.name}: jobs did not finish: {await self.rows(JOBS)}")

    async def wait_for_requests(self, count: int) -> None:
        for _ in range(300):
            if len(self.stub.seen()) >= count:
                return
            await asyncio.sleep(0.05)
        raise SystemExit(f"{self.name}: the model was not asked")


@asynccontextmanager
async def sides(binary: str) -> AsyncIterator[tuple[Side, Side]]:
    source = urlsplit(os.environ["PARITY_DATABASE_URL"])
    template = source.path.lstrip("/")
    server = await asyncpg.connect(urlunsplit(source._replace(path="/postgres")))
    names = {side: f"academy_{side}_{uuid.uuid4().hex[:8]}" for side in ("python", "rust")}
    auth = AuthServer()
    with tempfile.TemporaryDirectory() as media:
        made = []
        try:
            for side, name in names.items():
                await server.execute(f'CREATE DATABASE "{name}" TEMPLATE "{template}"')
                url = urlunsplit(source._replace(path=f"/{name}"))
                made.append(Side(side, binary, url, auth, media))
                kept = ", ".join(f"'{slug}'" for slug in COURSES)
                await made[-1].rows(f"DELETE FROM courses WHERE slug NOT IN ({kept})")
            subprocess.run([binary, "migrate"], check=True, env=made[1].environment)
            yield made[0], made[1]
        finally:
            for name in names.values():
                await server.execute(f'DROP DATABASE IF EXISTS "{name}" WITH (FORCE)')
            await server.close()


def enqueue(client: httpx.Client, *jobs: tuple[str, str]) -> None:
    for slug, language in jobs:
        path = f"/api/v1/admin/courses/{slug}/translations/{language}"
        client.post(path).raise_for_status()


def available(client: httpx.Client, slug: str) -> Any:
    answer = client.get(f"/api/v1/admin/courses/{slug}/translations").json()
    return {**answer, "jobs": [{**job, "updatedAt": None} for job in answer["jobs"]]}


async def translate(side: Side) -> dict[str, Any]:
    """What one worker makes of new, repeated, garbled, refused and orphaned jobs."""
    seen: dict[str, Any] = {}
    title, = (await side.rows(
        "SELECT l.title FROM lessons l JOIN courses c ON c.id = l.course_id "
        "WHERE c.slug = 'react-basics' AND l.text_body LIKE '%```%' ORDER BY l.sort_order LIMIT 1"
    ))[0]
    await side.rows(f"UPDATE lessons SET text_body = 'GARBLE ' || text_body WHERE title = '{title}'")
    await side.rows("UPDATE quiz_options SET text = 'REFUSE' WHERE id = (SELECT o.id "
                    "FROM quiz_options o JOIN quiz_questions q ON q.id = o.question_id "
                    "JOIN quizzes z ON z.id = q.quiz_id JOIN lessons l ON l.id = z.lesson_id "
                    "JOIN courses c ON c.id = l.course_id WHERE c.slug = 'git-basics' "
                    "ORDER BY l.sort_order DESC, q.sort_order DESC, o.sort_order DESC LIMIT 1)")
    await side.rows("INSERT INTO translation_jobs VALUES "
                    "(gen_random_uuid(), 'deleted', 'es', 'running', 2, 'old', now(), now())")
    side.stub.script([
        {"path": CHAT, "always": True, "containing": "GARBLE",
         "json": {"choices": [{"message": {"content": "lost"}}]}},
        {"path": CHAT, "always": True, "containing": "REFUSE", "status": 429, "text": "slow down"},
        ECHO,
    ])
    with side.serving(workers=1) as client:
        enqueue(client, ("mongodb", "pt-BR"), ("mongodb", "es"), ("react-basics", "pt-BR"),
                ("git-basics", "fr"))
        await side.wait_for_jobs()
        seen["jobs"] = await side.rows(JOBS)
        seen["stored translations"] = await side.translations()
        seen["requests to the model"] = side.stub.seen()
        seen["languages"] = [available(client, slug) for slug in COURSES]
        localized = client.get("/api/v1/courses/mongodb", headers={"Accept-Language": "es"})
        seen["a translated course"] = localized.json()

        await side.rows("UPDATE lessons SET text_body = text_body || ' More.' WHERE id = (SELECT "
                        "l.id FROM lessons l JOIN courses c ON c.id = l.course_id WHERE "
                        "c.slug = 'mongodb' AND text_body IS NOT NULL ORDER BY l.sort_order LIMIT 1)")
        side.stub.script([ECHO])
        enqueue(client, ("mongodb", "es"))
        await side.wait_for_jobs()
        seen["requests after one change"] = side.stub.seen()
        seen["translations after one change"] = await side.translations()
    return seen


async def interrupt(side: Side, end: signal.Signals) -> tuple[str, int]:
    """Ends the service in the middle of a job, starts it again, and returns how the job was."""
    for table in TABLES:
        await side.rows(f"DELETE FROM {table}")
    side.stub.script([{**ECHO, "delay": 0.3}])
    with side.serving(1, end) as client:
        enqueue(client, ("matlab-basics", "fr"))
        await side.wait_for_requests(3)
    left = await side.rows("SELECT status, attempts FROM translation_jobs "
                           "WHERE course_slug = 'matlab-basics'")
    check(f"{side.name}: nothing half done is stored after {end.name}",
          not any((await side.translations()).values()))
    side.stub.script([ECHO])
    with side.serving(4):
        await side.wait_for_jobs()
    done = await side.rows("SELECT status, attempts FROM translation_jobs "
                           "WHERE course_slug = 'matlab-basics'")
    check(f"{side.name}: the job is done after {end.name} and a restart", done == [("done", 0)], done)
    return left[0]


async def translate_command(side: Side) -> dict[str, Any]:
    seen = {}
    for arguments in (["--slug", "matlab-basics"], ["--limit", "1"], ["--limit", "0"], [],
                      ["--slug", "ghost"]):
        side.stub.script([ECHO])
        code, said, _ = side.run("translate-academy", *arguments)
        said = f"exit {code}: {said}"
        seen[f"translate-academy {' '.join(arguments)}"] = (said, side.stub.seen())
    side.stub.script([{"path": CHAT, "always": True, "status": 500, "text": "down"}])
    await side.rows("DELETE FROM lesson_translations")
    seen["translate-academy without a working model"] = side.run("translate-academy")[0]
    both = side.run("translate-academy", "--slug", "a", "--limit", "1")
    seen["translate-academy with both scopes"] = both[:2]
    seen["translations by command"] = await side.translations()
    return seen


CONTENT = """
    SELECT c.slug, c.title, c.description, c.level, c.status, c.mandatory, c.sort_order,
           l.title, l.lesson_type, l.text_body, l.content_url, l.duration, l.sort_order,
           z.passing_score, q.prompt, q.explanation, q.sort_order, o.text, o.is_correct, o.sort_order
    FROM courses c LEFT JOIN lessons l ON l.course_id = c.id LEFT JOIN quizzes z ON z.lesson_id = l.id
    LEFT JOIN quiz_questions q ON q.quiz_id = z.id LEFT JOIN quiz_options o ON o.question_id = q.id
    ORDER BY c.slug, l.sort_order, q.sort_order, o.sort_order"""


async def exchange_backups(python: Side, rust: Side, academy: Side, folder: Path) -> None:
    """Both tools save the Academy that ``academy`` serves, and restore each other's file."""
    where = f"of the {academy.name} service"
    access = {"ACADEMY_API_BASE": f"{academy.base}/", "ACADEMY_TOKEN": academy.auth.token("editor")}
    tools = {"python": python, "rust": rust}
    files = {name: folder / f"{academy.name}-{name}.json" for name in tools}
    with academy.serving(0):
        content = await academy.rows(CONTENT)
        said = {}
        for name, tool in tools.items():
            code, out, _ = tool.run("academy-backup", "backup", "--out", str(files[name]), **access)
            said[name] = code, out.replace(str(files[name]), "FILE")
        same(f"backup {where}: output", said["python"], said["rust"])
        texts = {name: file.read_text() for name, file in files.items()}
        stamps = {name: json.loads(text)["createdAt"] for name, text in texts.items()}
        same(f"backup {where}: file", *(texts[n].replace(stamps[n], "NOW") for n in tools))
        check(f"backup {where}: time", len({len(stamp) for stamp in stamps.values()}) == 1, stamps)

        restored = {}
        for name, tool in tools.items():
            other = files["rust" if name == "python" else "python"]
            await academy.rows("DELETE FROM courses WHERE slug <> 'mongodb'")
            outputs = [
                tool.run("academy-backup", "restore", str(other), *flags, **access)
                for flags in ([], ["--replace"], ["--replace", "--yes"])
            ]
            restored[name] = [(code, out.replace(str(other), "FILE")) for code, out, _ in outputs]
            check(f"{name} restores the other tool's file {where}",
                  await academy.rows(CONTENT) == content)
        same(f"restore {where}: output", restored["python"], restored["rust"])
        refused = [tool.run("academy-backup", "backup", ACADEMY_API_BASE=academy.base)
                   for tool in tools.values()]
        same(f"backup {where} without credentials", *refused)
        broken = [tool.run("academy-backup", "backup", ACADEMY_API_BASE=academy.base,
                           ACADEMY_TOKEN="wrong")[0] for tool in tools.values()]
        same(f"backup {where} with a bad token", *broken)


async def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", default=str(ROOT / "backend-rs/target/debug/cyberdyne-server"))
    args = parser.parse_args()
    async with sides(args.binary) as (python, rust):
        for step in (translate, translate_command):
            # In threads, because starting services and commands blocks.
            left, right = await asyncio.gather(
                *(asyncio.to_thread(asyncio.run, step(side)) for side in (python, rust)))
            if step is translate:
                print(*left["jobs"], sep="\n")
            for what in left:
                same(what, left[what], right[what])
        for side in (python, rust):
            left = await interrupt(side, signal.SIGKILL)
            check(f"{side.name}: SIGKILL leaves the job running", left == ("running", 0), left)
        left = await interrupt(rust, signal.SIGTERM)
        check("rust: SIGTERM returns the job to the queue", left == ("pending", 0), left)
        with tempfile.TemporaryDirectory() as folder:
            for academy in (python, rust):
                await exchange_backups(python, rust, academy, Path(folder))
    print(f"{len(problems)} different")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
