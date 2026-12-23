# Race conditions & shared state

Here's why concurrency is genuinely hard. When multiple threads **share mutable
state**, the *interleaving* of their operations is **non-deterministic** — and
some interleavings produce **wrong answers**. That's a **race condition**.

The classic example: two threads each increment a shared counter. The innocent
line `counter += 1` is **not atomic** — it's really three steps:

```
1. READ   counter into a register      (temp = counter)
2. MODIFY  add 1 in the register        (temp = temp + 1)
3. WRITE   store back to counter        (counter = temp)
```

If two threads interleave those steps, an update is **lost**:

```
Thread A: READ counter (0)
Thread B: READ counter (0)          <- both saw 0
Thread A: temp=1, WRITE counter=1
Thread B: temp=1, WRITE counter=1   <- B overwrites; one increment vanished!
```

Two increments, but `counter` ends at **1**, not 2. Run it a million times across
threads and you lose a random number of updates every run.

What makes races so insidious:

- **Non-deterministic** — they depend on timing/scheduling, so the bug appears
  *sometimes*, often not under a debugger ("Heisenbug").
- **Invisible in the source** — the code *looks* correct; the danger is in what
  the hardware/runtime is allowed to interleave and reorder.

A **data race** specifically = two threads access the **same memory**, **at least
one writes**, and there's **no synchronisation** ordering them. In C++ a data race
is **undefined behaviour** (anything can happen); in Python the GIL prevents memory
corruption but `+=` can still lose updates.

The cause is always the same trio: **shared + mutable + concurrent**. Remove any
one and the race is gone — which is the key to the cures:

- **Don't share** — give each thread its own data (or use processes/immutability).
- **Don't mutate** — use immutable data and message passing.
- **Synchronise** — make the critical section **atomic** with a lock (next lesson).

You'll watch a lost update happen, deterministically, in the next lab.
