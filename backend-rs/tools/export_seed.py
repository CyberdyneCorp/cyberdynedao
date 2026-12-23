"""Export the Python Academy seed to backend-rs/content, then prove the round trip.

Run with the Python backend's virtualenv, from any directory:

    backend/.venv/bin/python backend-rs/tools/export_seed.py [--check]

Layout: ``courses.toml`` lists slugs in seed order; each ``courses/<slug>/`` holds
``course.toml`` (metadata, lesson order, quizzes) and one Markdown file per lesson body.
``categories.toml`` holds the built-in categories and the rules that assign them to courses.
``--check`` only compares the files on disk with the Python seed.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
import tomllib
from pathlib import Path

from cyberdyne_backend.application.courses import categories
from cyberdyne_backend.application.courses.seed import ACADEMY_COURSES
from cyberdyne_backend.application.courses.seed_types import (
    DEFAULT_PASSING_SCORE,
    SeedCourse,
    SeedLesson,
    SeedQuizOption,
    SeedQuizQuestion,
)

CONTENT = Path(__file__).resolve().parent.parent / "content"


def _string(value: str) -> str:
    # JSON escapes are valid TOML basic-string escapes; only DEL needs extra care.
    return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007F")


def _body_name(index: int, title: str) -> str:
    stem = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")[:60].strip("-")
    return f"{index:02d}-{stem or 'lesson'}.md"


def _question(question: SeedQuizQuestion) -> list[str]:
    lines = ["", "[[lessons.quiz]]", f"prompt = {_string(question.prompt)}"]
    if question.explanation:
        lines.append(f"explanation = {_string(question.explanation)}")
    lines.append("options = [")
    for option in question.options:
        correct = ", correct = true" if option.is_correct else ""
        lines.append(f"  {{ text = {_string(option.text)}{correct} }},")
    lines.append("]")
    return lines


def _lesson(index: int, lesson: SeedLesson, folder: Path) -> list[str]:
    lines = ["", "[[lessons]]", f"title = {_string(lesson.title)}"]
    lines.append(f"type = {_string(lesson.lesson_type)}")
    if lesson.duration is not None:
        lines.append(f"duration = {_string(lesson.duration)}")
    if lesson.content_url is not None:
        lines.append(f"content_url = {_string(lesson.content_url)}")
    if lesson.passing_score != DEFAULT_PASSING_SCORE:
        lines.append(f"passing_score = {lesson.passing_score}")
    if lesson.text_body is not None:
        name = _body_name(index, lesson.title)
        (folder / name).write_bytes(lesson.text_body.encode())
        lines.append(f"body = {_string(name)}")
    for question in lesson.quiz:
        lines.extend(_question(question))
    return lines


# ``category_slug_for`` is code, so its branches are restated here in order: the category, whole
# slugs, and prefixes. ``--check`` proves them equal on every course and on probes of each rule.
_BRANCHES: list[tuple[str, list[str], list[str]]] = [
    ("foundations", ["algorithms-logic-computing"], []),
    ("computer-architecture", [], ["comparch-", "sysverilog-"]),
    ("ai-machine-learning", [], ["ml-", "transformers"]),
    ("cybersecurity", [], ["security-"]),
    ("operating-systems", [], ["os-"]),
    ("networking", [], ["networking-"]),
    ("system-design", [], ["system-design-"]),
    ("distributed-systems", [], ["distributed-"]),
    ("web-development", [], ["webdev-", "django-", "rails-"]),
    ("data-engineering", [], ["dataeng-"]),
    ("concurrency-parallelism", [], ["concurrency-"]),
    (
        "software-engineering",
        [],
        ["git-", "testing-", "software-quality-", "software-architecture-"],
    ),
    ("foundations", [], ["computational-thinking-"]),
    (
        "languages",
        [],
        ["c-", "cpp-", "swift-", "go-", "rust-", "javascript-", "typescript-"],
    ),
    ("databases", ["sql-basics", "sql-intermediate", "mongodb", "postgresql"], []),
    ("devops", [], ["docker-", "kubernetes-", "terraform-", "ansible-"]),
    ("blockchain", [], ["blockchain"]),
    ("physics", [], ["physics"]),
    (
        "mathematics",
        [],
        ["vectorcalc", "statinf", "math", "prob-stats-python-", "stochastic-processes-"],
    ),
    ("robotics", [], ["robotics", "aerial-", "mobile-robotics-", "estimation-"]),
    ("algorithms", [], ["algorithms"]),
    (
        "electronic-engineering",
        [],
        [f"{name}-" for name in re.findall(r"[a-z][a-z-]*", categories._EE_RE.pattern)]
        + [
            "circuit-analysis-",
            "filter-design-",
            "data-converters-",
            "rfic-",
            "coding-theory-",
            "analog-comms-",
            "wireless-comms-",
            "fiber-optics-",
            "radar-",
            "image-processing-",
            "audio-processing-",
            "adaptive-dsp-",
            "advanced-control-",
            "electric-drives-",
            "high-voltage-",
            "power-protection-",
            "smart-grid-",
            "renewable-ev-",
        ],
    ),
    ("foundations", ["matlab-basics", "python-course"], ["technical-english-", "english-br-"]),
]


def _rules() -> list[tuple[str, list[str], list[str]]]:
    rules: list[tuple[str, list[str], list[str]]] = []
    for table in (categories._LIFE_SCIENCES_CATS, categories._MECH_CATS):
        for name, category in table.items():
            if not rules or rules[-1][0] != category:
                rules.append((category, [], []))
            rules[-1][1].append(name)
            rules[-1][2].append(f"{name}-")
    return rules + _BRANCHES


def _strings(key: str, values: list[str]) -> list[str]:
    if not values:
        return []
    return [f"{key} = [", *(f"  {_string(value)}," for value in values), "]"]


def _export_categories() -> None:
    lines = [
        "# Built-in categories, parents first, and the rules that give one to a course by its slug.",
        "# The first rule with an equal slug or a matching prefix wins.",
    ]
    groups = [(*group, None) for group in categories.BUILTIN_GROUPS]
    leaves = [
        (*leaf, categories.CATEGORY_PARENT.get(leaf[0])) for leaf in categories.BUILTIN_CATEGORIES
    ]
    for slug, name, icon, order, parent in groups + leaves:
        lines += ["", "[[categories]]", f"slug = {_string(slug)}", f"name = {_string(name)}"]
        lines += [f"icon = {_string(icon)}", f"sort_order = {order}"]
        if parent:
            lines.append(f"parent = {_string(parent)}")
    for category, slugs, prefixes in _rules():
        lines += ["", "[[rules]]", f"category = {_string(category)}"]
        lines += _strings("slugs", slugs) + _strings("prefixes", prefixes)
    (CONTENT / "categories.toml").write_bytes(("\n".join(lines) + "\n").encode())


def _category_for(rules: list[dict], slug: str) -> str | None:
    for rule in rules:
        if slug in rule.get("slugs", []) or slug.startswith(tuple(rule.get("prefixes", []))):
            return rule["category"]
    return None


def _categories_mismatch() -> list[str]:
    raw = tomllib.loads((CONTENT / "categories.toml").read_bytes().decode())
    found = [(c["slug"], c["name"], c["icon"], c["sort_order"]) for c in raw["categories"]]
    parents = {c["slug"]: c["parent"] for c in raw["categories"] if "parent" in c}
    wrong = []
    if found != [*categories.BUILTIN_GROUPS, *categories.BUILTIN_CATEGORIES]:
        wrong.append("built-in categories")
    if parents != categories.CATEGORY_PARENT:
        wrong.append("parents")
    probes = {course.slug for course in ACADEMY_COURSES} | {"unknown", ""}
    # Every word of the Python source that could be a slug, alone, extended and cut short.
    source = Path(categories.__file__).read_text()
    for word in set(re.findall(r"[a-z][a-z0-9-]+", source)):
        stem = word.strip("-")
        probes |= {word, stem, stem[:-1], f"{stem}-", f"{stem}-basics", f"{stem}basics"}
    for slug in probes:
        if _category_for(raw["rules"], slug) != categories.category_slug_for(slug):
            wrong.append(f"category of {slug!r}")
    return wrong


def export() -> None:
    courses = CONTENT / "courses"
    if courses.exists():
        shutil.rmtree(courses)
    for course in ACADEMY_COURSES:
        folder = courses / course.slug
        folder.mkdir(parents=True)
        lines = [f"{key} = {_string(getattr(course, key))}" for key in ("title", "description", "level")]
        for index, lesson in enumerate(course.lessons):
            lines.extend(_lesson(index, lesson, folder))
        (folder / "course.toml").write_bytes(("\n".join(lines) + "\n").encode())
    slugs = "".join(f"  {_string(c.slug)},\n" for c in ACADEMY_COURSES)
    (CONTENT / "courses.toml").write_bytes(
        f"# Academy courses, in seed order.\ncourses = [\n{slugs}]\n".encode()
    )
    _export_categories()


def _load_lesson(raw: dict, folder: Path) -> SeedLesson:
    return SeedLesson(
        title=raw["title"],
        lesson_type=raw["type"],
        text_body=(folder / raw["body"]).read_bytes().decode() if "body" in raw else None,
        content_url=raw.get("content_url"),
        duration=raw.get("duration"),
        passing_score=raw.get("passing_score", DEFAULT_PASSING_SCORE),
        quiz=tuple(
            SeedQuizQuestion(
                prompt=q["prompt"],
                explanation=q.get("explanation", ""),
                options=tuple(
                    SeedQuizOption(text=o["text"], is_correct=o.get("correct", False))
                    for o in q["options"]
                ),
            )
            for q in raw.get("quiz", [])
        ),
    )


def load() -> tuple[SeedCourse, ...]:
    slugs = tomllib.loads((CONTENT / "courses.toml").read_bytes().decode())["courses"]
    out = []
    for slug in slugs:
        folder = CONTENT / "courses" / slug
        raw = tomllib.loads((folder / "course.toml").read_bytes().decode())
        lessons = tuple(_load_lesson(item, folder) for item in raw.get("lessons", []))
        out.append(SeedCourse(slug, raw["title"], raw["description"], raw["level"], lessons))
    return tuple(out)


def main() -> int:
    if "--check" not in sys.argv[1:]:
        export()
    loaded = load()
    different = [a.slug for a, b in zip(ACADEMY_COURSES, loaded, strict=False) if a != b]
    if len(loaded) != len(ACADEMY_COURSES) or different:
        print(f"MISMATCH: {len(loaded)} of {len(ACADEMY_COURSES)} courses, different: {different[:10]}")
        return 1
    if wrong := _categories_mismatch():
        print(f"MISMATCH: {wrong[:10]}")
        return 1
    print(f"identical: {len(loaded)} courses, {sum(len(c.lessons) for c in loaded)} lessons")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
