## ADDED Requirements

### Requirement: The HTTP contract is preserved
The service SHALL expose every operation of the Python service with the same path, method,
status codes, authorization rules and JSON shape.

#### Scenario: Same request, same answer
- **WHEN** the same request is sent to both services over identical databases
- **THEN** status and body are equal, apart from generated ids and timestamps

### Requirement: Existing databases are adopted
The service SHALL adopt a database at Alembic revision `202606260030` without changing its
schema or rows, and SHALL refuse to migrate one at any other Alembic revision.

#### Scenario: Production database
- **WHEN** `migrate` runs on a database at `202606260030`
- **THEN** the baseline is recorded as applied and no table is altered

#### Scenario: Outdated database
- **WHEN** `migrate` runs on a database at an earlier Alembic revision
- **THEN** it fails, names the revision found, and changes nothing

### Requirement: An empty secret never enables a mock adapter
The service SHALL treat a secret set to an empty string as configured.

#### Scenario: Empty webhook secret
- **WHEN** `STRIPE_WEBHOOK_SECRET` is an empty string
- **THEN** the signature-checking verifier is used and unsigned events are rejected

### Requirement: Seed content is unchanged
The seed command SHALL produce the same courses, lessons, quizzes and categories as the
Python seed, and SHALL be idempotent.

#### Scenario: Both seeds on empty databases
- **WHEN** each service seeds its own freshly migrated database
- **THEN** the seeded rows are equal, apart from generated ids and timestamps
