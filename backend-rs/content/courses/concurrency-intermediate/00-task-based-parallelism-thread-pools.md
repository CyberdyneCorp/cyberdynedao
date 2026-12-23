# Task-based parallelism & thread pools

Creating a thread per unit of work is wasteful — thread creation has real overhead,
and spawning thousands oversubscribes the cores and thrashes the scheduler. The
modern approach is **task-based parallelism**: you express **what** can run
independently (tasks), and a **runtime** schedules them onto a **fixed pool** of
worker threads.

**Thread pools** keep a set of long-lived workers (typically ≈ number of cores)
pulling tasks from a queue:

```python
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor
with ProcessPoolExecutor() as pool:               # CPU-bound -> processes
    futures = [pool.submit(work, x) for x in items]
    results = [f.result() for f in futures]
```

```cpp
auto fut = std::async(std::launch::async, work, x);   // C++ task -> future
int r = fut.get();
```

**Futures / promises** are the glue: a **future** is a handle to a result that
**will exist later**. You submit a task, get a future immediately, keep working,
and **`get()`** the result when you need it (blocking only then). This decouples
*starting* work from *collecting* it.

**Work stealing** is the scheduling trick behind great task runtimes (TBB, Cilk,
Go, Rust's rayon, .NET TPL): each worker has its own task deque; an idle worker
**steals** tasks from a busy worker's queue. This balances load automatically even
when tasks have wildly different sizes — no central bottleneck.

Why think in **tasks, not threads**:

- **Right-sized parallelism** — the pool matches threads to hardware; you don't
  over/under-subscribe.
- **Composability** — tasks can spawn sub-tasks (fork-join) and the runtime sorts
  out scheduling.
- **Granularity control** — tasks too **fine** drown in scheduling overhead; too
  **coarse** and load is unbalanced. Aim for tasks big enough to dwarf scheduling
  cost yet numerous enough to keep all cores fed.

The shift from "manage threads" to "submit tasks and await futures" is the single
biggest ergonomic improvement in modern concurrency — you describe the *available
parallelism* and let a tuned runtime exploit it. The next lessons cover the
**patterns** you express on top of this.
