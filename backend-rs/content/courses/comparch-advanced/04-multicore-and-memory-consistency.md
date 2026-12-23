# Multicore and memory consistency

When ILP ran out of steam, the industry went **parallel**: put many cores on a
chip. That solves the throughput problem but creates a new one -- the cores share
memory, and each has its **own cache**. What happens when two caches hold the same
line and one core writes it?

## Cache coherence and MESI

**Coherence** guarantees all cores see a consistent view of each memory location.
The standard mechanism is a **snooping** protocol like **MESI**, where every cache
line is in one of four states:

| State | Meaning |
|-------|---------|
| **M** odified | this cache has the only, dirty copy |
| **E** xclusive | only copy, clean (matches memory) |
| **S** hared | possibly in other caches, clean |
| **I** nvalid | not valid here |

```mermaid
stateDiagram-v2
  [*] --> Invalid
  Invalid --> Exclusive: read miss (no other copy)
  Invalid --> Shared: read miss (others have it)
  Exclusive --> Modified: local write
  Shared --> Modified: local write (invalidate others)
  Modified --> Shared: another core reads
  Shared --> Invalid: another core writes
```

A write must **invalidate** other copies first -- which costs cross-core traffic.

## False sharing: the silent performance killer

If two cores write **different variables that happen to share one cache line**,
the line ping-pongs between them via invalidations even though there's no real
sharing. The cure is **padding/aligning** hot per-core data to separate cache
lines. Slide the contention and watch effective bandwidth collapse:

```plot
{"title": "False sharing: throughput collapses with contention (slide cores)", "xLabel": "write contention level", "yLabel": "relative throughput", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "cores", "range": [2, 16], "value": 8, "label": "cores hammering one line"}], "functions": [{"expr": "1/(1 + x*cores/10)", "label": "throughput with false sharing"}]}
```

## Shared vs distributed memory

- **Shared memory** -- all cores see one address space (multicore CPUs, SMP).
  Easy to program, hard to scale (coherence traffic grows).
- **Distributed memory** -- each node has private memory; communication is
  explicit message passing (clusters, supercomputers). Scales further, harder to
  program.

## Memory consistency and synchronization

**Consistency** is the *ordering* rule for memory operations across cores.
Hardware uses **relaxed** models for speed, so programmers need
**synchronization** -- **atomic** read-modify-write instructions
(`compare-and-swap`, `LL/SC`), **locks/mutexes**, and **memory barriers
(fences)** -- to enforce ordering where it matters.

```c
/* An atomic compare-and-swap: the building block of lock-free code */
_Bool cas(int *p, int expected, int desired) {
    return __atomic_compare_exchange_n(p, &expected, desired, 0,
                                       __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST);
}
```

```python
# Amdahl again, but the serial part is now lock contention
def parallel_speedup(cores, serial_fraction):
    return 1 / (serial_fraction + (1 - serial_fraction) / cores)
print(round(parallel_speedup(16, 0.1), 2))   # ~6.4, not 16
```

> **Practical insight:** the hardest bugs in parallel code -- data races, torn
> reads, lost updates -- come from missing synchronization on a relaxed memory
> model. "It worked on my machine" often means "the race didn't trigger today".

**Next:** specialized hardware that leaves general cores behind -- accelerators.
