# Exactly-once & reliability

Streaming pipelines run forever, so failures are **guaranteed** — a node dies
mid-process, a network blips, a job restarts. The question that defines a
pipeline's correctness is its **processing guarantee**:

- **At-most-once** — never reprocess; on failure, events can be **lost**. Fast,
  unacceptable for anything important.
- **At-least-once** — replay on failure so nothing is lost, but events may be
  **processed more than once** → **duplicates** (double-counted revenue, repeated
  side effects). The common baseline.
- **Exactly-once** — each event affects the result **precisely once**, even across
  failures. The gold standard for correctness.

True exactly-once *delivery* is impossible in general (Distributed Systems track),
so engines achieve **exactly-once *processing* semantics** by combining a few
mechanisms:

- **Checkpointing / snapshots** — periodically save the operator state **and** the
  input position (Kafka offset) **atomically**. On restart, restore the snapshot
  and replay from exactly that offset — no gaps, no overlaps. (Flink's distributed
  snapshots, Spark's checkpoints.)
- **Idempotent writes / transactional sinks** — make the output side safe under
  replay: **upsert by key** (last lesson), or use **transactions** so a batch of
  results and its offset commit succeed or fail together (Kafka's transactional
  producer).
- **Deduplication** — drop already-seen events by a unique id within a window.

The recurring tools are the same ones from across this curriculum: **idempotency**
(safe replays), **atomic commits** (state + offset together), and **dedup keys**.
"Exactly-once" is really "**at-least-once delivery + idempotent/transactional
effects**."

The practical advice: decide the guarantee **per pipeline** by what the data is
worth. Counting page views? At-least-once is fine. Moving money or billing? You
need exactly-once — and you pay for it in latency and complexity (checkpoints,
transactions). Knowing **which guarantee you have** — and not assuming a stronger
one than you've actually built — is what separates reliable data platforms from
ones quietly corrupting numbers.
