# Cache eviction policies

A cache is finite, so when it fills up, adding an entry means **evicting** one.
Which one you drop is the **eviction policy**, and it decides your **hit rate** —
the single number that determines whether the cache is helping.

- **LRU (Least Recently Used)** — evict whatever hasn't been touched for the
  longest time. Bets that *recently used = soon used again* (temporal locality).
  The sensible default for most workloads.
- **LFU (Least Frequently Used)** — evict the entry with the fewest accesses.
  Better when popularity is stable, but slow to forget once-hot items.
- **FIFO (First In, First Out)** — evict the oldest inserted, ignoring use. Simple
  but usually worse than LRU (it'll evict a hot entry just because it's old).
- **Random** — evict any entry. Surprisingly competitive and trivially cheap;
  used when tracking order is too expensive.

**Implementing LRU efficiently** needs O(1) lookup *and* O(1) recency update. The
classic trick is a **hash map + doubly-linked list**: the map gives O(1) lookup;
the list orders entries by recency, and on each access you move the node to the
front. Eviction pops the tail. (Many languages provide this directly — Python's
`OrderedDict`, Java's `LinkedHashMap`.)

Beware **cache stampede**: if many popular keys expire at the same instant, all
the misses hammer the database at once. Mitigations: **jittered TTLs**, serving
slightly-stale data while one request refreshes, or a lock so only one caller
recomputes. You'll build an LRU cache by hand next.
