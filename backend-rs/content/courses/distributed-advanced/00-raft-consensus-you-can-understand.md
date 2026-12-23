# Raft: consensus you can understand

**Raft** is the consensus algorithm most systems reach for today, designed
explicitly to be *understandable* (unlike Paxos). It keeps a cluster's
**replicated log** identical across nodes so they behave like one reliable
machine. It decomposes consensus into three parts:

**1. Leader election** (last course). Time is split into **terms**; a node that
misses heartbeats becomes a candidate and needs a **majority** to win. At most one
leader per term.

**2. Log replication.** All client writes go to the **leader**, which appends the
command to its log and sends it to followers (**AppendEntries**). Once a
**majority** have stored the entry, the leader marks it **committed**, applies it
to its state machine, and tells followers to do the same. So every committed entry
lives on a majority — and since majorities overlap, a newly elected leader is
guaranteed to **already have** every committed entry.

**3. Safety.** Raft adds rules so the log can never diverge:

- **Election restriction** — a candidate can only win if its log is **at least as
  up-to-date** as the voter's, so a node missing committed entries can't become
  leader.
- **Log matching** — if two logs agree at some index/term, they agree on
  **everything before** it; followers reject AppendEntries that don't line up,
  and the leader **backfills** them into agreement.

The result is **linearizable** writes that tolerate up to ⌊N/2⌋ failures
(N = 5 survives 2). The price is that every commit needs a **majority round-trip**
(latency) and the cluster **halts** rather than split-brain when it can't reach a
majority — the deliberate **CP** trade-off. Raft underpins **etcd** (Kubernetes'
brain), **Consul**, **CockroachDB**, **TiKV**, and more — when you need a
strongly-consistent, fault-tolerant source of truth, this is the workhorse.
