# CPU scheduling algorithms

With more ready processes than CPUs, the **scheduler** picks who runs next. The
classics, with their trade-offs:

- **FCFS (First-Come-First-Served)** — a simple queue. Fair-ish, but a long job
  at the front delays everyone (the **convoy effect**).
- **SJF (Shortest Job First)** — run the shortest burst next. *Optimal* average
  waiting time, but you must know/estimate burst lengths, and long jobs can
  **starve**.
- **Round-Robin (RR)** — time slices in rotation. Great **responsiveness** for
  interactive systems; quantum size is the key knob.
- **Priority** — highest priority first. Flexible, but low-priority jobs can
  starve → fix with **aging** (raise priority the longer you wait).

Key metrics to compare them by:

- **Waiting time** — time spent ready but not running.
- **Turnaround** — total time from arrival to completion.
- **Response time** — arrival to *first* run (what interactive users feel).

**Preemptive** schedulers (RR, preemptive SJF) can interrupt a running process;
**non-preemptive** ones (FCFS, plain SJF) run a job to its next block/exit. Real
OSes use **multi-level feedback queues** — multiple priority queues with
different quanta, automatically demoting CPU-hogs and favouring interactive jobs.
You'll measure these next.
