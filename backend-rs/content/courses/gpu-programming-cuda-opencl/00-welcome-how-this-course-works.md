# GPU Programming with CUDA and OpenCL

A modern GPU runs thousands of threads at once. Used well, it turns
hours of computation into seconds - which is why GPUs power deep
learning, scientific simulation, graphics, and finance. This course
teaches you to write that code, in both of the dominant APIs.

If you can read basic C, you can follow along. The approach is **small
and concrete**: every lesson explains one idea directly, shows it in a
short kernel you could compile, and draws the idea as a diagram. After
each lesson there is a short quiz; at the end, a final quiz covers the
whole course.

What you will build understanding for, in order:

1. **Why GPUs** - throughput vs latency, and the SIMT model
2. **The execution model** - threads, blocks/work-groups, grids, warps
3. **A first CUDA kernel** - vector add, launch config, host/device memory
4. **A first OpenCL kernel** - the same program, portable across vendors
5. **The memory hierarchy** - global, shared, registers, and coalescing
6. **Tiled matrix multiply** - the classic shared-memory optimization
7. **Optimization and pitfalls** - occupancy, divergence, transfers
8. **CUDA vs OpenCL** - how to choose

**CUDA** (NVIDIA) and **OpenCL** (open, cross-vendor) share the same
mental model; once you know one, the other is mostly new spelling. To
run CUDA you need an NVIDIA GPU + the CUDA Toolkit (`nvcc`); OpenCL runs
on NVIDIA, AMD, Intel GPUs and CPUs. Every example here is small enough
to reason about without hardware.
