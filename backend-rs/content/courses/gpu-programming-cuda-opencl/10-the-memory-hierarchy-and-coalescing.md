# The memory hierarchy and coalescing

Getting a kernel *correct* is easy; getting it *fast* is almost always
about **memory**. The GPU has a hierarchy, fastest and smallest first:

- **Registers** - per-thread, fastest. Your local variables live here.
- **Shared memory** (OpenCL: **local memory**) - per-block, on-chip, ~100x
  faster than global. Threads in a block use it to cooperate and to cache
  data they will reuse. A few tens of KB per block.
- **Global memory** - the big GPU DRAM (gigabytes), visible to all
  threads, but hundreds of cycles of latency. Every `cudaMemcpy` lands
  here.
- **Constant / texture memory** - small, cached, read-only paths for data
  all threads read.

The single most important global-memory rule is **coalescing**: when the
32 threads of a warp access global memory, the hardware combines their
requests into as few wide transactions as possible - *if* the addresses
are contiguous. Adjacent threads should touch adjacent addresses.

```cpp
int i = blockIdx.x * blockDim.x + threadIdx.x;

c[i] = a[i];            // COALESCED: thread i reads element i (contiguous)

c[i] = a[i * stride];   // STRIDED: threads jump apart -> many transactions,
                        // a fraction of the bandwidth
```

A strided or random access pattern can be 10x slower than a coalesced one
running the exact same arithmetic - the compute is idle, starved for data.

**Shared memory** is the programmable lever. Declared with `__shared__`
(CUDA) or `__local` (OpenCL), it lets a block load a chunk of global data
**once**, cooperatively, then reuse it many times from on-chip memory. Its
use requires a barrier - `__syncthreads()` (CUDA) / `barrier(...)`
(OpenCL) - so every thread finishes loading before any thread reads what
its neighbors loaded. The next lesson puts this to work.

```mermaid
graph TD
    REG["Registers per thread fastest"] --> SH["Shared memory per block"]
    SH --> GL["Global memory all threads slow"]
    GL --> CO["Coalesced access is key"]
    GL --> CN["Constant memory read only cached"]
```

Remember: registers and shared memory are fast and small; global is large
and slow. Speed comes from touching global memory contiguously and reusing
data in shared memory.
