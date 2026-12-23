# Deadlock, livelock & starvation

Synchronization fixes races but introduces new failure modes where threads get
**stuck** or **treated unfairly**.

**Deadlock** — two or more threads each **wait forever** for a resource the other
holds. The textbook case: thread A locks resource 1 then wants 2; thread B locks 2
then wants 1 — both wait, neither yields.

```
A: lock(1) ... wants lock(2)   [held by B]
B: lock(2) ... wants lock(1)   [held by A]      -> frozen forever
```

Deadlock requires **all four Coffman conditions** simultaneously — break any one
and deadlock is impossible:

1. **Mutual exclusion** — resources can't be shared.
2. **Hold and wait** — a thread holds one resource while waiting for another.
3. **No preemption** — resources can't be forcibly taken away.
4. **Circular wait** — a cycle of threads each waiting on the next.

The most practical cure attacks **circular wait**: impose a **global lock
ordering** — always acquire locks in the same fixed order, and no cycle can form.
Others: acquire **all locks at once** (break hold-and-wait), use **timeouts**
(break no-preemption, then retry), or avoid multiple locks entirely. The famous
**Dining Philosophers** problem is deadlock in miniature (five philosophers, five
forks, everyone grabs left-then-right and starves) — solved exactly by ordering or
limiting concurrency.

**Livelock** — threads **aren't blocked**, but keep **reacting** to each other and
make **no progress** (two people stepping side-to-side in a corridor). They're
busy, yet stuck.

**Starvation** — a thread is **perpetually denied** a resource because others keep
winning it (e.g. low-priority threads never scheduled, or a writer starved by a
stream of readers). The cure is **fairness** — fair locks, aging, balanced
read-write policies.

The mental checklist whenever you hold more than one lock: **could these acquire in
a different order somewhere?** If yes, you risk deadlock — fix it with a consistent
**lock ordering**. You'll detect a deadlock cycle programmatically next, which is
exactly how the OS and databases find them in a **wait-for graph**.
