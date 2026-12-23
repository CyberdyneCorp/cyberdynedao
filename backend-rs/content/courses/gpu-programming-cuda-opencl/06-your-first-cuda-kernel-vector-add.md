# Your first CUDA kernel - vector add

Here is the full "hello world" of GPU computing: add two vectors. It
shows the whole lifecycle - allocate device memory, copy input up, launch
the kernel, copy the result back, free.

```cpp
#include <cuda_runtime.h>

// The KERNEL: runs on the GPU. __global__ = callable from host, runs on device.
__global__ void vecAdd(const float* a, const float* b, float* c, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n)
        c[i] = a[i] + b[i];
}

int main() {
    int n = 1 << 20;                 // ~1M elements
    size_t bytes = n * sizeof(float);

    float *a, *b, *c;                // host pointers (assume filled)
    float *dA, *dB, *dC;             // device pointers

    cudaMalloc(&dA, bytes);          // 1. allocate on the GPU
    cudaMalloc(&dB, bytes);
    cudaMalloc(&dC, bytes);

    cudaMemcpy(dA, a, bytes, cudaMemcpyHostToDevice);   // 2. copy inputs up
    cudaMemcpy(dB, b, bytes, cudaMemcpyHostToDevice);

    int threads = 256;                          // 3. launch config
    int blocks  = (n + threads - 1) / threads;  //    ceil(n / threads)
    vecAdd<<<blocks, threads>>>(dA, dB, dC, n);  //   <<<grid, block>>>

    cudaMemcpy(c, dC, bytes, cudaMemcpyDeviceToHost);   // 4. copy result back

    cudaFree(dA); cudaFree(dB); cudaFree(dC);           // 5. free
}
```

The pieces that are new:

- **`__global__`** marks a kernel - launched from the CPU (host), executed
  on the GPU (device). `__device__` functions run on the GPU but are
  called only from other GPU code.
- **`cudaMalloc` / `cudaMemcpy` / `cudaFree`** manage a **separate address
  space**. Host and device memory are distinct; you move data explicitly.
  (Unified Memory can automate this, but explicit copies make the cost
  visible - and the transfer is often the bottleneck.)
- **`<<<blocks, threads>>>`** is the launch. The triple-angle-bracket
  syntax sets the grid and block dimensions.
- **Kernel launches are asynchronous.** Control returns to the CPU
  immediately; the copy-back (or `cudaDeviceSynchronize()`) waits for the
  GPU to finish.

Always check errors in real code (`cudaGetLastError()` after the launch,
and the return of each API call) - a bad launch fails silently otherwise.

```mermaid
graph LR
    H1["Host allocate and fill"] --> UP["cudaMemcpy to device"]
    UP --> K["Launch kernel grid of blocks"]
    K --> DOWN["cudaMemcpy back to host"]
    DOWN --> F["cudaFree device memory"]
```

That five-step dance - allocate, copy up, launch, copy back, free - is
every CUDA program in miniature.
