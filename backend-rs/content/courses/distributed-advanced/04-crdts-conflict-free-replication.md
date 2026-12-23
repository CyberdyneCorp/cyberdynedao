# CRDTs: conflict-free replication

Consensus (Raft/Paxos) gives strong consistency but costs a **coordination
round-trip** on every write and **halts** during partitions. For many features —
collaborative editing, shopping carts, counters, presence — that's too strict. We
want **AP**: every replica accepts writes locally (instant, always available) and
they **merge automatically** later, with **no conflicts and no coordination**.

**CRDTs (Conflict-free Replicated Data Types)** make this provably safe. A CRDT's
**merge** function is mathematically a **join semilattice** — it is:

- **Commutative** — `merge(a, b) = merge(b, a)` (order of merging doesn't matter).
- **Associative** — grouping doesn't matter.
- **Idempotent** — `merge(a, a) = a` (re-receiving the same state is harmless).

Because of these three properties, replicas that exchange state via **gossip**
(in any order, with duplicates and re-deliveries) are **guaranteed to converge**
to the **same** value — **strong eventual consistency**, with zero coordination.

**Two flavours:** **state-based (CvRDT)** ship the whole merged state; **op-based
(CmRDT)** ship operations (which must be commutative). Common CRDTs:

- **G-Counter** — grow-only counter: a vector of per-replica counts; merge =
  element-wise max; value = sum. (PN-Counter adds a second vector for decrements.)
- **G-Set / OR-Set** — sets with add (and, for OR-Set, remove via unique tags so
  concurrent add/remove resolve deterministically).
- **LWW-Register** — last-writer-wins by timestamp.
- **Sequence CRDTs** (RGA, Logoot) — power real-time collaborative text editors.

The trade-off: CRDTs guarantee **convergence**, but the *merge policy* may not
match business intent (e.g. LWW silently drops a concurrent update; a counter
can't enforce "never below zero"). They shine for **high availability, offline-
first, and collaboration** (used in Redis, Riak, Automerge, Figma-style editors).
You'll build a G-Counter and watch it converge regardless of merge order next.
