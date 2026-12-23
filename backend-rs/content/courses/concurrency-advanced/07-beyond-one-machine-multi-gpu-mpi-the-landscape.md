# Beyond one machine: multi-GPU, MPI & the landscape

The biggest workloads — training large models, climate simulation, scientific
computing — outgrow a single core, a single GPU, even a single machine. Scaling out
combines every level of parallelism you've learned.

**The levels of parallelism, composed:**

- **Instruction-level / SIMD** — within a core (vector units; numpy/`std::simd`).
- **Multi-core threads** — within a CPU (`std::thread`, OpenMP, TBB).
- **Many-core SIMT** — within a GPU (CUDA).
- **Multi-GPU** — several GPUs in one node, connected by fast **NVLink**; split the
  work and exchange results (e.g. **NCCL** for GPU-to-GPU all-reduce).
- **Distributed (multi-node)** — many machines over a network (Distributed Systems
  track), coordinated by **MPI**.

**MPI (Message Passing Interface)** is the backbone of HPC clusters. There's **no
shared memory** across nodes, so processes coordinate purely by **passing messages**
— with **collective operations** that are themselves parallel algorithms:
**broadcast**, **scatter/gather**, and **all-reduce** (combine values from all
processes and give everyone the result — the operation at the heart of distributed
training).

**Portable / higher-level models** so you don't hand-write everything:

- **OpenMP** — `#pragma omp parallel for` to parallelise CPU loops with one line.
- **SYCL / OpenCL / Kokkos** — vendor-portable parallelism (not just NVIDIA).
- **Frameworks** — **PyTorch/TensorFlow** with **data parallelism** (replicate the
  model, split the batch, all-reduce gradients) and **model/tensor/pipeline
  parallelism** (split a model too big for one GPU) hide MPI/NCCL behind simple
  APIs. This is how large models are trained on thousands of GPUs.

The unifying view of this whole track: parallelism is a **hierarchy you compose** —
vectorize within a core, thread across cores, SIMT across a GPU, message-pass
across nodes — and at **every** level the same questions recur: **expose
independent work**, **minimise the serial part and communication** (Amdahl's hidden
tax), **move data as little as possible**, and **synchronise correctly**. Master
those principles and you can reason about performance from a single `for` loop up to
a thousand-GPU cluster.
