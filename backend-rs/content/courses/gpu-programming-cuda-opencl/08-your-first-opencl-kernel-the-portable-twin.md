# Your first OpenCL kernel - the portable twin

OpenCL runs the same vector add on NVIDIA, AMD, Intel - GPUs and CPUs
alike. The kernel is nearly identical to CUDA; the host code is more
verbose because OpenCL discovers the hardware at runtime instead of
compiling for one vendor.

The **kernel** (a string, compiled at runtime) - compare it to the CUDA
version:

```c
__kernel void vecAdd(__global const float* a,
                     __global const float* b,
                     __global float* c, int n) {
    int i = get_global_id(0);        // CUDA: blockIdx*blockDim + threadIdx
    if (i < n)
        c[i] = a[i] + b[i];
}
```

`__kernel` is CUDA's `__global__`; `__global` marks pointers into global
memory; `get_global_id(0)` is the flattened global index - OpenCL does the
`block * size + thread` arithmetic for you.

The **host** side follows a fixed setup ritual, done once:

```c
// 1. pick a platform + device, make a context and a command queue
clGetPlatformIDs(1, &platform, NULL);
clGetDeviceIDs(platform, CL_DEVICE_TYPE_GPU, 1, &device, NULL);
cl_context ctx = clCreateContext(NULL, 1, &device, NULL, NULL, NULL);
cl_command_queue q = clCreateCommandQueue(ctx, device, 0, NULL);

// 2. build the program from the kernel source string
cl_program prog = clCreateProgramWithSource(ctx, 1, &src, NULL, NULL);
clBuildProgram(prog, 1, &device, NULL, NULL, NULL);
cl_kernel k = clCreateKernel(prog, "vecAdd", NULL);

// 3. buffers (device memory) + copy inputs
cl_mem dA = clCreateBuffer(ctx, CL_MEM_READ_ONLY, bytes, NULL, NULL);
clEnqueueWriteBuffer(q, dA, CL_TRUE, 0, bytes, a, 0, NULL, NULL);
// ... dB likewise, dC as CL_MEM_WRITE_ONLY ...

// 4. set args, then enqueue with a global (and optional local) size
clSetKernelArg(k, 0, sizeof(cl_mem), &dA);  // ... args 1..3 ...
size_t global = ((n + 255) / 256) * 256, local = 256;
clEnqueueNDRangeKernel(q, k, 1, NULL, &global, &local, 0, NULL, NULL);

// 5. read the result back
clEnqueueReadBuffer(q, dC, CL_TRUE, 0, bytes, c, 0, NULL, NULL);
```

The mapping to CUDA is direct: **context** ~ the device session,
**command queue** ~ the CUDA stream, **buffer** ~ `cudaMalloc`,
**EnqueueWriteBuffer/ReadBuffer** ~ `cudaMemcpy`, **EnqueueNDRangeKernel** ~
the `<<<...>>>` launch. Note OpenCL takes the **global size** (total
work-items) and **local size** (work-group size), where CUDA takes the
block count and block size - same information, expressed differently.

The cost of portability: more boilerplate and runtime kernel compilation.
The payoff: one code base across every vendor.

```mermaid
graph TD
    P["Platform and device"] --> C["Context and command queue"]
    C --> PR["Build program from source"]
    PR --> KE["Create kernel"]
    KE --> BUF["Buffers write inputs"]
    BUF --> ND["Enqueue NDRange kernel"]
    ND --> RD["Read buffer result"]
```

Same kernel, same model - OpenCL just asks you to name the hardware at
runtime instead of at compile time.
