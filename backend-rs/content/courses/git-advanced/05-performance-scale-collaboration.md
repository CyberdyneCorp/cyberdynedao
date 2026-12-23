# Performance, scale & collaboration

**Big repositories** strain Git (it was built for source code, not gigabytes of
assets). Tools that help:

- **Git LFS (Large File Storage)** — keep large binaries (videos, datasets,
  models) out of history; the repo stores small pointers, the blobs live
  elsewhere.
- **Shallow clone** (`--depth 1`) — grab only recent history for CI, where you
  don't need the full past.
- **Partial / sparse checkout** — fetch only the files/paths you need from a
  huge monorepo.
- **`git gc` / commit-graph** — repack and index to keep operations fast.

**Collaboration at scale** is mostly process, enforced by the platform:

- **Pull/Merge Requests** — the unit of review. Keep them **small and focused**
  (under a few hundred lines) so reviews are fast and thorough.
- **Code review** — at least one approval; review for correctness, design,
  security, and tests — not just style (let linters handle style).
- **Protected branches** — require green CI + approvals; forbid force-push to
  `main`; optionally require signed commits and linear history.
- **CODEOWNERS** — auto-request the right reviewers for each path.

The throughline of this whole track: Git's simple model (snapshots, pointers,
content-addressed objects) scales from a solo script to thousands of engineers —
*if* you pair it with small changes, fast CI, and disciplined review.
