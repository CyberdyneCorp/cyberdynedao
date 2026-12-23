# Memory models & ordering

Here's a truth that shocks people: on modern hardware, **threads don't
automatically see each other's writes in the order they happened.** Both the
**compiler** and the **CPU reorder** memory operations for speed, and each core has
its own **caches/store buffers**. Without rules, one thread's carefully-ordered
writes can appear **jumbled** to another. A **memory model** defines exactly what
orderings are guaranteed.

The intuitive ideal is **sequential consistency** — operations appear in a single
global order consistent with each thread's program order. Easy to reason about, but
**expensive** (it forbids optimisations), so real hardware is weaker by default.

The classic gotcha (without synchronization):

```
init: x = 0, ready = 0
Thread A: x = 42;  ready = 1;       // writes, in this order
Thread B: while(!ready){}  print(x); // may print 0!
```

Thread B can see `ready == 1` but **still read `x == 0`**, because the two writes
in A were reordered or not yet visible. The fix is **memory ordering**.

**C++ `std::memory_order`** lets you choose the guarantee per atomic operation:

```cpp
std::atomic<bool> ready{false};
data = 42;
ready.store(true, std::memory_order_release);   // publish: prior writes visible
// reader:
if (ready.load(std::memory_order_acquire))      // acquire: see those writes
    use(data);                                   // guaranteed to see 42
```

- **acquire/release** — a release **publishes** all prior writes; a matching
  acquire **sees** them. The standard, cheap way to hand data between threads.
- **relaxed** — atomicity only, **no ordering** (for counters where order doesn't
  matter) — fastest, easy to misuse.
- **seq_cst** — the default in C++ atomics: full sequential consistency, safest,
  most expensive.

A subtle performance trap from the same hardware reality: **false sharing** — two
threads update *different* variables that happen to live on the **same cache
line**, so the cache line ping-pongs between cores and performance collapses even
with no logical sharing. The fix: **pad/align** hot per-thread data to separate
cache lines.

The lesson: **locks and atomics don't just prevent races — they establish memory
ordering** so threads agree on what happened. In high-level languages and with
proper mutexes this is handled for you; in lock-free C++ you reason about it
explicitly. When in doubt, use a mutex or `seq_cst` — reach for relaxed orderings
only when profiling demands it and you can prove correctness.
