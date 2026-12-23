# The GPU memory hierarchy

On a GPU, **getting data to the thousands of cores is usually the bottleneck**, not
the arithmetic. Mastering the **memory hierarchy** is most of GPU performance
tuning. From slow/large to fast/small:

- **Host (CPU) memory** — separate from the GPU. Data must be **copied over the
  PCIe/NVLink bus** to the device and back. This transfer is **slow** and a common
  bottleneck — minimise it; keep data resident on the GPU across kernels.
- **Global memory** — the GPU's main DRAM (gigabytes). Accessible by all threads,
  but **high latency** (hundreds of cycles). Most data lives here.
- **Shared memory** — a small (~tens of KB), **fast**, on-chip scratchpad **shared
  by a block's threads**. ~100× faster than global. The key tool: load a tile of
  data from global into shared **once**, then let the block reuse it many times.
- **Registers** — per-thread, fastest, very limited. Hold a thread's locals.
- **Constant / texture memory** — small cached read-only spaces for special access
  patterns.

Two performance ideas dominate:

- **Coalesced access** — when the 32 threads of a warp read **consecutive** memory
  addresses, the hardware combines them into **one** wide transaction. **Coalesced
  vs scattered access can be 10×+ different.** Lay out data and indexing so
  neighbouring threads touch neighbouring memory (the canonical
  `idx = blockIdx*blockDim + threadIdx` mapping does exactly this).
- **Use shared memory to cut global traffic** — algorithms like tiled matrix
  multiply load a block-sized **tile** into shared memory, so each value fetched
  from slow global memory is reused by many threads instead of re-fetched.

The discipline is the opposite of CPU code, where memory is mostly transparent
(caches "just work"). On a GPU you **explicitly stage data** through the hierarchy:
copy host→global as little as possible, stage hot data global→shared, keep
per-thread work in registers, and **coalesce** every global access. Get the memory
right and the thousands of cores stay fed; get it wrong and they starve, idling
while waiting on global memory — which is why GPU optimisation is, more than
anything, a **memory-movement** problem.
