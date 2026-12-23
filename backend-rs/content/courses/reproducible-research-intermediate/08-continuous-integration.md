
# Continuous integration

**Continuous Integration (CI)** runs your tests automatically on every push, in
a clean environment, so "it works on my machine" never reaches collaborators.

```yaml
# .github/workflows/ci.yml
name: CI
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with: { python-version: "3.12" }
      - run: pip install -r requirements.txt
      - run: pytest --cov=src
```

The loop is short and unforgiving — a broken commit fails within minutes, before
it can spread:

```mermaid
flowchart LR
  Push[git push] --> Trig[CI triggered]
  Trig --> Env[Fresh environment]
  Env --> Inst[Install pinned deps]
  Inst --> Test[Run tests + lint]
  Test -->|pass| Green[Merge allowed]
  Test -->|fail| Red[Block + notify]
```

CI also **re-installs your pinned dependencies from scratch every time**, so it
silently verifies that your environment file is complete and reproducible — a
free check on the work from the Basics course. Add linting (`ruff`), type
checks, and even a full pipeline run on a small sample for stronger guarantees.

**Next:** randomness, seeds and determinism.
