"""Export the learning-path helper scripts' data to ``content/tracks/*.toml``.

    backend/.venv/bin/python backend-rs/tools/export_tracks.py

Every file is read back and compared with what the script would send.
"""

from __future__ import annotations

import importlib
import json
import tomllib
from pathlib import Path
from typing import Any

import cyberdyne_backend.cli as cli

TRACKS = Path(__file__).resolve().parent.parent / "content" / "tracks"


def _text(value: Any) -> str:
    # JSON strings are TOML basic strings, apart from DEL.
    return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007f")


def _entry(table: str, entry: dict[str, Any], translations: dict[str, Any]) -> list[str]:
    lines = [f"[[{table}]]", *(f"{key} = {_text(value)}" for key, value in entry.items()), ""]
    for language, fields in translations.items():
        lines += [f"[{table}.translations.{language}]"]
        lines += [*(f"{key} = {_text(value)}" for key, value in fields.items()), ""]
    return lines


def _expected(name: str) -> dict[str, Any]:
    module = importlib.import_module(f"cyberdyne_backend.cli.{name}")
    if hasattr(module, "COURSE_SLUG"):
        return {"introCourses": [{"module": module.MODULE_SLUG, "course": module.COURSE_SLUG}]}
    translations = getattr(module, "MODULE_TRANSLATIONS", {})
    if hasattr(module, "PATH_SLUG"):
        entry = {**module.build_module_payload(), "translations": translations}
        return {"extends": module.PATH_SLUG, "modules": [entry]}
    modules, paths = module.build_payloads()
    paths = [paths] if isinstance(paths, dict) else paths
    path_translations = getattr(module, "PATH_TRANSLATIONS", {})
    return {
        "modules": [{**m, "translations": translations.get(m["slug"], {})} for m in modules],
        "paths": [{**p, "translations": path_translations} for p in paths],
    }


def _render(data: dict[str, Any]) -> str:
    lines = [f"extends = {_text(data['extends'])}", ""] if "extends" in data else []
    for table in ("paths", "modules", "introCourses"):
        for entry in data.get(table, []):
            fields = {key: value for key, value in entry.items() if key != "translations"}
            lines += _entry(table, fields, entry.get("translations", {}))
    return "\n".join(lines).rstrip() + "\n"


def _without_empty(data: dict[str, Any]) -> dict[str, Any]:
    def clean(entry: dict[str, Any]) -> dict[str, Any]:
        return {k: v for k, v in entry.items() if k != "translations" or v}

    return {k: [clean(e) for e in v] if isinstance(v, list) else v for k, v in data.items()}


def main() -> None:
    TRACKS.mkdir(parents=True, exist_ok=True)
    scripts = sorted(p.stem for p in Path(cli.__path__[0]).glob("*.py"))
    names = [name for name in scripts if name.startswith(("create_", "add_"))]
    for name in names:
        data = _expected(name)
        slug = name.removeprefix("create_").replace("_to_computer_engineering", "")
        file = TRACKS / f"{slug.replace('_', '-')}.toml"
        file.write_text(_render(data))
        assert tomllib.loads(file.read_text()) == _without_empty(data), name
    print(f"{len(names)} tracks exported and verified")


if __name__ == "__main__":
    main()
