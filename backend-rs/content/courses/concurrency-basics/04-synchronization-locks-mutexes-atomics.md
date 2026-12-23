# Synchronization: locks, mutexes & atomics

If shared mutable state causes races, **synchronization** is how you tame it —
imposing order so only safe interleavings happen.

**The mutex (mutual exclusion lock)** is the workhorse. A thread **acquires** the
lock before touching shared data and **releases** it after; only one thread can
hold it at a time, so the protected region — the **critical section** — runs
**atomically** with respect to other threads:

```python
# Python
import threading
lock = threading.Lock()
def increment():
    with lock:            # acquire ... release (even on exception)
        counter[0] += 1   # critical section: now safe
```

```cpp
// Modern C++
#include <mutex>
std::mutex m;
{
    std::lock_guard<std::mutex> guard(m);   // RAII: unlocks at scope exit
    ++counter;                               // critical section
}
```

Other synchronization primitives, each for a job:

- **Atomic operations** — for simple updates (a counter, a flag), an **atomic**
  (`std::atomic<int>`, hardware compare-and-swap) does the read-modify-write as
  one indivisible instruction — **lock-free** and faster than a mutex.
- **Read-write lock** — many concurrent readers **or** one writer; great for
  read-heavy data.
- **Semaphore** — a counter permitting up to N concurrent holders (e.g. limit to
  10 simultaneous downloads).
- **Condition variable** — wait until a condition holds ("buffer not empty"),
  used to coordinate, not just exclude (producer-consumer, next course).
- **Barrier** — all threads wait until everyone reaches a point, then proceed
  together (common in parallel algorithms).

The costs and pitfalls you must respect:

- **Contention** — if many threads fight over one lock, they **serialise** and you
  lose parallelism (the lock becomes the bottleneck). Keep critical sections
  **short** and lock **granularity** fine.
- **Deadlock** — acquire locks in inconsistent orders and threads wait on each
  other forever (a whole lesson in the next course).
- **Overhead** — locking isn't free; over-synchronising kills performance.

The guiding principle: **synchronise the minimum necessary**, prefer **atomics**
for simple cases, prefer **not sharing** at all where you can, and keep critical
sections tiny. Correctness first — a fast program that's occasionally wrong is
worthless — but the art is being correct **and** keeping threads actually running
in parallel.
