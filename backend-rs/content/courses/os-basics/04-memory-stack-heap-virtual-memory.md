# Memory: stack, heap & virtual memory

Each process sees a clean, private **address space**, laid out roughly:

```
high │  stack    ↓   (function calls, locals — grows down)
     │   ...
     │  heap     ↑   (malloc/new — grows up)
     │  data         (globals, static)
low  │  code         (the program instructions)
```

- **Stack** — fast, automatic: a frame is pushed on each function call (its
  locals, return address) and popped on return. Fixed-ish size — deep recursion
  blows it (**stack overflow**).
- **Heap** — dynamic memory you request and (in C/C++) must free. Flexible but
  slower, and the source of leaks and use-after-free bugs.

## The big illusion: virtual memory

Programs don't use physical RAM addresses. The OS + CPU's **MMU** give each
process a private **virtual** address space and translate virtual → physical
addresses on the fly, in fixed-size **pages**. This buys you:

- **Isolation** — a process literally cannot name another's memory.
- **More memory than you have** — inactive pages spill to disk (**swap**).
- **Simplicity** — every program is compiled as if it owns all of memory.

The page-table machinery (paging, the TLB, page faults) is the heart of the
Intermediate and Advanced courses — but the takeaway now: the addresses your
program sees are a convenient fiction the OS maintains.
