# Worked example - tiled matrix multiply

Matrix multiply is the canonical GPU optimization. A naive kernel is
correct but **memory-bound**: to compute one output element `C[row][col]`
it reads a full row of A and a full column of B from slow global memory,
and every thread re-reads the same rows and columns.

```cpp
// Naive: each thread reads 2*N values from GLOBAL memory. Bandwidth-starved.
__global__ void matmulNaive(const float* A, const float* B, float* C, int N) {
    int row = blockIdx.y * blockDim.y + threadIdx.y;
    int col = blockIdx.x * blockDim.x + threadIdx.x;
    if (row < N && col < N) {
        float sum = 0.0f;
        for (int k = 0; k < N; k++)
            sum += A[row * N + k] * B[k * N + col];
        C[row * N + col] = sum;
    }
}
```

**Tiling** fixes this. The block cooperatively loads a small square
**tile** of A and of B into shared memory, every thread reuses those tiles
for its partial sum, then the block advances to the next tile. Each value
is read from global memory **once per tile** instead of once per output
element - a reduction proportional to the tile width.

```cpp
#define T 16                          // 16x16 tile
__global__ void matmulTiled(const float* A, const float* B, float* C, int N) {
    __shared__ float sA[T][T];        // per-block scratchpad
    __shared__ float sB[T][T];

    int row = blockIdx.y * T + threadIdx.y;
    int col = blockIdx.x * T + threadIdx.x;
    float sum = 0.0f;

    for (int t = 0; t < N / T; t++) {          // slide across tiles
        sA[threadIdx.y][threadIdx.x] = A[row * N + (t * T + threadIdx.x)];
        sB[threadIdx.y][threadIdx.x] = B[(t * T + threadIdx.y) * N + col];
        __syncthreads();                        // tile fully loaded

        for (int k = 0; k < T; k++)             // reuse from FAST memory
            sum += sA[threadIdx.y][k] * sB[k][threadIdx.x];
        __syncthreads();                        // done before overwriting
    }
    C[row * N + col] = sum;
}
```

The two `__syncthreads()` are essential: the first ensures the tile is
fully loaded before anyone multiplies; the second ensures everyone is done
multiplying before the next iteration overwrites the tile. On real
hardware the tiled version is several times faster than the naive one -
same arithmetic, far less global-memory traffic.

```mermaid
graph TD
    GA["Global A and B slow"] --> LT["Load one tile to shared"]
    LT --> S1["Barrier tile ready"]
    S1 --> MUL["Multiply reuse from shared"]
    MUL --> S2["Barrier before next tile"]
    S2 --> LT
    MUL --> ACC["Accumulate partial sums"]
```

The pattern generalizes: load once into shared memory, synchronize, reuse
many times. It is how convolutions, reductions and stencils get fast too.
