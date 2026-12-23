# Writing a CUDA kernel

Let's put the model and memory hierarchy together into actual CUDA C++. The
canonical first kernel is **vector addition** — `c[i] = a[i] + b[i]` for a million
elements:

```cuda
// __global__ marks a kernel: runs on the GPU, called from the CPU.
__global__ void vectorAdd(const float* a, const float* b, float* c, int n) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;   // this thread's element
    if (idx < n)                                        // boundary check
        c[idx] = a[idx] + b[idx];                       // each thread: one add
}
```

The **host (CPU) code** orchestrates the work — allocate, copy, launch, copy back:

```cpp
int n = 1 << 20;                       // ~1M elements
float *dA, *dB, *dC;
cudaMalloc(&dA, n*sizeof(float));      // allocate on the GPU
// ... allocate dB, dC ...
cudaMemcpy(dA, hA, bytes, cudaMemcpyHostToDevice);   // copy input up
cudaMemcpy(dB, hB, bytes, cudaMemcpyHostToDevice);

int threads = 256;
int blocks  = (n + threads - 1) / threads;            // ceil: cover all n
vectorAdd<<<blocks, threads>>>(dA, dB, dC, n);        // LAUNCH the grid
cudaDeviceSynchronize();                              // wait for the GPU

cudaMemcpy(hC, dC, bytes, cudaMemcpyDeviceToHost);    // copy result down
cudaFree(dA); /* ... */                               // free device memory
```

The **lifecycle** every CUDA program follows:

```
1. Allocate device memory (cudaMalloc)
2. Copy inputs  host -> device (cudaMemcpy)
3. Launch the kernel <<<blocks, threads>>>   (asynchronous!)
4. Synchronize and copy results device -> host
5. Free device memory
```

Key realities:

- **Kernel launches are asynchronous** — the CPU continues immediately; you
  **synchronize** before using results.
- **The copies often dominate** — for a simple add, moving data over the bus costs
  more than the arithmetic, so GPUs win when you do **lots of compute per byte
  transferred** and **keep data on the device** across many kernels.
- **Modern CUDA** eases the boilerplate: **unified memory** (`cudaMallocManaged`)
  auto-migrates data, and libraries (**cuBLAS, cuDNN, Thrust, CUB**) provide tuned
  kernels so you rarely hand-write reductions or matmuls.

Higher up, frameworks like **PyTorch/TensorFlow** generate and launch these kernels
for you — every `tensor.cuda()` and GPU matmul is this machinery underneath.
Understanding the kernel + copy + launch model is what lets you reason about *why*
GPU code is fast or slow.
