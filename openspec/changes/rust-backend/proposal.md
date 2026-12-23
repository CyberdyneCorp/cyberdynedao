## Why

The backend runs two uvicorn workers that hold 374 MB (PSS) before any traffic, and
the course catalogue, the heaviest public read, takes 185 ms at p50 with 16 concurrent clients. Our
other services (rustdrive, pyloros) already run on Rust. Moving this one gives lower memory
and latency, and one stack to maintain.

## What Changes

- New Rust service in `backend-rs/` with the same HTTP contract, environment variables,
  database schema and background work as the Python service.
- Academy seed content moves from Python modules to data files (`backend-rs/content/`).
- Alembic is replaced by SQL migrations. A database already at Alembic's last revision is
  adopted without running the baseline.
- The process runs one multi-threaded server instead of `WEB_CONCURRENCY` processes, so
  in-process caches and rate limits become service-wide instead of per worker.
- **BREAKING (developers only):** course authoring edits content files, not `seed_*.py`.

Non-goals: frontend changes, API redesign, schema changes, new features.

## Capabilities

### New Capabilities

- `backend-runtime`: how the service is configured, migrated, seeded, and kept compatible.

### Modified Capabilities

None. Every existing capability spec stays valid as written.

## Impact

`backend/` stays the deployed service until parity is proven, then is removed at cutover
together with its CI job, Dockerfile and the seed-authoring skill instructions.
