## ADDED Requirements

### Requirement: Sentry is opt-in via the DSN alone

The system SHALL initialise the Sentry SDK from configuration only. When no DSN is
configured the initialisation SHALL be a no-op — the SDK is not started, no network
client is created, and no error is raised — so that local development, CI and the test
suite need no environment-specific branching to stay off Sentry. The DSN SHALL NOT
appear as a literal anywhere in source.

#### Scenario: No DSN means no client

- **GIVEN** `SENTRY_DSN` is unset
- **WHEN** `init_sentry(settings)` runs
- **THEN** it returns without starting a Sentry client, and capturing an exception
  afterwards sends nothing

#### Scenario: A DSN starts the client

- **GIVEN** `SENTRY_DSN` is set to a valid DSN
- **WHEN** `init_sentry(settings)` runs
- **THEN** a Sentry client is active

### Requirement: Initialisation precedes app construction

`init_sentry` SHALL be invoked before the `FastAPI` application object is created, so
that the automatic FastAPI / Starlette / SQLAlchemy / asyncpg / httpx integrations patch
their targets. Initialisation SHALL NOT be performed from a router, a dependency, or a
lifespan/startup handler, since those run too late to capture import-time and
app-construction failures.

#### Scenario: Serving entry point initialises first

- **WHEN** the app-serving entry point runs
- **THEN** Sentry is initialised before the application factory is called

### Requirement: Every event carries environment and release

Events SHALL be tagged with the deployment `environment` taken from the existing
`ENVIRONMENT` setting (`local` | `ci` | `staging` | `production`), and with the
`release` from `SENTRY_RELEASE` when it is set. `environment` SHALL NOT be hardcoded
and SHALL NOT silently default to `production`.

#### Scenario: Staging events are distinguishable

- **GIVEN** `ENVIRONMENT=staging`
- **WHEN** an event is captured
- **THEN** its environment is `staging`

#### Scenario: Release is optional

- **GIVEN** `SENTRY_RELEASE` is unset
- **THEN** initialisation still succeeds and events carry no release

### Requirement: Errors are unsampled; traces are sampled by route

Error events SHALL NOT be sampled. Performance traces SHALL be sampled by a sampler
function that returns `0.0` for infrastructure traffic — the health/readiness probes,
the metrics endpoint, the static media mount, and `OPTIONS` preflight requests — and
otherwise returns the configured `SENTRY_TRACES_SAMPLE_RATE` (default `0.1`). Profiling
SHALL be sampled at `SENTRY_PROFILES_SAMPLE_RATE` (default `0.1`) of traced
transactions, and profiled only while a transaction is active.

#### Scenario: The container healthcheck is never traced

- **GIVEN** the healthcheck polls `/healthz` every 30 seconds
- **WHEN** the sampler is asked about that request
- **THEN** it returns `0.0`

#### Scenario: Media requests are never traced

- **WHEN** the sampler is asked about a request under the configured media URL prefix
- **THEN** it returns `0.0`

#### Scenario: An API request uses the configured rate

- **GIVEN** `SENTRY_TRACES_SAMPLE_RATE=0.25`
- **WHEN** the sampler is asked about `/api/v1/learning/courses`
- **THEN** it returns `0.25`

### Requirement: Request PII is off by default and redacted when on

The system SHALL NOT transmit request headers, cookies, request bodies or client IP
addresses unless `SENTRY_SEND_PII` is explicitly enabled. When it is enabled, a
before-send hook SHALL redact the `authorization`, `cookie`, `x-api-key` and
`x-csrf-token` request headers to `[Filtered]` before the event leaves the process.

#### Scenario: Default configuration sends no PII

- **GIVEN** `SENTRY_SEND_PII` is unset
- **WHEN** Sentry is initialised
- **THEN** default-PII capture is disabled

#### Scenario: Bearer tokens never leave the process

- **GIVEN** PII capture is enabled and an event carries an `authorization: Bearer …`
  request header
- **WHEN** the before-send hook processes it
- **THEN** that header's value is `[Filtered]` and the rest of the event is unchanged

### Requirement: Client disconnects are not reported as errors

Events whose exception is a client disconnect SHALL be dropped before send — a client
that disconnects mid-response is normal traffic, not a fault.

#### Scenario: A disconnect produces no issue

- **GIVEN** an event whose exception is a client disconnect
- **WHEN** the before-send hook processes it
- **THEN** the hook returns nothing and no event is sent

### Requirement: Exceptions are reported once

The system SHALL rely on the framework integration to report unhandled exceptions and
SHALL NOT additionally capture the same exception from a global exception handler, so
one failure produces one issue.

#### Scenario: One failure, one issue

- **GIVEN** a route raises an unhandled exception
- **WHEN** it is reported
- **THEN** exactly one event is captured for it
