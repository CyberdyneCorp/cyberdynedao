# The CAP theorem

The **CAP theorem** is the most quoted (and most misquoted) result in distributed
systems. Three properties:

- **C — Consistency** — every read sees the most recent write (one up-to-date view
  of the data).
- **A — Availability** — every request gets a (non-error) response, even if some
  nodes are down.
- **P — Partition tolerance** — the system keeps working when the network **drops
  messages between nodes** (a *partition*).

The theorem: **during a network partition, you can have C or A, but not both.**
The nodes can't talk, so either you **refuse/stall** requests to avoid serving
stale data (choose **C**, sacrifice **A**) or you **answer anyway** from each side
and reconcile later (choose **A**, sacrifice **C**).

The crucial nuance: **partitions are not optional.** On a real network they
*will* happen, so **P is mandatory** — which means the real choice is **CP vs
AP**:

- **CP** (e.g. a strongly-consistent store, ZooKeeper, etcd) — stays consistent,
  may reject requests during a partition. Pick when correctness is non-negotiable
  (locks, leader election, money).
- **AP** (e.g. Cassandra, DynamoDB default) — stays available, may serve stale
  data during a partition, converging afterward. Pick when uptime beats
  perfect freshness (feeds, carts, telemetry).

**When there's no partition** (the normal case) you get both C and A — CAP only
forces the trade *during* a partition. The richer model **PACELC** adds the
everyday tail: *else* (no partition), you still trade **latency vs consistency**.
That "L vs C" is the daily reality — strong consistency costs round-trips even
when the network is healthy.
