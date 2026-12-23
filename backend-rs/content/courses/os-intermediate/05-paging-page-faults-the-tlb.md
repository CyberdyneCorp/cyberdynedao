# Paging, page faults & the TLB

Virtual memory works in fixed-size **pages** (e.g. 4 KB). A **page table** maps
each virtual page to a physical **frame**. When a program accesses an address:

1. The CPU splits it into (page number, offset).
2. It looks up the frame in the page table.
3. If the page is in RAM → translate and go. If not → a **page fault**: the OS
   fetches it from disk into a frame (evicting another if memory is full), then
   retries.

Page faults are expensive (disk is ~100,000× slower than RAM), so we minimise
them. Two accelerators:

- **TLB (Translation Lookaside Buffer)** — a small cache of recent page→frame
  translations, so most lookups skip the page table entirely.
- **Locality** — programs reuse the same pages (loops, nearby data), so caching
  works.

More frames generally means fewer faults, with diminishing returns:

```plot
{"title": "Page-fault rate falls as you give a process more frames", "xLabel": "frames allocated", "yLabel": "page-fault rate", "xRange": [1, 12], "yRange": [0, 1.05], "functions": [{"expr": "exp(-0.45*x) + 0.03", "label": "fault rate", "color": "#dc2626"}]}
```

But *which* page to evict matters enormously — a good **replacement policy**
gets far fewer faults for the same memory. You'll compare two next. (Curiously,
for the naive FIFO policy, more frames can sometimes cause *more* faults —
**Bélády's anomaly**.)
