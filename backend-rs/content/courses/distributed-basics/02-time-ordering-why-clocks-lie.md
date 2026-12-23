# Time & ordering: why clocks lie

A single program has one clock and one obvious order of events. A distributed
system has **neither** — and this breaks intuitions hard.

**Physical clocks disagree.** Every machine has its own quartz clock, and they
**drift** apart (and get corrected by NTP in jumps). So two servers' wall-clock
readings can differ by **milliseconds to seconds**. That means you **cannot**
order events across machines by comparing timestamps — "event A has an earlier
timestamp than B" does **not** prove A happened first. Using wall-clock time to
decide "who wrote last" silently corrupts data.

**What we actually need is *ordering*, not time.** Often you don't care what time
it was — you care whether **A could have caused B**. Leslie Lamport's insight:
define a logical **happens-before** relation (written `→`):

- If A and B are in the **same process** and A comes first, then `A → B`.
- If A is a **send** and B is the matching **receive**, then `A → B`.
- It's **transitive**: if `A → B` and `B → C`, then `A → C`.

If neither `A → B` nor `B → A`, the events are **concurrent** (`A ‖ B`) — they
could have happened in either order and **neither could have influenced the
other**. Concurrency isn't a bug; it's the normal state of independent events.

**Logical clocks** capture this relation *without* synchronised time. A **Lamport
clock** is a simple integer counter per process:

1. Before each event, increment your counter.
2. When you **send** a message, attach your counter.
3. When you **receive**, set your counter to `max(local, received) + 1`.

This guarantees: if `A → B` then `timestamp(A) < timestamp(B)`. (The converse
isn't true — a smaller timestamp doesn't prove happens-before; vector clocks fix
that, next course.) You'll implement Lamport clocks next — the foundation for
reasoning about order in a world with no shared clock.
