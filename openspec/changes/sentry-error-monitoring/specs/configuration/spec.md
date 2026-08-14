## ADDED Requirements

### Requirement: Sentry settings are centrally configured

`Settings` SHALL expose the Sentry configuration so that no DSN, sample rate or
environment name is a literal in application code:

| Field | Env var | Default |
|-------|---------|---------|
| `sentry_dsn` | `SENTRY_DSN` | _(unset — SDK disabled)_ |
| `sentry_release` | `SENTRY_RELEASE` | _(unset)_ |
| `sentry_traces_sample_rate` | `SENTRY_TRACES_SAMPLE_RATE` | `0.1` |
| `sentry_profiles_sample_rate` | `SENTRY_PROFILES_SAMPLE_RATE` | `0.1` |
| `sentry_send_pii` | `SENTRY_SEND_PII` | `false` |

Both sample rates MUST be within `0.0`–`1.0`; a value outside that range SHALL fail
validation at settings construction.

#### Scenario: Defaults keep Sentry off and cheap

- **GIVEN** no `SENTRY_*` env vars
- **WHEN** `Settings()` is constructed
- **THEN** the DSN is unset, both sample rates are `0.1`, and PII is disabled

#### Scenario: An out-of-range sample rate is rejected

- **GIVEN** `SENTRY_TRACES_SAMPLE_RATE=1.5`
- **WHEN** `Settings()` is constructed
- **THEN** validation fails

### Requirement: A missing DSN is not a production guardrail problem

An unset `SENTRY_DSN` SHALL NOT be reported as a dev-default mock-adapter problem and
SHALL NOT block startup under `ENFORCE_PRODUCTION_ADAPTERS`. Running without error
monitoring is a valid deliberate mode, and the guardrail exists for adapters that would
silently fake business behaviour.

#### Scenario: Enforced production still boots without a DSN

- **GIVEN** `ENVIRONMENT=production`, `ENFORCE_PRODUCTION_ADAPTERS=true`, every other
  adapter provisioned, and `SENTRY_DSN` unset
- **WHEN** the startup guardrail check runs
- **THEN** it reports no problems and the app starts
