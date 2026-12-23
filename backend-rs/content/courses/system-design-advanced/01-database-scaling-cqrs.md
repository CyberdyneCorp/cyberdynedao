# Database scaling & CQRS

The database is usually the **first hard bottleneck** — it's stateful, so you
can't just add stateless copies. The escalation ladder:

1. **Indexing & query tuning** — the cheapest win. A missing index turns a fast
   lookup into a full-table scan. Fix the queries before changing the
   architecture.
2. **Connection pooling & caching** — reuse connections; put a cache in front to
   absorb reads.
3. **Read replicas** — replicate the data; send **reads** to replicas, **writes**
   to the leader. Scales read-heavy workloads (most of them). Watch for
   **replication lag** — a read right after a write may be stale ("read-your-own-
   writes" needs care).
4. **Vertical partitioning** — split *tables/columns* across databases by domain
   (users DB, orders DB). Often pairs with breaking a monolith into services.
5. **Horizontal sharding** — split *rows* across nodes by shard key (last
   course). The big gun; complicates joins and transactions.

**SQL vs NoSQL** in one breath: **SQL** gives you joins, **ACID** transactions,
and strong consistency — pick it when relationships and correctness matter (most
apps). **NoSQL** (document/key-value/wide-column) trades those for **horizontal
scale**, flexible schemas, and high write throughput — pick it for huge scale,
simple access patterns, or semi-structured data. Many systems use **both** (SQL
for orders, a key-value store for sessions).

**CQRS (Command Query Responsibility Segregation)** splits the **write** model
from the **read** model: writes go to a normalised store optimised for
correctness; reads come from **denormalised**, pre-computed views (often built by
consuming a change/event stream) optimised for fast queries. It powers feeds and
dashboards — at the cost of eventual consistency between the two sides and more
moving parts. **Denormalisation** in general — storing redundant, pre-joined data
— is a core scaling tactic: trade storage and write complexity for fast reads.
