# Data warehouses & OLAP

A **data warehouse** is a database **built for analytics** (OLAP) rather than
transactions (OLTP). It's the central, integrated store where cleaned data from
across the company lands to be queried, sliced, and reported on.

**Why a separate system from the app database?**

- **Different workload.** OLTP handles many tiny read/write transactions (place an
  order); OLAP runs **few, huge, read-only aggregations** (revenue by region by
  quarter over 5 years). One system can't be great at both — and you don't want
  heavy analytics queries slowing your production app.
- **Integration.** It unifies data from many sources into one consistent,
  historical model — a **single source of truth**.

**What makes warehouses fast at analytics:**

- **Columnar storage** (earlier lesson) — read only the columns a query needs.
- **Massively Parallel Processing (MPP)** — distribute a query across many nodes
  that each scan a slice, then combine.
- **Separation of storage and compute** (the cloud breakthrough — Snowflake,
  BigQuery) — scale compute up for a big query and down to nothing when idle, while
  data sits cheaply in object storage. You pay for what you scan/run.

**OLAP vs OLTP at a glance:**

```
OLTP (app DB)      OLAP (warehouse)
row-oriented       columnar
many small txns    few large scans
normalized         dimensional (star)
current state      historical + current
```

**Modern cloud warehouses** — **Snowflake**, **Google BigQuery**, **Amazon
Redshift**, **Databricks SQL** — are managed, elastic, and SQL-first, which is why
**ELT** took over: load raw data in, then transform with SQL/**dbt** inside the
warehouse's power.

The takeaway: the warehouse is the **analytical heart** of a data platform —
columnar + MPP + elastic compute make it possible to ask big questions of huge,
historical, integrated data in seconds. Model it dimensionally (star schema) and
it's both fast and pleasant to query. You'll build a star-schema rollup next.
