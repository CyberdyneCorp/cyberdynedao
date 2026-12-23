# The GPU & the CUDA model

A CPU has a few powerful cores optimised for **latency** (finish one task fast). A
**GPU** has **thousands** of simpler cores optimised for **throughput** (finish a
*huge number* of tasks per second). For problems with massive **data parallelism**
— the same operation over millions of elements — a GPU can be **10–100×** faster.
**CUDA** is NVIDIA's model for programming them in C++.

**SIMT — Single Instruction, Multiple Thread.** You write a **kernel**: a function
describing what **one** thread does. The GPU runs that kernel across **thousands of
threads** at once, each on a different data element. The threads are organised in a
hierarchy:

```
Grid  ─┬─ Block (0)  ─┬─ Thread (0)
       │              ├─ Thread (1)
       │              └─ ... up to ~1024 threads
       ├─ Block (1)
       └─ ... up to billions of blocks
```

- **Thread** — runs one instance of the kernel.
- **Block** — a group of threads (≤ ~1024) that can **cooperate** via fast
  **shared memory** and **synchronize** (`__syncthreads()`).
- **Grid** — all the blocks for one kernel launch.

You choose the **launch configuration** — how many blocks and threads per block:

```cuda
// launch: gridDim blocks, blockDim threads each
vectorAdd<<<numBlocks, threadsPerBlock>>>(a, b, c, n);
```

**Warps** are the execution reality: the GPU runs threads in lockstep groups of
**32** (a **warp**) — all 32 execute the *same* instruction at once. This drives
the golden rule of GPU performance: **avoid warp divergence**. If threads in a warp
take different branches of an `if`, the warp executes **both** paths serially
(masking off threads), wasting work. Keep threads in a warp on the **same path**.

The fundamental shift from CPU thinking: don't ask "how do I split this across 8
threads?" — ask "**how do I express this as the same operation over a million
independent elements?**" That data-parallel mindset (the vectorization idea from
the Basics course, at massive scale) is what the GPU rewards. Next: feeding those
thousands of threads with data fast enough.
