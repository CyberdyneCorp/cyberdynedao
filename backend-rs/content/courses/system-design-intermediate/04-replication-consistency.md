# Replication & consistency

**Replication** keeps copies of data on multiple nodes. It buys **durability**
(lose a node, keep the data), **availability** (serve from a surviving replica),
and **read scalability** (spread reads across copies). It's how systems survive
hardware failure — and it introduces the central headache of distributed data:
**keeping the copies in agreement**.

**Topologies:**

- **Leader–follower (primary–replica)** — all writes go to one **leader**, which
  streams changes to **followers** that serve reads. Simple and common.
- **Multi-leader** — several nodes accept writes (e.g. one per region). Lower
  write latency, but **write conflicts** must be resolved.
- **Leaderless (quorum)** — clients write to several replicas directly (Dynamo
  style). Robust, with quorum rules to stay consistent (Advanced course).

**Sync vs async replication** is the key knob:

- **Synchronous** — the leader waits for follower(s) to confirm before
  acknowledging the write. **No data loss** on leader failure, but **slower** and
  stalls if a follower is down.
- **Asynchronous** — leader acks immediately, replicates in the background.
  **Fast**, but a leader crash can **lose** the last unreplicated writes, and
  followers serve slightly **stale** reads (**replication lag**).

This gives the **strong vs eventual consistency** choice:

- **Strong** — every read sees the latest write. Intuitive, but costs latency
  and availability (you may have to wait or refuse during partitions).
- **Eventual** — replicas converge *eventually*; reads may be briefly stale. Far
  more available and scalable — fine for likes/feeds, dangerous for bank
  balances.

Choosing per-feature ("strong for payments, eventual for view counts") is normal.
**The CAP theorem** (next) formalises *why* you can't simply have it all.
