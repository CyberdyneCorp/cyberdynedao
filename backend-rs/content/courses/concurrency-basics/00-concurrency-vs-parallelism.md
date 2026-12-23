# Concurrency vs parallelism

These two words are used interchangeably and they shouldn't be — the distinction
is the foundation of everything that follows.

- **Concurrency** is about **dealing with many things at once** — *structure*. A
  program is concurrent if it has multiple independent **tasks in progress** that
  can be interleaved. One CPU core can be concurrent by rapidly switching between
  tasks (time-slicing): nothing runs *simultaneously*, but progress is made on
  many things.
- **Parallelism** is about **doing many things at once** — *execution*. A program
  is parallel if multiple computations literally run **at the same instant**, which
  requires multiple hardware execution units (cores, or thousands of GPU lanes).

Rob Pike's line: *"Concurrency is not parallelism."* Concurrency is a way to
**structure** a program as independent tasks; parallelism is **running** them
simultaneously. You can have:

```
Concurrent, not parallel:  1 core switching between tasks (async I/O)
Parallel, (implicitly) concurrent: many cores running tasks at once
Neither:                   one task, start to finish
```

**Why each matters:**

- **Concurrency** shines for **I/O-bound** work — waiting on the network, disk, or
  user. While one task waits, others run. (A web server handling thousands of
  slow connections needs concurrency, not necessarily many cores.)
- **Parallelism** shines for **CPU-bound** work — crunching numbers, rendering,
  training models. To go faster you must use more cores/GPUs *at the same time*.

This split drives every later decision: an I/O-bound Python service reaches for
**asyncio** (concurrency on one thread); a CPU-bound numerical job reaches for
**multiprocessing**, **numpy vectorization**, C++ **threads**, or **CUDA**
(true parallelism). Knowing whether your bottleneck is **waiting** or
**computing** tells you which tool you need — and using the wrong one (threads for
CPU work in Python, say) gives no speedup at all. Keep this distinction in mind
through the whole track.
