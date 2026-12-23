# The execution model - threads, blocks, grids

GPU work is organized as a **hierarchy**. You launch a **grid** of
**blocks**, and each block contains many **threads**. (OpenCL calls the
same three levels an **NDRange** of **work-groups** of **work-items**.)
The names differ; the structure is identical.

- A **thread** (work-item) is one instance of your kernel - it computes
  its own index and works on its own data.
- A **block** (work-group) is a group of threads that run on the same
  compute unit, can **cooperate** through fast shared memory, and can
  **synchronize** with a barrier.
- A **grid** (NDRange) is all the blocks for one kernel launch.

Each thread finds its unique global index from its coordinates. In CUDA:

```cpp
// 1D launch: which element am I responsible for?
int i = blockIdx.x * blockDim.x + threadIdx.x;
//      (which block)  (block size)  (which thread in block)
```

Because the total thread count is a multiple of the block size, it is
usually **larger than the data**. Every kernel therefore starts with a
**bounds check** so the extra threads do nothing:

```cpp
__global__ void add(const float* a, const float* b, float* c, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n)              // guard: the last block may overhang
        c[i] = a[i] + b[i];
}
```

You choose the block size (commonly 128 or 256 threads) and compute the
grid size to cover the data: `blocks = (n + threads - 1) / threads`
(ceiling division). Blocks are scheduled independently and in any order -
so **blocks cannot depend on each other**, which is exactly what lets the
GPU scale from a small chip to a huge one with no code change.

Threads within a block run in **warps** of 32. Keeping the block size a
multiple of 32 avoids wasting lanes.

```mermaid
graph TD
    GRID["Grid all blocks"] --> B0["Block 0"]
    GRID --> B1["Block 1"]
    GRID --> BN["Block N"]
    B0 --> T0["Thread 0"]
    B0 --> T1["Thread 1"]
    B0 --> TM["Thread M"]
    B0 --> SM["Shared memory and barrier"]
```

Remember the shape: grid of blocks of threads. Threads in a block
cooperate; blocks are independent.
