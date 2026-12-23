# Paxos & the consensus landscape

**Paxos** (Leslie Lamport, 1998) was the first proven-correct consensus
algorithm, and for two decades it *was* distributed consensus. It's famous for two
opposite reasons: it's foundational, and it's **notoriously hard to understand**
and to implement correctly.

The essence (single-decree Paxos) is a two-phase protocol among **proposers**,
**acceptors**, and **learners**, using **ballot numbers** and **majority quorums**:

1. **Prepare** — a proposer picks a ballot number `n` and asks a majority of
   acceptors to **promise** not to accept anything older than `n` (and to report
   any value they've already accepted).
2. **Accept** — if a majority promise, the proposer asks them to **accept** value
   `v` at ballot `n` — but if any acceptor already had a value, the proposer
   **must reuse that value**. This subtle rule is what preserves **safety**: once
   a value could have been chosen, every later ballot proposes the same value.

Majority overlap again does the heavy lifting: any two majorities share an
acceptor, so two different values can't both be chosen.

**The landscape:**

- **Multi-Paxos** — run Paxos repeatedly for a *log* of values with a stable
  leader (so you skip Phase 1 most of the time). Essentially what Raft also
  achieves, more legibly.
- **Raft** — same guarantees, optimised for understandability; the modern default.
- **ZAB** — ZooKeeper's protocol, similar in spirit.
- **Byzantine fault tolerance (PBFT, Tendermint)** — a *harder* model where nodes
  may be **malicious/lying**, not just crashed. Needs **3f + 1** nodes to tolerate
  *f* traitors and powers blockchains; crash-tolerant Paxos/Raft only need
  **2f + 1**.

You rarely implement these yourself — you use etcd/ZooKeeper/Consul. The value is
recognising **when you need consensus** (leader election, config, metadata,
locks) versus when **weaker, cheaper** coordination (quorums, CRDTs, gossip) will
do — usually the smartest architectural move is to need consensus **as rarely as
possible**.
