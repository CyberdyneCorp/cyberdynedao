# Incremental loading & CDC

Reprocessing **all** your data every run is simple but quickly becomes impossibly
slow and expensive. **Incremental processing** — handle only what's **new or
changed** since last time — is essential at scale, and getting it right is a core
data-engineering skill.

**Watermark-based incremental loads.** Track a **high-water mark** — the latest
value you've processed of a monotonically increasing column (an `updated_at`
timestamp or an auto-increment id). Each run extracts only rows **beyond** the
mark, then advances it:

```
last run processed up to updated_at = 2026-06-13 02:00
this run: SELECT * FROM orders WHERE updated_at > '2026-06-13 02:00'
then advance the watermark to the new max
```

**Change Data Capture (CDC).** Instead of polling a column, **capture changes
directly from the database's transaction log** (the write-ahead log) — every
insert/update/delete as an event stream (tools: **Debezium**, Kafka Connect). CDC
is lower-latency, catches **deletes** (which a `WHERE updated_at >` query misses),
and avoids hammering the source DB. It's the modern way to keep a warehouse in
near-real-time sync with operational databases.

**The hard parts incremental processing must handle:**

- **Idempotency via upsert/merge** — apply changes with **MERGE** (update if the
  key exists, insert if not), not blind appends, so a re-run doesn't create
  duplicates. (You'll build this next.)
- **Late-arriving data** — events can show up **after** their time window has been
  processed; pipelines need a strategy (reprocess affected partitions, or
  allowed-lateness windows in streaming — Advanced course).
- **Deletes & updates** — appends alone can't reflect changed/removed source rows;
  merge logic or CDC is required for correctness.

The payoff is enormous: incremental + CDC turns a nightly full reload that costs
hours and a fortune into a continuous, cheap, **fresh** flow of just-the-changes.
The trade-off is **complexity** — watermarks, merges, and late data — but it's the
difference between a pipeline that scales and one that grinds to a halt. You'll
implement an idempotent incremental **upsert** next.
