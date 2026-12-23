# Continuous Integration

**Continuous Integration (CI)** means every change a developer pushes is
automatically **built and tested** - many times a day, on a shared main
branch. The goal is to catch integration problems within minutes of
introducing them, while the change is small and the author still has it
in mind.

The mechanics: a developer pushes to the repository; a **CI server**
(GitHub Actions, GitLab CI, Jenkins...) checks out the code and runs a
**pipeline** - a sequence of automated steps. If any step fails, the
change is blocked and the author is told immediately.

A minimal GitHub Actions pipeline:

```yaml
# .github/workflows/ci.yml - runs on every push
name: CI
on: [push]
jobs:
  build-and-test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4          # get the code
      - uses: actions/setup-node@v4        # set up the toolchain
        with: { node-version: 20 }
      - run: npm ci                        # install deps
      - run: npm run lint                  # static checks
      - run: npm test                      # the test suite
```

What makes CI *continuous* rather than just "we have tests":

- **Integrate to main frequently** - at least daily, ideally per change.
  Long-lived branches defeat the purpose (they hide integration problems
  until a painful merge).
- **Every push runs the pipeline** - automatically, no human deciding to
  run it.
- **A red build stops the line** - a failing pipeline is the team's top
  priority to fix; you do not build on a broken main.
- **Fast and reliable** - a slow or flaky pipeline gets ignored. Keep it
  quick (parallelize, cache) and deterministic.

CI is the foundation everything else builds on: you cannot deliver
continuously if you are not integrating continuously.

```mermaid
graph LR
    PUSH["Developer pushes"] --> TRIG["CI server triggers pipeline"]
    TRIG --> BUILD["Build"]
    BUILD --> LINT["Lint and static checks"]
    LINT --> TEST["Automated tests"]
    TEST --> PASS["Green merge allowed"]
    TEST --> FAIL["Red block and alert author"]
```

Remember: CI turns "did my change break anything?" from a worry into an
automatic answer within minutes.
