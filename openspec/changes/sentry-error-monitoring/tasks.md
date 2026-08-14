## 1. Dependency

- [x] 1.1 Add `sentry-sdk[fastapi]>=2,<3` to `backend/pyproject.toml` dependencies; `uv lock`

## 2. Settings

- [x] 2.1 `infrastructure/settings.py`: add `sentry_dsn`, `sentry_release`, `sentry_traces_sample_rate`, `sentry_profiles_sample_rate`, `sentry_send_pii` with the documented defaults and `0.0–1.0` bounds on both rates
- [x] 2.2 Confirm the production guardrail does **not** treat a missing DSN as a mock-adapter problem

## 3. Observability adapter

- [x] 3.1 New `infrastructure/observability.py`: `init_sentry(settings)` — no-op without a DSN; sets `environment`/`release`; `enable_logs`; `profile_lifecycle="trace"`
- [x] 3.2 `traces_sampler`: `0.0` for `/healthz`, `/readyz`, `/metrics`, the media prefix and `OPTIONS`; else the configured rate
- [x] 3.3 `before_send`: drop client-disconnect events; redact `authorization`/`cookie`/`x-api-key`/`x-csrf-token` request headers
- [x] 3.4 `send_default_pii` bound to `sentry_send_pii` (default off)

## 4. Wiring

- [x] 4.1 Call `init_sentry(settings)` in the app-serving entry point **before** the `FastAPI()` object is constructed — not in a lifespan/startup handler
- [x] 4.2 Do **not** add any `capture_exception` call to the existing global exception handlers (would double-report)
- [x] 4.3 `docker-compose.yml`: pass `SENTRY_DSN`, `SENTRY_RELEASE`, `SENTRY_TRACES_SAMPLE_RATE`, `SENTRY_PROFILES_SAMPLE_RATE`, `SENTRY_SEND_PII` through to the `backend` service

## 5. Tests

- [x] 5.1 Unit: `init_sentry` with no DSN starts no client and raises nothing
- [x] 5.2 Unit: sampler returns `0.0` for each probe path / media prefix / `OPTIONS`, and the configured rate otherwise
- [x] 5.3 Unit: `before_send` filters the four sensitive headers and drops client disconnects
- [x] 5.4 Unit: out-of-range sample rate fails `Settings` validation
- [x] 5.5 Integration: a route raising through the app produces exactly one captured event (capturing transport), tagged with the configured environment

## 6. Docs

- [x] 6.1 `docs/backend-env-vars.md`: Sentry section + production-checklist mention
- [x] 6.2 `docs/deploy-coolify.md`: Sentry env-var block in §3
- [x] 6.3 Note the EU data-residency implication of the `ingest.de` DSN and that the DSN is write-only (safe in config, unlike `SENTRY_AUTH_TOKEN`, which this repo does not use)

## 7. Verify

- [x] 7.1 `ruff check` + `ruff format --check` + `lint-imports` + `pytest --cov` green locally
- [x] 7.2 `openspec validate sentry-error-monitoring --strict`
- [ ] 7.3 Set `SENTRY_DSN` on Coolify app `qgckgs8s44o4skkoos800cks`, redeploy, confirm a deliberate error appears in Sentry with a readable stack trace, the right `environment`, and a linked transaction — then remove the trigger
