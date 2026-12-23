# The lakehouse & modern data stack

For years teams chose between two flawed options: a **data lake** (cheap, flexible
object storage for any data — but no transactions, no schema enforcement, easy to
turn into a "data swamp") or a **data warehouse** (reliable, fast, governed — but
expensive and rigid about data types). The **lakehouse** unifies them.

**Lakehouse = warehouse features on lake storage.** Open **table formats** —
**Delta Lake**, **Apache Iceberg**, **Apache Hudi** — add a transactional metadata
layer on top of plain Parquet files in object storage, giving you:

- **ACID transactions** on the lake — concurrent reads/writes without corruption.
- **Schema enforcement & evolution** — reject bad data; add columns safely.
- **Time travel** — query the table **as of** a past version/timestamp (audit,
  reproducibility, rollback).
- **Upserts/MERGE & deletes** — needed for CDC and GDPR (delete a user) on files
  that were previously append-only.

So you keep the **cheap, open, scalable** storage of a lake **and** the
**reliability** of a warehouse, with one copy of the data serving both BI (SQL) and
ML/Spark.

**The modern data stack** assembles best-of-breed cloud tools around this:

```
Ingest (Fivetran/Airbyte, CDC)  →  Store (lakehouse / warehouse)
   →  Transform (dbt: SQL + tests + lineage)  →  Orchestrate (Airflow/Dagster)
   →  Serve (BI tools, reverse-ETL, ML, semantic layer)
   +  Catalog/quality/observability across it all
```

Defining traits: **ELT** (load raw, transform in-warehouse), **SQL-centric**
transformation with **dbt** (version-controlled, tested, documented models),
**managed/elastic** components, and **modularity** (swap any layer).

The direction of travel is clear: **open formats** (Iceberg/Delta) so data isn't
locked into one vendor, **separation of storage and compute** for elastic cost, and
**one governed copy** of data powering analytics *and* ML. The lakehouse is the
architecture most new platforms now target.
