# Processes, threads & the OS

To run tasks concurrently the operating system gives you two units of execution
(Operating Systems track, here from the concurrency angle):

- **Process** — an independent program with its **own private memory space**. Two
  processes are **isolated**: one crashing or corrupting memory can't directly
  harm another. Communication needs explicit **IPC** (pipes, sockets, shared
  memory). Heavier to create.
- **Thread** — a unit of execution **inside** a process. Threads of one process
  **share the same memory** (heap, globals), so they communicate cheaply by
  reading/writing shared data — but that shared memory is exactly what makes
  threads **dangerous** (races, next lesson). Lighter to create; each has its own
  stack and registers.

```
Process A                      Process B
 ├─ shared heap (threads see)   ├─ separate heap
 ├─ Thread 1 (own stack)        └─ Thread 1
 └─ Thread 2 (own stack)
```

**Context switching** is how one core runs many threads: the OS **scheduler**
saves a thread's registers/state, loads another's, and resumes it — fast, but not
free (it costs cycles and cache misses, so spawning thousands of OS threads has
real overhead). On an N-core machine, up to N threads run **truly in parallel**;
beyond that they're **interleaved**.

The crucial trade-off you choose constantly:

- **Threads (shared memory)** — fast communication, low overhead, but you must
  **synchronise** access to shared data (the hard part). Best for closely
  cooperating tasks.
- **Processes (isolated memory)** — safe by isolation, no data races, but
  communication is explicit and heavier. Best for independent tasks or fault
  isolation (and, in Python, to escape the GIL — soon).

Modern systems also add lighter abstractions on top — **green threads /
coroutines** (asyncio tasks, Go goroutines) scheduled in **user space** without an
OS thread each, so you can have *millions* of concurrent tasks cheaply. But under
everything sits this reality: **isolated processes vs shared-memory threads**, and
the OS scheduler interleaving them onto a finite number of cores.
