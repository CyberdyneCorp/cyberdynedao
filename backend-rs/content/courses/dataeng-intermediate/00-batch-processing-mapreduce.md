# Batch processing & MapReduce

When data is too big for one machine, you process it **in parallel across a
cluster**. The idea that started it all is **MapReduce**, and its mental model
still underpins Spark and modern engines.

**MapReduce** splits a computation into two functions you provide, plus a shuffle
the framework runs:

- **Map** — applied to each input record independently, in parallel across the
  cluster, emitting **key → value** pairs.
- **Shuffle** — the framework **groups all values by key** and moves them to the
  right node (the expensive, network-heavy step).
- **Reduce** — combine all values for each key into a result, in parallel per key.

The canonical example — **word count**:

```
Map:    "a b a" -> (a,1)(b,1)(a,1)
Shuffle: group by word -> a:[1,1]  b:[1]
Reduce: sum -> a:2  b:1
```

Because map and reduce are independent per record/key, the framework **scales
horizontally** (add machines) and **tolerates failure** (re-run a failed task's
chunk — idempotency again).

**Apache Spark** is the modern successor and the industry workhorse. Its
advantages over classic Hadoop MapReduce:

- **In-memory** processing (vs writing to disk between steps) → often **10–100×
  faster**.
- A **rich API** beyond map/reduce — `filter`, `join`, `groupBy`, SQL — over
  **DataFrames**.
- **Lazy evaluation** — Spark builds a **DAG** of transformations and optimises the
  whole plan before executing on an **action** (like `count`/`write`).

Key performance concepts you'll hear constantly: **partitions** (the unit of
parallelism — data is split into chunks processed in parallel), and the
**shuffle** (redistributing data across the network for joins/group-bys) — the
**main cost** in big-data jobs, so good engineers **minimise shuffles** and
**data skew** (one key with far more data than others, which stalls on one node).

The throughline: **express work as parallel, independent, idempotent operations
over partitioned data**, and the engine scales it across a cluster. You'll
implement the MapReduce pattern next.
