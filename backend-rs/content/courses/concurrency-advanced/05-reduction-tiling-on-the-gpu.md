# Reduction & tiling on the GPU

Two patterns show how the GPU memory hierarchy turns a naïve algorithm into a fast
one: **parallel reduction** and **tiled matrix multiply**. Both follow the same
recipe — **stage data into fast shared memory and reuse it**.

**Parallel reduction (sum of an array)** on the GPU uses the log-depth tree from
the Intermediate course, but the *implementation* is all about memory:

- Each block loads a chunk of global memory into **shared memory**, then threads
  combine pairs in shared memory over `log2` steps (`__syncthreads()` between
  steps so everyone sees the partial results).
- Each block emits one partial sum; a second pass reduces those. Tuning means
  **avoiding warp divergence** (use index patterns that keep active threads
  contiguous) and **bank conflicts** in shared memory.

**Tiled matrix multiply** is the classic shared-memory win. Naïve matmul re-reads
each row/column from slow **global** memory many times. The tiled version:

```
for each TILE:
   cooperatively load a tile of A and a tile of B into SHARED memory
   __syncthreads()
   each thread computes partial dot-products from the fast shared tiles
   __syncthreads()
accumulate across tiles -> C
```

By loading each value from global memory **once** and reusing it across the whole
tile, tiling slashes global-memory traffic — often a **several-fold** speedup over
the naïve kernel, turning a memory-bound kernel compute-bound.

The transferable lessons:

- **Reuse beats recompute-fetch.** The win is loading slow global data into fast
  shared memory **once** and reusing it many times (an explicit, programmer-managed
  cache).
- **`__syncthreads()` coordinates a block** — threads must agree on when shared data
  is ready before reading it (a barrier, from the synchronization lesson).
- **Don't hand-roll these** in production — **cuBLAS** (matmul), **CUB/Thrust**
  (reduction, scan, sort) are expertly tuned. Understand the pattern so you know
  *why* they're fast and can write custom kernels when no library fits.

This is the heart of high-performance GPU computing: the same parallel patterns
you already know, made fast by **deliberately orchestrating data through the memory
hierarchy**.
