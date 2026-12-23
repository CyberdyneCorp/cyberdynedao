# Every CUDA thread computes WHICH data element it handles from its block and
# thread ids:  idx = blockIdx * blockDim + threadIdx.  A grid is launched with
# enough threads to cover the array, and a BOUNDARY CHECK guards the tail. We
# simulate the indexing the GPU does. Pure builtins.

n = 10              # array length to process
block_dim = 4       # threads per block
# Launch enough blocks to cover n (ceiling division).
num_blocks = (n + block_dim - 1) // block_dim
print("array length:", n, " blockDim:", block_dim, " gridDim:", num_blocks, "blocks")
print("threads launched:", num_blocks * block_dim, "(more than n -> need a bound check)")
print()

covered = []
for block_idx in range(num_blocks):
    for thread_idx in range(block_dim):
        idx = block_idx * block_dim + thread_idx       # the global index formula
        if idx < n:                                    # boundary check (the kernel's 'if')
            covered.append(idx)
            print("  block", block_idx, "thread", thread_idx, "-> element", idx)
        else:
            print("  block", block_idx, "thread", thread_idx, "-> idx", idx, "SKIP (>= n)")

print()
print("elements covered:", covered)
print("neighbouring threads -> neighbouring indices -> COALESCED global memory access.")
# This is the body of essentially every elementwise CUDA kernel (e.g. vectorAdd):
#   int idx = blockIdx.x * blockDim.x + threadIdx.x;
#   if (idx < n) c[idx] = a[idx] + b[idx];
