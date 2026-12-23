"""Check that every Python test has a Rust counterpart.

    python3 backend-rs/tools/check_test_parity.py

Reads ``tools/parity/*.tsv`` (``tests/unit/test_x.py::test_y<TAB>crate::file::test`` or
``n/a: reason``) and fails when a Python test is not listed, a listed one does not exist, or a
Rust test it names is not in the sources.
"""

from __future__ import annotations

import ast
import re
import sys
from pathlib import Path

RUST = Path(__file__).resolve().parent.parent
PYTHON = RUST.parent / "backend"


def python_tests() -> set[str]:
    found = set()
    for file in (PYTHON / "tests").rglob("test_*.py"):
        for node in ast.walk(ast.parse(file.read_text())):
            is_function = isinstance(node, ast.FunctionDef | ast.AsyncFunctionDef)
            if is_function and node.name.startswith("test_"):
                found.add(f"{file.relative_to(PYTHON)}::{node.name}")
    return found


def rust_tests() -> set[str]:
    test = re.compile(r"#\[(?:tokio::)?test[^\]]*\](?:\s*#\[[^\]]*\])*\s*(?:async )?fn (\w+)")
    return {name for file in RUST.glob("crates/**/*.rs") for name in test.findall(file.read_text())}


def main() -> int:
    python, rust, listed, problems = python_tests(), rust_tests(), {}, []
    for file in sorted((RUST / "tools" / "parity").glob("*.tsv")):
        for number, line in enumerate(file.read_text().splitlines(), 1):
            if not line.strip() or line.startswith("#"):
                continue
            name, _, target = line.partition("\t")
            # Parametrized cases and test classes are listed under the function.
            name = re.sub(r"\[.*|(?<=::)\w+::(?=test_)", "", name.strip())
            listed[name] = target = target.strip()
            if name not in python:
                problems.append(f"{file.name}:{number}: no Python test {name}")
            if target.startswith("n/a:"):
                continue
            tests = [part.strip().rsplit("::", 1)[-1] for part in re.split("[,;]", target)]
            missing = [test for test in tests if test not in rust]
            if missing or not target:
                problems.append(f"{file.name}:{number}: no Rust test {missing} for {name}")
    problems += [f"not listed: {name}" for name in sorted(python - listed.keys())]
    print("\n".join(problems))
    skipped = sum(target.startswith("n/a:") for target in listed.values())
    print(f"{len(python)} Python tests, {len(listed)} listed, {skipped} not applicable, "
          f"{len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
