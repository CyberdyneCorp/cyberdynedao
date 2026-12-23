# Tags, releases & semantic versioning

A **tag** marks a specific commit permanently — typically a release. Unlike a
branch, it doesn't move.

```bash
git tag -a v1.2.0 -m "Release 1.2.0"   # annotated tag (recommended)
git push origin v1.2.0                  # tags aren't pushed by default
git tag                                  # list tags
git checkout v1.2.0                      # inspect that exact release
```

**Semantic Versioning (SemVer)** gives those tags meaning: `MAJOR.MINOR.PATCH`.

- **MAJOR** — incompatible/breaking API changes (1.x → 2.0.0).
- **MINOR** — new features, backward-compatible (1.2 → 1.3.0).
- **PATCH** — backward-compatible bug fixes (1.2.0 → 1.2.1).

So `2.0.0` warns consumers "this may break you"; `1.3.0` says "safe new
features"; `1.2.1` says "just fixes". Pre-releases append a label: `2.0.0-rc.1`.

This convention lets dependency managers (npm, pip, cargo) resolve safe upgrades
automatically (e.g. "accept any `1.x` ≥ 1.2"). Pair tags with **release notes**
/ a changelog so humans know what changed, and many teams automate version
bumps and changelogs from commit messages (Conventional Commits).
