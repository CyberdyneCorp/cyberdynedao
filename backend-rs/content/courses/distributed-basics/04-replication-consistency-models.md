# Replication & consistency models

To survive failure and serve reads at scale, distributed systems keep **multiple
copies** (replicas) of data. The hard question is the one from the System Design
track, now central: **how in-sync must the copies be?** That's the **consistency
model** — a contract about what a read can return.

From strongest (most intuitive, most expensive) to weakest (cheapest, most
available):

- **Linearizable (strong)** — the system behaves as if there's a **single copy**:
  every read sees the most recent write, and operations appear to take effect
  instantaneously in a single global order. Easiest to reason about; costs
  latency and availability (you may have to wait or refuse during partitions).
- **Sequential / causal** — weaker but useful: **causal** consistency guarantees
  that operations related by happens-before are seen in order by everyone (a
  reply never appears before the message it answers), while concurrent operations
  may be seen in different orders. Often the sweet spot.
- **Eventual** — replicas **converge** if writes stop, but a read may return
  **stale** data in the meantime. Cheapest and most available; fine for view
  counts, dangerous for bank balances.

The deep trade-off is the **CAP theorem** (System Design course): during a
network **partition** you must choose **consistency or availability**, never both.
Since partitions are unavoidable, real systems are **CP** (stay correct, may
reject requests) or **AP** (stay up, may serve stale data). And **PACELC** adds
the everyday tail: even with no partition, stronger consistency costs **latency**
(coordination round-trips).

The takeaway: **consistency is a dial, not a switch.** Strong consistency is a
convenience you *pay for* in latency and availability. A huge part of distributed
design is choosing the **weakest model your application can tolerate** — and the
logical-clock machinery you just learned is exactly how systems track causality
to offer models like causal consistency.
