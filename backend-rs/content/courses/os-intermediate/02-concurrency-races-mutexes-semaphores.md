# Concurrency: races, mutexes & semaphores

When threads share data, trouble starts. A **race condition**: the result
depends on the *timing* of interleavings. The classic — two threads both run
`balance = balance + 100`:

```
read balance (100) ─┐                 ┌─ read balance (100)
add 100 -> 200      │  interleaved →  │  add 100 -> 200
write 200 ──────────┘                 └─ write 200   # one +100 LOST!
```

The fix is to make the dangerous section **atomic** — a **critical section**
only one thread enters at a time. Primitives:

- **Mutex (lock)** — `acquire()` before the critical section, `release()` after.
  Only the holder proceeds; others block.
- **Semaphore** — a counter; allows up to *N* threads (a mutex is a binary
  semaphore). Used for pools and signalling.
- **Condition variables** — wait until some condition holds (e.g.
  producer–consumer: consumers wait until the buffer is non-empty).

The rules that keep you sane:

- **Hold locks briefly**, around the smallest critical section.
- **Always acquire multiple locks in the same global order** (prevents
  deadlock — next lesson).
- Prefer higher-level constructs (thread-safe queues, immutable data,
  message-passing) over hand-rolled locking when you can — they're far easier to
  get right.
