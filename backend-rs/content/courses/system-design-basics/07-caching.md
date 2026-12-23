# Caching

A **cache** is a small, fast store of *frequently used* data placed in front of a
slow source (a database, a disk, a remote service). Because memory is ~100,000×
faster than a cross-continent round trip, a cache hit can turn a 150 ms request
into a sub-millisecond one — and it offloads the database so it survives traffic
spikes. Caching is the single highest-leverage performance tool in system design.

**Where caches live** (often several at once):

- **Client / browser** — avoid the request entirely.
- **CDN** — cache static content at the edge, near users (Networking track).
- **Application cache** — Redis/Memcached holding hot query results, sessions.
- **Database cache** — the DB's own buffer pool.

**Read patterns:**

- **Cache-aside (lazy)** — app checks cache; on a **miss**, reads the DB and
  populates the cache. Most common; only caches what's actually requested.
- **Read-through** — the cache itself fetches from the DB on a miss (app only
  talks to the cache).

**Write patterns:**

- **Write-through** — write cache *and* DB together: consistent, slightly slower
  writes.
- **Write-back** — write cache now, DB later (async): fast, but risks data loss
  on crash.

**The hard parts** — caching's famous trade-off is **staleness vs freshness**:

- **TTL (expiry)** — entries auto-expire; bounds staleness.
- **Invalidation** — on a write, evict/update the cached copy. *"There are only
  two hard things in CS: cache invalidation and naming things."*
- **Eviction** — the cache is finite; when full, which entry goes? **LRU** (least
  recently used) is the default; **LFU** and **FIFO** are alternatives. (You'll
  build an LRU cache in the next course.)

A good cache strategy can cut load by 90%+; a bad one serves stale data or
stampedes the DB when many keys expire at once. Cache **hot, read-heavy,
tolerant-of-slight-staleness** data first.
