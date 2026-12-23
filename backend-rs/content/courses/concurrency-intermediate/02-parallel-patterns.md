# Parallel patterns

Most parallel programs are built from a handful of reusable **patterns**. Knowing
them lets you recognise the right structure instead of inventing ad-hoc threading.

- **Map (embarrassingly parallel)** — apply the same independent operation to every
  element of a collection. No dependencies between items → near-perfect speedup.
  (Resize 10,000 images; `pool.map`.) The easiest and best case.
- **Reduce** — combine many values into one (sum, max, count) via the **log-depth
  tree** you just built. Map + reduce together = **MapReduce**, the backbone of big
  data (Data Engineering track).
- **Fork-join** — **fork** a task into independent sub-tasks that run in parallel,
  then **join** (wait for all) and combine results. Naturally **recursive** —
  parallel merge sort, quicksort, tree algorithms. The model behind Cilk, Java's
  ForkJoinPool, and rayon.

```
fork-join (parallel sum of an array):
  split array in half -> [fork left] [fork right] -> join -> add the two sums
```

- **Pipeline** — stages connected in series, each running concurrently on a
  different item, like an assembly line: while stage 3 processes item 1, stage 1
  processes item 3. Throughput rises to the **slowest stage**; great for streaming
  (decode → transform → encode).
- **Producer-consumer** — producers put work on a **shared queue**, consumers take
  it off; the queue **decouples** their rates and provides **backpressure** (a
  bounded queue makes fast producers wait). The fundamental coordination pattern
  (you'll simulate it next).
- **Scatter-gather** — distribute (scatter) a problem across workers, collect
  (gather) the partial results. The shape of most distributed queries.

**Choosing a pattern** comes down to the **dependency structure** of your problem:

```
Independent items?        -> map
Combine to one value?     -> reduce
Recursive divide-conquer? -> fork-join
Sequential stages?        -> pipeline
Decouple producers/consumers rates? -> producer-consumer queue
```

The deeper point: **expose independent work and minimise dependencies**. The
patterns are just well-understood dependency shapes that runtimes parallelise
well. Identify which one your problem fits and the parallelisation almost writes
itself — and dependencies you *can't* remove (the serial part) are exactly what
limits your speedup, which the scalability laws make precise.
