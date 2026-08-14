## Why

The deployed backend (`dao.backend.coolify.cyberdynecorp.ai`, Coolify app
`qgckgs8s44o4skkoos800cks`) has no error monitoring. Unhandled exceptions land in
container stdout only — they are discovered by tailing `coolify_cli logs`, carry no
stack-local context, and are lost when the container is replaced. There is no way to
tell a new regression from a long-standing failure, and no signal at all for the slow
paths (LLM translation, JWKS prewarm, seed-on-boot) that only misbehave under
production load.

A Sentry project already exists for this deployable (EU region —
`o4510103217963008.ingest.de.sentry.io/4511907383672912`, DSN verified reachable).
This change wires the backend to it.

## What Changes

- Add `sentry-sdk[fastapi]>=2,<3` to the backend dependencies.
- **New `observability` capability**: a single `init_sentry(settings)` entry point in
  `infrastructure/`, called at the top of the app-serving entry point **before** the
  `FastAPI()` object is constructed, so the Starlette/FastAPI/SQLAlchemy/asyncpg/httpx
  auto-integrations actually patch.
- **Config, not constants**: `SENTRY_DSN`, `SENTRY_RELEASE`,
  `SENTRY_TRACES_SAMPLE_RATE`, `SENTRY_PROFILES_SAMPLE_RATE`, `SENTRY_SEND_PII` become
  `Settings` fields. An unset DSN makes the SDK a no-op — that is how Sentry stays off
  in local dev, CI and tests (no `if PROD` branching anywhere).
- **`environment` from the existing `ENVIRONMENT` setting**, so staging noise is
  separable from production incidents.
- **A `traces_sampler`, not a flat rate**: infrastructure probes (`/healthz`,
  `/readyz`, `/metrics`), the static media mount and `OPTIONS` preflights sample at
  `0.0`; everything else uses `SENTRY_TRACES_SAMPLE_RATE` (default `0.1`).
- **PII off by default** (`SENTRY_SEND_PII=false`). When enabled, a `before_send` hook
  redacts `authorization` / `cookie` / `x-api-key` request headers and drops
  `ClientDisconnected` events before anything leaves the process.
- Docs: a Sentry section in `docs/backend-env-vars.md` and `docs/deploy-coolify.md`.

Non-goals: instrumenting the **frontend** (a separate deployable — Sentry's guidance
is one project per deployable, and the static SPA needs its own DSN baked in as a
`VITE_*` build arg); source-map upload; release/`set-commits` CI wiring beyond
accepting a `SENTRY_RELEASE` value; session replay; alert rules (configured in the
Sentry UI, not in this repo); custom `capture_exception` calls at call sites — the
framework integration already reports unhandled exceptions and adding both
double-reports.

## Capabilities

### Added Capabilities
- `observability`: the service reports unhandled exceptions, and a sampled share of
  request transactions, to Sentry — tagged with environment and release, with
  infrastructure probes excluded from tracing and request PII redacted unless
  explicitly enabled. Disabled entirely, with no code branching, when no DSN is
  configured.

### Modified Capabilities
- `configuration`: `Settings` gains the Sentry fields above. Existing guardrail
  behaviour is unchanged — a missing DSN is **not** a mock-adapter problem, because
  running without error monitoring is a deliberate, valid mode (local, CI, tests).

## Impact

- **Backend**: new `infrastructure/observability.py`; `infrastructure/settings.py`
  (new fields); the app-serving entry point (init call ahead of app construction);
  `pyproject.toml` (dependency).
- **Deployment**: one new Coolify runtime env var, `SENTRY_DSN`, on app
  `qgckgs8s44o4skkoos800cks`. `SENTRY_TRACES_SAMPLE_RATE` and `SENTRY_RELEASE` are
  optional; the compose file passes them through to the `backend` service.
- **Data handling**: with `SENTRY_SEND_PII=false` (the default) no request bodies,
  cookies or user IPs are transmitted. Events go to Sentry's **EU** region, fixed by
  the DSN. Enabling PII is a deliberate, documented flip that engages the
  header-redaction `before_send`.
- **Cost/quota**: errors are unsampled (they are the point); traces default to 10% with
  probes zeroed, profiling to 10% of sampled traces — well inside a starter quota.
- **Tests**: unit tests for the sampler, the PII redaction hook and the
  no-DSN-is-a-no-op contract. No network calls: the SDK is inert without a DSN, and
  the one test that asserts reporting uses a capturing transport.
