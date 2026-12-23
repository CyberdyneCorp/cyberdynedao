# Real-time & embedded operating systems

A general-purpose OS optimises **average** throughput and fairness. A
**real-time OS (RTOS)** optimises something different: **predictability** —
meeting **deadlines**, every time.

- **Hard real-time** — missing a deadline is a failure (an airbag controller, a
  motor control loop, a pacemaker). Timing is part of correctness.
- **Soft real-time** — occasional misses degrade quality but aren't catastrophic
  (video playback, audio).

What an RTOS does differently:

- **Deterministic scheduling** — typically fixed-priority **preemptive** with
  bounded latency; analysed with **Rate-Monotonic** or **Earliest-Deadline-First
  (EDF)** so you can *prove* deadlines are met.
- **Bounded everything** — predictable interrupt latency; avoid or bound
  features whose timing varies (paging, garbage collection, dynamic allocation).
- **Priority inheritance** — when a high-priority task waits on a lock held by a
  low-priority one, temporarily boost the holder to avoid **priority inversion**
  (the bug that froze the Mars Pathfinder).

Examples: FreeRTOS, Zephyr, QNX, VxWorks — running on microcontrollers and
safety-critical hardware. This ties straight back to the **Embedded** and
**Control** courses: firmware engineers live in RTOS land, where "fast on
average" loses to "always on time".
