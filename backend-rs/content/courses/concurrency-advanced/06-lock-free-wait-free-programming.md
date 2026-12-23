# Lock-free & wait-free programming

Locks are correct but have costs: **contention** serialises threads, a thread that
sleeps **holding** a lock blocks everyone, and locks risk **deadlock**.
**Lock-free** programming avoids locks entirely, using **atomic** hardware
operations so threads coordinate without ever blocking each other.

The cornerstone is **Compare-And-Swap (CAS)**: an atomic instruction that says
"if this memory still equals the value I expect, set it to my new value — all in
one indivisible step." It returns whether it succeeded.

```cpp
std::atomic<int> value{0};
int expected = value.load();
int desired;
do {
    desired = expected + 1;                                 // compute new value
} while (!value.compare_exchange_weak(expected, desired));  // retry if it changed
```

The pattern is **optimistic**: read, compute a new value, and CAS it in — if
another thread changed it meanwhile, **retry**. No thread ever waits on another; a
stalled thread can't block the rest. Progress guarantees form a hierarchy:

- **Lock-free** — the system as a whole always makes progress (some thread
  succeeds), though an individual thread might retry.
- **Wait-free** — **every** thread finishes in a bounded number of steps (the
  strongest, hardest guarantee).

The infamous trap is the **ABA problem**: a value reads as **A**, another thread
changes it to **B** and back to **A**, so your CAS **succeeds** as if nothing
changed — but the world did (e.g. a freed-and-reallocated node). Cures: **tagged
pointers** (a version counter alongside the value, so A-with-tag-1 ≠ A-with-tag-2)
or safe reclamation schemes (**hazard pointers**, epoch-based reclamation).

The honest trade-off: lock-free data structures (queues, stacks, hash maps) can
**scale better under contention** and avoid deadlock, but they are **extremely hard
to get right** — subtle memory-ordering bugs, the ABA problem, and reclamation make
them a domain for experts. The pragmatic guidance: **use well-tested library
implementations** (`std::atomic`, concurrent containers, `folly`, `boost`) rather
than rolling your own, and reach for lock-free only where profiling proves lock
contention is the bottleneck. For most code, a short critical section under a good
mutex is correct, fast enough, and *far* safer.
