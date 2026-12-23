# Data formats & storage

How you **store** data determines how fast and cheaply you can process it. Two
choices dominate: the **file format** and the **storage layout**.

**Text/row formats** — human-friendly, row-oriented:

- **CSV** — ubiquitous, simple, but untyped, verbose, and fragile (commas in
  values, no schema). Fine for small interchange, poor for scale.
- **JSON / JSONL** — flexible, nested, self-describing; great for APIs and
  semi-structured events, but bulky and slow to scan in bulk.

**Columnar formats** — the workhorses of analytics:

- **Parquet** (and ORC) — store data **by column**, not by row. This is
  transformative for analytics because most queries touch **a few columns over
  many rows**: columnar layout lets you **read only the columns you need**,
  compresses far better (similar values sit together), and supports **predicate
  pushdown** (skip row-groups that can't match). A query summing one column of a
  billion-row table reads a tiny fraction of the bytes a CSV would.

```
Row store (CSV):    [id,name,amount][id,name,amount]...   read everything
Columnar (Parquet): [id,id,...][name,name,...][amount,...] read only 'amount'
```

**Row vs columnar = OLTP vs OLAP.** Row stores suit **transactions** (read/write
whole records — your app database); columnar suits **analytics** (aggregate few
columns over many rows — the warehouse).

**Where the bytes live:**

- **Object storage** (S3, GCS, Azure Blob) — cheap, virtually infinite, durable;
  the foundation of the **data lake** (store raw/processed files as-is).
- **Data warehouse** (Snowflake, BigQuery, Redshift) — managed, columnar, SQL-
  optimised analytics stores.
- **Lakehouse** (Delta/Iceberg/Hudi over object storage) — warehouse-like
  features (transactions, schema) on cheap lake storage (Advanced course).

The practical rule: **use columnar (Parquet) for anything analytical at scale**,
keep raw data cheaply in object storage, and choose formats deliberately — the
right format can make a query 10–100× faster and cheaper before you optimise
anything else.
