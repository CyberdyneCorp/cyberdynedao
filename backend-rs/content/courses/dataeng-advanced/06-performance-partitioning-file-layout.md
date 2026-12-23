# Performance: partitioning & file layout

Most data pipeline performance (and cost) comes down to one principle: **read less
data**. How you lay data out on storage decides how much a query must scan.

**Partitioning** — physically split a table into folders by a column, usually
**date**:

```
/orders/dt=2026-06-12/part-*.parquet
/orders/dt=2026-06-13/part-*.parquet
```

A query for `dt = '2026-06-13'` then reads **only that folder** — **partition
pruning** — instead of the whole table. Choosing the right partition key (commonly
date, sometimes region/tenant) is the highest-impact tuning decision. But **don't
over-partition**: too many tiny partitions create the small-files problem (below).

**File formats & pushdown** (earlier lessons, now as a tuning lever):

- **Columnar (Parquet/ORC)** — read only needed columns.
- **Predicate pushdown** — formats store per-row-group **min/max stats**, so the
  engine **skips** chunks that can't match a filter (e.g. skip a row group whose
  `amount` max < your threshold).
- **Compression** (Snappy/Zstd) — less I/O.

**The small-files problem** — a classic trap. Many tiny files (from
over-partitioning or streaming micro-batches) are **slow**: each file has open/seek
overhead and metadata, so thousands of 10 KB files are far slower to scan than a
few well-sized ones. The fix is **compaction** — periodically rewrite small files
into larger ones (~100 MB–1 GB target). Lakehouse formats automate this
(Delta `OPTIMIZE`, Iceberg compaction).

**Other levers:**

- **Z-ordering / clustering** — co-locate related values so pushdown skips more.
- **Minimise shuffles & skew** (Spark) — the dominant cost in big jobs; pre-
  aggregate, broadcast small dimension tables in joins, salt skewed keys.
- **Cache/materialise** hot intermediate results.

Roughly, scan cost falls inversely with how well you partition — pruning to one of
N partitions reads about 1/N of the data:

```plot
{"title": "Scan cost drops as partition pruning narrows the data read", "xLabel": "number of partitions (pruned to one)", "yLabel": "fraction of data scanned", "xRange": [1, 32], "yRange": [0, 1], "functions": [{"expr": "1 / x", "label": "1 / partitions", "color": "#16a34a"}]}
```

The mantra: **scan less data.** Partition by how you query, store columnar, let
pushdown skip chunks, avoid tiny files, and minimise shuffles — and the same query
runs in seconds for cents instead of minutes for dollars.
