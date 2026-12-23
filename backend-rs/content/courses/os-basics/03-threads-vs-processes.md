# Threads vs processes

A **thread** is a unit of execution *within* a process. A process can have many
threads that **share its memory** (code, heap, globals) but each has its **own
stack and registers**.

| | Process | Thread |
|---|---|---|
| Memory | isolated, private | shared with siblings |
| Creation cost | heavy | light |
| Communication | IPC (pipes, sockets) | shared variables |
| A crash… | contained | can take down the whole process |

**Why threads?** Concurrency within one program — keep a UI responsive while
work runs, or use multiple CPU cores in parallel. The cost: shared memory means
**race conditions** if threads touch the same data without coordination (the
Intermediate course tackles this).

A **context switch** between threads is cheaper than between processes (no need
to swap the address space), but it isn't free — saving/restoring state and
cache effects add up. More threads is not always faster:

```plot
{"title": "Throughput rises, then thrashes (too many threads)", "xLabel": "number of threads", "yLabel": "useful work / sec", "xRange": [1, 16], "yRange": [0, 1.1], "functions": [{"expr": "x/4 * exp(-x/6)*2.7", "label": "throughput", "color": "#2563eb"}]}
```

Beyond the core count (plus some for I/O overlap), extra threads mostly add
switching and contention overhead. Match concurrency to the work and the
hardware.
