# Why GPUs? Throughput over latency

A CPU is a **latency machine**: a few powerful cores, huge caches, branch
predictors and out-of-order execution - all to finish *one* task as fast
as possible. A GPU is a **throughput machine**: thousands of simple cores
that finish one item slowly but a million items quickly, by running them
in parallel.

The trade is deliberate. A GPU spends its transistors on **arithmetic
units** instead of caches and control logic, and it hides memory latency
not with big caches but by **oversubscription**: keep so many threads in
flight that whenever some are waiting on memory, others are ready to run.

The programming model is **SIMT** - Single Instruction, Multiple Threads.
You write **one** function (a *kernel*) describing what *one* thread does;
the hardware runs it across thousands of threads, each on its own slice of
the data. Threads execute in lockstep groups (a **warp** of 32 on NVIDIA,
a **wavefront** on AMD), so the code you write once is applied in parallel.

```cpp
// The CPU way: one thread walks the whole array, one element at a time.
for (int i = 0; i < n; i++)
    c[i] = a[i] + b[i];

// The GPU way: launch n threads; each does ONE element. All at once.
// (kernel body) int i = global_thread_index();  c[i] = a[i] + b[i];
```

When does the GPU win? When the work is **data-parallel** (same
operation over many elements), **arithmetically heavy** relative to the
data moved, and big enough to amortize the cost of shipping data across
the PCIe bus. A tiny array is faster on the CPU - you would spend more
time copying than computing.

```mermaid
graph TD
    CPU["CPU few strong cores"] --> LAT["Low latency per task"]
    GPU["GPU thousands of cores"] --> THR["High throughput many tasks"]
    THR --> SIMT["SIMT one kernel many threads"]
    SIMT --> WARP["Threads run in warps"]
    THR --> DP["Best for data parallel work"]
```

The one thing to remember: describe the work for a single thread; let the
GPU replicate it thousands of times.
