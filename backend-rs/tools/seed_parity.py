"""Seed databases with the Python and the Rust service, and compare every row they leave.

Run with the Python backend's virtualenv, after ``cargo build``:

    TEST_DATABASE_URL=postgresql://user:password@host/db backend/.venv/bin/python \
        backend-rs/tools/seed_parity.py

Three rounds: an empty database, the same one again, and one that editors, translators and
learners have worked in. Rows are named by what they are (course slug, lesson title, position),
because ids and times differ by nature. Of those it compares whether an id is older than the round
and whether a time was set during it.
"""

from __future__ import annotations

import asyncio
import os
import subprocess
import sys
import uuid
from pathlib import Path
from urllib.parse import urlsplit, urlunsplit

import asyncpg

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / "target" / "debug" / "cyberdyne-server"
SEEDERS = {
    "python": [sys.executable, "-m", "cyberdyne_backend.cli.seed_academy"],
    "rust": [str(BINARY), "seed", "--content", str(ROOT / "content")],
}

LESSON = "c.slug || '/' || l.sort_order || '/' || l.title"
QUESTION = f"{LESSON} || '/' || q.sort_order"
QUIZ_JOIN = """quizzes z JOIN lessons l ON l.id = z.lesson_id JOIN courses c ON c.id = l.course_id"""
QUESTION_JOIN = f"quiz_questions q JOIN ({QUIZ_JOIN}) ON z.id = q.quiz_id"
OPTION_JOIN = f"quiz_options o JOIN ({QUESTION_JOIN}) ON q.id = o.question_id"

# {fresh:x} becomes "x was set during this round", {old:x} "the id x existed before it".
TABLES = {
    "categories": """SELECT g.slug, g.name, g.icon, g.sort_order, p.slug AS parent, {old:g.id},
        g.updated_at IS NULL AS untouched
        FROM categories g LEFT JOIN categories p ON p.id = g.parent_id""",
    "courses": """SELECT c.slug, c.title, c.description, c.level, c.status, c.mandatory,
        c.sort_order, c.due_at, g.slug AS category, {old:c.id}, {fresh:c.created_at},
        {fresh:c.published_at}, {fresh:c.updated_at}
        FROM courses c LEFT JOIN categories g ON g.id = c.category_id""",
    "lessons": f"""SELECT {LESSON} AS key, l.lesson_type, l.content_url, l.text_body, l.duration,
        {{old:l.id}}, {{fresh:l.created_at}}, {{fresh:l.updated_at}}
        FROM lessons l JOIN courses c ON c.id = l.course_id""",
    "quizzes": f"""SELECT {LESSON} AS key, z.passing_score, {{old:z.id}}, {{fresh:z.created_at}},
        {{fresh:z.updated_at}} FROM {QUIZ_JOIN}""",
    "questions": f"""SELECT {QUESTION} AS key, q.prompt, q.explanation, {{old:q.id}}
        FROM {QUESTION_JOIN}""",
    "options": f"""SELECT {QUESTION} || '/' || o.sort_order AS key, o.text, o.is_correct,
        {{old:o.id}} FROM {OPTION_JOIN}""",
    "course_translations": """SELECT c.slug, t.language, t.title, t.description
        FROM course_translations t JOIN courses c ON c.id = t.course_id""",
    "lesson_translations": f"""SELECT {LESSON} AS key, t.language, t.title, t.text_body
        FROM lesson_translations t JOIN lessons l ON l.id = t.lesson_id
        JOIN courses c ON c.id = l.course_id""",
    "question_translations": f"""SELECT {QUESTION} AS key, t.language, t.prompt
        FROM quiz_question_translations t JOIN ({QUESTION_JOIN}) ON q.id = t.question_id""",
    "option_translations": f"""SELECT {QUESTION} || '/' || o.sort_order AS key, t.language, t.text
        FROM quiz_option_translations t JOIN ({OPTION_JOIN}) ON o.id = t.option_id""",
    "progress": f"""SELECT {LESSON} AS key, p.user_id, p.percent, {{fresh:p.updated_at}}
        FROM lesson_progress p JOIN lessons l ON l.id = p.lesson_id
        JOIN courses c ON c.id = l.course_id""",
}

FIRST = "(SELECT id FROM courses WHERE slug = 'matlab-basics')"
SECOND = "(SELECT id FROM courses WHERE slug = 'python-course')"


def _lesson(course: str, position: int) -> str:
    return f"(SELECT id FROM lessons WHERE course_id = {course} AND sort_order = {position})"


def _quiz(course: str, nth: int) -> str:
    return (
        f"(SELECT z.id FROM quizzes z JOIN lessons l ON l.id = z.lesson_id"
        f" WHERE l.course_id = {course} ORDER BY l.sort_order OFFSET {nth} LIMIT 1)"
    )


# What people do to a seeded database. Each statement must change something.
EDITS = [
    # Courses: edited, unpublished, never published, deleted, with policy.
    "UPDATE courses SET title = 'Renamed', description = 'Edited', level = 'Advanced',"
    f" mandatory = true, sort_order = 7, due_at = '2030-01-01Z' WHERE id = {FIRST}",
    f"UPDATE courses SET status = 'draft' WHERE id = {SECOND}",
    "UPDATE courses SET status = 'draft', published_at = NULL WHERE slug = 'mongodb'",
    "DELETE FROM courses WHERE slug = 'postgresql'",
    "INSERT INTO courses (id, slug, title, level, status, created_at) VALUES"
    " (gen_random_uuid(), 'physics-by-hand', 'By hand', 'Beginner', 'draft', '2020-01-01Z'),"
    " (gen_random_uuid(), 'unmatched', 'Other', 'Beginner', 'published', '2020-01-01Z')",
    # Learners and translators, on every lesson and question of two courses.
    "INSERT INTO lesson_progress (id, user_id, course_id, lesson_id, percent, started_at, updated_at)"
    " SELECT gen_random_uuid(), '00000000-0000-0000-0000-000000000001', course_id, id, 40,"
    f" '2020-01-01Z', '2020-01-01Z' FROM lessons WHERE course_id IN ({FIRST}, {SECOND})",
    "INSERT INTO course_translations (id, course_id, language, title, source_hash)"
    f" VALUES (gen_random_uuid(), {FIRST}, 'es', 'Curso', 'x')",
    "INSERT INTO lesson_translations (id, lesson_id, language, title, text_body, source_hash)"
    " SELECT gen_random_uuid(), id, 'es', 'es: ' || title, 'cuerpo', 'x' FROM lessons"
    f" WHERE course_id IN ({FIRST}, {SECOND})",
    "INSERT INTO quiz_question_translations (id, question_id, language, prompt, source_hash)"
    " SELECT gen_random_uuid(), q.id, 'es', 'es: ' || q.prompt, 'x'"
    f" FROM {QUESTION_JOIN} WHERE c.id IN ({FIRST}, {SECOND})",
    "INSERT INTO quiz_option_translations (id, option_id, language, text, source_hash)"
    " SELECT gen_random_uuid(), o.id, 'es', 'es: ' || o.text, 'x'"
    f" FROM {OPTION_JOIN} WHERE c.id IN ({FIRST}, {SECOND})",
    # Lessons: removed, renamed, respelled, retyped, emptied, rewritten, moved, added, doubled.
    f"DELETE FROM lessons WHERE id = {_lesson(SECOND, 2)}",
    f"UPDATE lessons SET title = 'Renamed by hand' WHERE id = {_lesson(SECOND, 0)}",
    f"UPDATE lessons SET title = upper(title) WHERE id = {_lesson(FIRST, 0)}",
    "UPDATE lessons SET lesson_type = 'pdf', content_url = 'https://example.test/x.pdf'"
    f" WHERE id = {_lesson(FIRST, 2)}",
    f"UPDATE lessons SET text_body = 'Rewritten', duration = NULL WHERE id = {_lesson(FIRST, 4)}",
    f"UPDATE lessons SET sort_order = 1000 - sort_order WHERE course_id = {SECOND}",
    "INSERT INTO lessons (id, course_id, title, lesson_type, text_body, sort_order, created_at)"
    f" VALUES (gen_random_uuid(), {FIRST}, 'By hand', 'text', 'Mine', 3, '2020-01-01Z')",
    "INSERT INTO lessons (id, course_id, title, lesson_type, text_body, sort_order, created_at)"
    f" SELECT gen_random_uuid(), course_id, lower(title), lesson_type, 'Copy', 500, '2020-01-01Z'"
    f" FROM lessons WHERE id = {_lesson(FIRST, 0)}",
    "UPDATE lessons SET content_url = 'https://example.test/v', text_body = NULL"
    " WHERE lesson_type = 'video'",
    # Quizzes: removed, regraded, with questions and options removed, added and changed.
    f"DELETE FROM quizzes WHERE id = {_quiz(FIRST, 0)}",
    f"UPDATE quizzes SET passing_score = 1 WHERE id = {_quiz(FIRST, 1)}",
    f"DELETE FROM quiz_questions WHERE quiz_id = {_quiz(FIRST, 1)} AND sort_order = 0",
    "INSERT INTO quiz_questions (id, quiz_id, prompt, sort_order)"
    f" SELECT gen_random_uuid(), {_quiz(FIRST, 2)}, 'Extra ' || n, 100 + n"
    " FROM generate_series(1, 3) n",
    "INSERT INTO quiz_options (id, question_id, text, sort_order)"
    f" SELECT gen_random_uuid(), id, 'Extra', 50 FROM quiz_questions WHERE quiz_id = {_quiz(FIRST, 2)}",
    f"UPDATE quiz_questions SET prompt = 'Changed' WHERE quiz_id = {_quiz(FIRST, 3)}",
    "UPDATE quiz_options SET is_correct = NOT is_correct WHERE question_id IN"
    f" (SELECT id FROM quiz_questions WHERE quiz_id = {_quiz(FIRST, 3)})",
    # Categories: renamed, moved, orphaned, reordered, removed, added, reassigned.
    "UPDATE categories SET name = 'Maths', icon = 'M', sort_order = 99 WHERE slug = 'mathematics'",
    "UPDATE categories SET parent_id = (SELECT id FROM categories WHERE slug = 'web3')"
    " WHERE slug = 'databases'",
    "UPDATE categories SET parent_id = NULL WHERE slug = 'devops'",
    "UPDATE categories SET sort_order = 50 WHERE slug = 'ai-data'",
    "DELETE FROM categories WHERE slug IN ('blockchain', 'life-sciences')",
    "INSERT INTO categories (id, slug, name, created_at)"
    " VALUES (gen_random_uuid(), 'custom', 'Custom', '2020-01-01Z')",
    "UPDATE courses SET category_id = (SELECT id FROM categories WHERE slug = 'custom')"
    f" WHERE id = {FIRST}",
    f"UPDATE courses SET category_id = NULL WHERE id = {SECOND}",
]


class Database:
    def __init__(self, server: str, seeder: str) -> None:
        self.server, self.seeder = server, seeder
        self.name = f"seed_parity_{seeder}_{uuid.uuid4().hex[:8]}"
        self.url = urlunsplit(urlsplit(server)._replace(path=f"/{self.name}"))

    def _run(self, command: list[str]) -> str:
        url = self.url.replace("postgresql://", "postgresql+asyncpg://", 1)
        env = os.environ | {"DATABASE_URL": url, "ENVIRONMENT": "ci", "LOG_LEVEL": "WARNING"}
        done = subprocess.run(command, env=env, capture_output=True, text=True, check=False)
        if done.returncode:
            raise RuntimeError(f"{command} failed:\n{done.stdout[-2000:]}\n{done.stderr[-4000:]}")
        # Log lines share the stream; a busy machine adds warnings of slow statements.
        printed = done.stdout.splitlines(keepends=True)
        return "".join(line for line in printed if not line.startswith("{"))

    async def execute(self, statement: str, url: str | None = None) -> str:
        connection = await asyncpg.connect(url or self.url)
        try:
            return await connection.execute(statement)
        finally:
            await connection.close()

    async def create(self) -> None:
        await self.execute(f"CREATE DATABASE {self.name}", self.server)
        self._run([str(BINARY), "migrate"])

    async def drop(self) -> None:
        await self.execute(f"DROP DATABASE IF EXISTS {self.name} WITH (FORCE)", self.server)

    async def _existing(self, connection: asyncpg.Connection) -> set[uuid.UUID]:
        tables = ("categories", "courses", "lessons", "quizzes", "quiz_questions", "quiz_options")
        union = " UNION ALL ".join(f"SELECT id FROM {table}" for table in tables)
        return {row["id"] for row in await connection.fetch(union)}

    async def seed(self) -> tuple[str, dict[str, list[tuple]]]:
        """Runs the seeder. Returns what it printed, and every row, named independently of ids."""
        connection = await asyncpg.connect(self.url)
        before = await self._existing(connection)
        started = await connection.fetchval("SELECT clock_timestamp()")
        printed = await asyncio.to_thread(self._run, SEEDERS[self.seeder])
        rows = {}
        for table, query in TABLES.items():
            found = await connection.fetch(query.format_map(_Markers()))
            rows[table] = sorted(
                (tuple(_plain(key, value, before, started) for key, value in row.items()))
                for row in found
            )
            if not found and table in ("lessons", "options"):
                raise SystemExit(f"{self.name}: no {table}")
        await connection.close()
        return printed, rows


class _Markers(dict):
    """Turns ``{old:l.id}`` into ``l.id AS "old l.id"``, which ``_plain`` evaluates."""

    def __missing__(self, key: str) -> _Marker:
        return _Marker(key)


class _Marker:
    def __init__(self, kind: str) -> None:
        self.kind = kind

    def __format__(self, column: str) -> str:
        return f'{column} AS "{self.kind} {column}"'


def _plain(key: str, value: object, before: set[uuid.UUID], started: object) -> str:
    if key.startswith("old "):
        return f"{key}: {value in before}"
    if key.startswith("fresh "):
        return f"{key}: {value and value >= started}"
    return f"{key}: {value!r}"


def compare(round_name: str, results: list[tuple[str, dict[str, list[tuple]]]]) -> bool:
    (python_text, python), (rust_text, rust) = results
    same = True
    if python_text != rust_text:
        same = False
        lines = zip(python_text.splitlines(), rust_text.splitlines(), strict=False)
        print("  printed:", next((pair for pair in lines if pair[0] != pair[1]), "length differs"))
    for table in TABLES:
        missing = sorted(set(python[table]) - set(rust[table]))
        extra = sorted(set(rust[table]) - set(python[table]))
        if missing or extra or len(python[table]) != len(rust[table]):
            same = False
            print(f"  {table}: {len(missing)} rows only in Python, {len(extra)} only in Rust")
            for side, rows in (("python", missing), ("rust", extra)):
                for row in rows[:3]:
                    print(f"    {side}: {[cell[:120] for cell in row]}")
    counts = ", ".join(f"{len(rows)} {table}" for table, rows in python.items() if rows)
    print(f"{round_name}: {'identical' if same else 'DIFFERENT'} ({counts})")
    return same


async def main() -> int:
    server = os.environ["TEST_DATABASE_URL"]
    databases = [Database(server, seeder) for seeder in SEEDERS]
    same = True
    try:
        for database in databases:
            await database.create()
        for round_name in ("empty database", "second run", "edited database"):
            if round_name == "edited database":
                for statement in EDITS:
                    changed = [await database.execute(statement) for database in databases]
                    if changed[0] != changed[1] or changed[0].endswith(" 0"):
                        raise SystemExit(f"{changed}: {statement}")
            results = await asyncio.gather(*(database.seed() for database in databases))
            same &= compare(round_name, results)
    finally:
        for database in databases:
            await database.drop()
    return 0 if same else 1


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main()))
