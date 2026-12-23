# Disk & I/O scheduling

On a spinning disk, **seek time** (moving the head) dominates, so the order you
service requests hugely affects throughput. Disk-scheduling algorithms reorder
the queue of cylinder requests:

- **FCFS** — service in arrival order. Fair, but the head zig-zags wildly.
- **SSTF (Shortest Seek Time First)** — nearest request next. Efficient but can
  **starve** far-away requests.
- **SCAN ("elevator")** — sweep the head in one direction servicing everything,
  then reverse. Like a lift: no starvation, smooth.
- **C-SCAN** — sweep one way, then jump back to the start (more uniform wait
  times than SCAN).

**SSDs change the calculus** — no moving head, so seek time ≈ 0 and ordering
matters far less; modern schedulers (or "none"/NVMe multi-queue) focus instead
on fairness, merging adjacent requests, and write amplification.

Either way the OS also **buffers and caches** aggressively: a **page cache**
holds recently read data in RAM, and writes are often **buffered** and flushed
in batches (which is why pulling power can lose un-flushed writes — and why
`fsync` and journaling exist). I/O is slow; the OS works hard to hide it behind
caching, reordering, and overlap with computation.
