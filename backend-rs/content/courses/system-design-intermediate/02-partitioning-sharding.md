# Partitioning & sharding

When data outgrows one machine (the petabytes your estimator predicted), you
**partition** (a.k.a. **shard**) it: split the dataset across many nodes, each
holding a slice. Done well, capacity and throughput scale *horizontally* with the
number of shards.

**How to choose the shard for a row** — by a **shard key**:

- **Range partitioning** — by key ranges (A–F on shard 1, G–M on shard 2…).
  Great for range scans ("all orders in March"), but prone to **hot spots** if
  traffic clusters (everyone's writing today's date → one shard melts).
- **Hash partitioning** — `shard = hash(key) % N`. Spreads load **evenly** and
  avoids hot spots, but kills range scans (adjacent keys scatter everywhere).
- **Directory / lookup** — a service maps key → shard explicitly. Flexible
  (you can move individual keys) at the cost of a lookup hop and a thing to keep
  available.

**Pick the shard key carefully** — it's the most consequential decision. A bad
key creates **hot shards** (a celebrity user, a single popular product) that
bottleneck the whole system regardless of how many shards you have.

The naive `hash(key) % N` has a fatal flaw: **change N (add/remove a node) and
almost every key remaps**, triggering a massive data reshuffle and cache
invalidation storm. The fix — **consistent hashing** — is next, and you'll build
it.

Sharding also complicates things you took for granted: **joins** across shards
are expensive, **transactions** spanning shards are hard, and **re-sharding** a
live system is a major operation. So shard only when you must, and choose the key
to keep related data together and load spread apart.
