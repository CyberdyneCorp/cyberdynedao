# Consistency in the real world

Theory meets engineering in how famous systems pick their spot on the
consistency/availability spectrum. A few landmark designs tie this track together:

- **Google Spanner — strong consistency, globally.** Spanner offers
  **externally consistent** (linearizable) transactions across continents. Its
  trick is **TrueTime**: GPS and atomic clocks give every datacentre a clock with
  a *bounded uncertainty* `ε`. To commit, Spanner **waits out the uncertainty**
  (a few ms) so timestamp order matches real order. It essentially **buys tighter
  clocks** to make global strong consistency practical — a **CP** system that
  pays latency for correctness.

- **Amazon Dynamo — availability first.** Dynamo (and Cassandra, Riak) chose
  **AP**: always accept writes, use **leaderless quorums** (tunable N/W/R),
  **vector clocks** to detect concurrent versions, **gossip** for membership, and
  **anti-entropy/Merkle** repair. Conflicts surface as **siblings** for the app
  (or a CRDT) to resolve. Built for "the shopping cart must *always* accept an
  add," even during failures.

- **Calvin / deterministic databases** — agree on a **global order of
  transactions first**, then execute deterministically, avoiding distributed
  locks.

Two principles worth carrying:

- **CALM theorem** — a program can be **consistent without coordination** *if and
  only if* it is **monotonic** (it only ever *adds* knowledge, never retracts).
  This is the theoretical "why" behind CRDTs and gossip: monotonic logic
  (grow-only sets/counters) needs no consensus; non-monotonic logic (uniqueness
  constraints, "is this the last seat?") does.
- **Coordination is the cost.** Strong consistency = coordination = latency +
  reduced availability. So the master skill is **needing coordination as rarely
  as possible**: push work to monotonic/CRDT-friendly designs, reserve
  consensus for the few things that truly require one global truth (leadership,
  uniqueness, money).

There's no universally "correct" consistency — only the **right trade-off for each
piece** of your system, made with eyes open.
