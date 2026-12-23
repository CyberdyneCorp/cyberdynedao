# Caching and CDNs

A **cache** stores the results of expensive work close to where it is needed so
repeated requests are fast. It trades a little staleness for a lot of speed and
takes load off your database.

Where caches live:

- **Client / browser** - avoids a network trip entirely.
- **Application / in-memory** - a store like **Redis** or Memcached in front of the database.
- **CDN (Content Delivery Network)** - caches static assets (images, video, JS) at edge locations near users worldwide.

The hard part is **invalidation** - keeping cached data from going stale.
Common policies: **TTL** (expire after a time), **write-through** (update cache
and DB together), and **eviction** like **LRU** (drop least-recently-used when full).

```text
Read path with cache:
  1. check cache
  2. HIT  -> return cached value (fast)
  3. MISS -> read DB, store in cache, return

Cache hit ratio = hits / (hits + misses)
  90 percent hit ratio => only 1 in 10 reads touches the DB.
```

```mermaid
graph LR
    A["Request"] --> B{"In cache"}
    B -->|"hit"| C["Return cached"]
    B -->|"miss"| D["Read database"]
    D --> E["Store in cache"]
    E --> C
```

Interview tip: add a cache to cut read latency and DB load, then immediately
address invalidation (TTL or write-through) so nobody asks "what about stale
data".
