# Optimization and common pitfalls

Once a kernel is correct, a handful of ideas explain most of the
performance - and most of the mistakes.

**Occupancy.** The GPU hides latency by having many warps resident. If
each thread uses too many registers, or a block asks for too much shared
memory, fewer blocks fit per compute unit and there is less work to hide
stalls. Aim for enough occupancy that memory latency is covered - but not
blindly; past a point more occupancy stops helping.

**Warp divergence.** All 32 threads of a warp share one instruction
pointer. When threads in a warp take **different branches** of an
`if`/`else`, the warp executes *both* paths, masking off the threads that
should not run each - so a divergent branch can halve throughput.

```cpp
// Divergent: neighbors in a warp take different paths -> both run.
if (threadIdx.x % 2 == 0) doA(); else doB();

// Better: make whole warps agree. Branch on (threadIdx.x / 32) so a warp
// takes one path together.
```

**Host-device transfers.** Copying across PCIe is slow and often the real
bottleneck. Move data up **once**, do as much work as possible on the GPU,
and bring back only results. A kernel that is faster than the CPU can
still lose overall if you copy the data both ways every call.

**Other levers.** Use enough parallelism to fill the GPU (small problems
just aren't worth it); prefer coalesced access (previous lessons); avoid
`float`-to-`double` if single precision suffices (double is much slower on
most GPUs); and always **check errors and measure** - never guess. Profile
with Nsight (CUDA) or your vendor's OpenCL profiler before optimizing.

```mermaid
graph TD
    OCC["Occupancy enough resident warps"] --> HIDE["Hides memory latency"]
    DIV["Warp divergence both paths run"] --> SLOW["Halves throughput"]
    XFER["PCIe transfers are costly"] --> ONCE["Copy up once compute much"]
    MEAS["Profile before optimizing"] --> WIN["Fix the real bottleneck"]
```

The habit that matters most: **measure first**. The bottleneck is usually
memory or transfers, rarely the arithmetic you were tempted to tune.
