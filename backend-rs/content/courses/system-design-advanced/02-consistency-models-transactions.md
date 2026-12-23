# Consistency models & distributed transactions

Beyond "strong vs eventual" there's a **spectrum** of guarantees, and naming the
one you need prevents both bugs and over-engineering:

- **Strong / linearizable** — reads always see the latest write, as if there were
  one copy. Strongest, costliest.
- **Read-your-writes** — *you* always see *your own* updates (others may lag).
  Often the practical minimum for good UX.
- **Monotonic reads** — you never see time go backwards (no reading newer then
  older).
- **Causal** — operations that are cause-and-effect are seen in order by everyone
  (a reply never appears before the message it answers).
- **Eventual** — replicas converge if writes stop; cheapest, most available.

**Distributed transactions** — updating data across multiple shards/services
atomically — are the hard case:

- **Two-Phase Commit (2PC)** — a coordinator asks all participants to *prepare*,
  then *commit* only if all said yes. Gives atomicity but is **blocking**: if the
  coordinator dies mid-commit, participants are stuck holding locks. Slow and
  fragile at scale.
- **Saga** — model a long transaction as a **sequence of local transactions**,
  each with a **compensating action** to undo it. If step 4 fails, run the
  compensations for 3,2,1 (refund, release inventory, cancel order). No global
  locks; **eventual** consistency; you must design the undo logic. The default for
  microservices.

The pragmatic stance: **avoid distributed transactions when you can** — keep data
that changes together on the **same shard/service**, and lean on **idempotency
keys** so retries are safe. When you truly need cross-service atomicity, reach for
a **saga**, not 2PC. The next lab makes one quorum-consistency knob concrete.
