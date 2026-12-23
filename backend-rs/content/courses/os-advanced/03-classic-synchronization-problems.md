# Classic synchronization problems

Three textbook problems capture the hard parts of concurrency; recognising them
helps you spot the pattern in real systems.

**Producer–Consumer (bounded buffer).** Producers add items, consumers remove
them, sharing a fixed-size buffer. Needs coordination so producers block when
**full** and consumers block when **empty** — solved with two **semaphores**
(empty slots, full slots) plus a mutex. This is every work queue, pipeline, and
message broker.

**Readers–Writers.** Many threads read shared data; writers need exclusive
access. Maximise concurrent reads while keeping writes safe — and avoid starving
writers (or readers). This is the design behind read-write locks and database
concurrency.

**Dining Philosophers.** Five philosophers, five forks, each needs both
neighbours' forks to eat. The naive "grab left, then right" **deadlocks** if all
grab left at once. Classic fixes: impose a **global fork ordering** (break
circular wait), let only N-1 sit at once, or have one philosopher grab right
first. It's the canonical illustration of deadlock and the value of consistent
resource ordering.

The meta-lesson: concurrency bugs are about **coordination under
non-determinism**. Reach for proven patterns (bounded queues, RW locks) and
established primitives rather than improvising — and test under contention,
because these bugs hide until the worst possible moment.
