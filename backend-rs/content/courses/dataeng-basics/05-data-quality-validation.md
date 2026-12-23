# Data quality & validation

A pipeline that runs perfectly but delivers **wrong data** is worse than one that
fails — because people *trust* it and make bad decisions. **Data quality** is
therefore a first-class concern, not an afterthought. The dimensions to check:

- **Completeness** — are required fields present? How many **nulls**? Did the
  expected **row count** arrive (not 0, not 10× normal)?
- **Uniqueness** — are keys actually unique? Any **duplicate** records (a top cause
  of inflated metrics)?
- **Validity** — do values fit their **type and range** (age 0–120, amount ≥ 0, a
  valid country code, a parseable date)?
- **Consistency** — do related values agree across tables (every order's `user_id`
  exists in users — **referential integrity**)?
- **Timeliness** — is the data **fresh** enough (did today's batch land)?
- **Accuracy** — does it match reality (hardest to check; often via reconciliation
  against a source of truth).

**Where to enforce it:**

- **Schema/contract at ingestion** — reject or quarantine malformed records early;
  **data contracts** make producers responsible for the shape they emit.
- **Tests in the pipeline** — assert expectations on every run (row counts in
  range, no nulls in keys, values in domain). Tools like **Great Expectations**,
  **dbt tests**, and **Soda** codify these as runnable checks.
- **Monitoring & anomaly detection** — track distributions over time and alert when
  they shift (volume spikes, a column's nulls jump).

**Fail loudly, fail early.** A bad batch should **stop the pipeline or quarantine**
the bad rows — never silently propagate downstream where it poisons dashboards and
models and is far harder to trace. Pair this with **idempotent** reruns so you can
fix the source and safely reprocess.

The cultural point: **garbage in, garbage out** governs all analytics and ML.
Investing in automated quality checks is the highest-leverage thing a data team
does — it's the difference between a warehouse people **trust** and one they quietly
work around. You'll write quality checks in pandas next.
