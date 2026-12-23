# ETL & ELT pipelines

The heart of data engineering is the pipeline that gets data from source to
usable. Three stages:

- **Extract** — pull data from sources: app databases, APIs, event streams, files.
  Decide **full** vs **incremental** extraction (only what's new — crucial at
  scale), and handle source schemas and rate limits.
- **Transform** — the real work: **clean** (fix nulls, types, duplicates),
  **standardise** (units, formats, time zones), **enrich** (join reference data),
  **aggregate**, and **reshape** into the target model.
- **Load** — write the result to the destination (warehouse, lake, serving DB).

**ETL vs ELT — the order matters:**

- **ETL (Extract → Transform → Load)** — transform **before** loading, often on a
  dedicated processing tier. Classic; good when the destination is limited or you
  must not land raw/sensitive data.
- **ELT (Extract → Load → Transform)** — load **raw** data into a powerful
  warehouse/lake **first**, then transform **inside** it with SQL (e.g. **dbt**).
  The **modern default**, because cloud warehouses are cheap and massively
  parallel, raw data is preserved (re-transform anytime), and analysts can work in
  SQL.

**Properties that separate a toy script from a real pipeline:**

- **Idempotency** — re-running produces the same result, never duplicates. The
  rerun-safety that makes failures survivable (use upserts/overwrite-partition,
  not blind appends).
- **Incrementality** — process only new/changed data using **watermarks** (a
  high-water mark like `updated_at > last_run`) — far cheaper than reprocessing
  everything.
- **Schema handling** — sources change; pipelines must detect/adapt to **schema
  drift** rather than silently break.
- **Observability & data quality** — log row counts, validate outputs, alert on
  anomalies (a pipeline that "succeeds" but writes garbage is worse than one that
  fails loudly).

A useful framing is **medallion layers**: **bronze** (raw, as-ingested) → **silver**
(cleaned, conformed) → **gold** (aggregated, business-ready). Each stage adds
trust. You'll write a real Extract-Transform-Load in pandas next.
