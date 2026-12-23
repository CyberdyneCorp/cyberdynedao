# Hooks & automation

**Git hooks** are scripts Git runs automatically at lifecycle events — your
chance to enforce quality before bad code spreads.

**Client-side** (in `.git/hooks/`, or managed by tools like *pre-commit* /
*husky*):

- `pre-commit` — run linters, formatters, secret scanners; **block the commit**
  if they fail.
- `commit-msg` — enforce a message format (e.g. Conventional Commits).
- `pre-push` — run the test suite before code leaves your machine.

```bash
# .git/hooks/pre-commit (made executable)
#!/bin/sh
npm run lint && npm test || { echo "checks failed"; exit 1; }
```

**Server-side** (`pre-receive`, `update`) run on the remote to enforce policy no
client can bypass — reject force-pushes to `main`, require signed commits, etc.

In practice most teams run the real gates in **CI** (GitHub Actions, GitLab CI):
on every push/PR, a pipeline checks out the code, runs lint + type-check + tests
+ security scans, and **branch protection** blocks merging until they pass. Local
hooks give fast feedback; CI is the authoritative gate because it can't be
skipped. Together they keep `main` green.
