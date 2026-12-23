# Deadlock

A **deadlock** is a standstill where processes each hold a resource and wait for
one another forever. The textbook case: P1 holds lock A and wants B; P2 holds B
and wants A. Neither yields.

Deadlock needs **all four Coffman conditions** at once — break any one and you're
safe:

1. **Mutual exclusion** — resources can't be shared.
2. **Hold and wait** — hold one resource while waiting for another.
3. **No preemption** — resources can't be forcibly taken.
4. **Circular wait** — a cycle of "waiting-for".

Strategies:

- **Prevention** — design out a condition. The easiest in practice: impose a
  **global lock ordering** so a circular wait is impossible.
- **Avoidance** — grant a request only if the system stays in a *safe* state
  (the **banker's algorithm**, next lesson).
- **Detection & recovery** — let deadlocks happen, detect cycles in the
  wait-for graph, then kill/restart a victim.
- **Ostrich algorithm** — ignore it and reboot if rare (yes, really — common for
  unlikely cases).

Most application code avoids deadlock simply by **acquiring locks in a
consistent order** and **not holding a lock while calling out** to code that
might grab another. The banker's algorithm shows the formal "is this safe?"
check you'll implement next.
