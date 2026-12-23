# Bloom filters & probabilistic data structures

At scale, exact answers can be too expensive in memory. **Probabilistic data
structures** trade a controlled amount of error for *huge* space savings — a
recurring system-design superpower.

The **Bloom filter** answers one question — *"have I seen this item?"* — using a
tiny bit array and *k* hash functions:

- **Insert** — hash the item with *k* functions; set those *k* bits to 1.
- **Query** — hash again; if **any** of those *k* bits is 0, the item is
  **definitely not** present. If **all** are 1, it's **probably** present.

The asymmetry is the whole point: **no false negatives**, but **false positives**
are possible (other items' bits can collide to set all *k*). You tune the
false-positive rate with the bit-array size *m* and hash count *k*; more bits per
element → fewer collisions → lower error.

**Why it's everywhere:** a Bloom filter for "is this key in the database?" lets a
system **skip an expensive disk/network lookup** for the vast majority of *absent*
keys — used in databases (LSM-trees like Cassandra/RocksDB skip SSTables), CDNs
(cache admission), web crawlers (seen-URL sets), and spam/duplicate detection. It
might use **~10 bits per element** for a 1% false-positive rate — versus storing
the full keys.

Cousins worth knowing: **Counting Bloom filter** (supports deletion),
**HyperLogLog** (estimates *cardinality* — "how many unique visitors?" — in
kilobytes instead of gigabytes), and **Count-Min Sketch** (estimates frequencies
of a stream). All follow the same bargain: **accept bounded error, save enormous
space.** You'll build a Bloom filter next.
