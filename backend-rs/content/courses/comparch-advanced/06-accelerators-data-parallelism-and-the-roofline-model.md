# Accelerators, data parallelism, and the roofline model

When one program does the **same operation on huge amounts of data**, a general
CPU is wasteful. **Data-parallel accelerators** do that work massively in
parallel -- and they power modern graphics and machine learning.

## SIMD: one instruction, many data

**SIMD** (Single Instruction, Multiple Data) lanes apply one operation to a vector
of elements at once -- CPU extensions like **SSE/AVX** (x86) and **NEON/SVE**
(ARM). One `add` processes 8 or 16 numbers per instruction.

## GPUs

A **GPU** takes this to thousands of lightweight threads running in lockstep
(**SIMT**). It trades single-thread latency for enormous **throughput** and memory
bandwidth -- ideal for graphics, simulations, and the dense linear algebra at the
heart of deep learning.

## Systolic arrays and ML hardware

A **systolic array** is a grid of tiny multiply-accumulate cells that pump data
through rhythmically -- perfect for **matrix multiply**, the dominant operation in
neural networks. Google's **TPU**, the **matrix/tensor cores** in modern GPUs, and
many ML accelerators are built around this idea.

```mermaid
flowchart LR
  A["matrix A rows"] --> PE["grid of multiply-accumulate cells"]
  B["matrix B cols"] --> PE
  PE --> C["result matrix C streams out"]
```

## The roofline model

How fast can a kernel actually go on a given machine? The **roofline model**
plots attainable performance (FLOP/s) against **arithmetic intensity** (FLOPs per
byte of memory traffic):

$$\text{attainable} = \min(\text{peak compute},\; \text{intensity} \times \text{peak bandwidth}).$$

Low-intensity kernels are **memory-bound** (on the sloped "roof"); high-intensity
ones are **compute-bound** (on the flat roof). The corner is the **ridge point**.
Slide the memory bandwidth and watch the sloped roof tilt:

```plot
{"title": "Roofline: attainable GFLOP/s vs arithmetic intensity (slide BW)", "xLabel": "arithmetic intensity (FLOP/byte)", "yLabel": "attainable GFLOP/s", "xRange": [0, 20], "yRange": [0, 1100], "grid": true, "controls": [{"name": "bw", "range": [50, 300], "value": 100, "label": "memory bandwidth (GB/s)"}], "functions": [{"expr": "min(1000, x*bw)", "label": "roofline (min of compute, BW*intensity)"}, {"expr": "1000", "label": "peak compute roof", "color": "#94a3b8"}]}
```

```c
/* SAXPY: y = a*x + y -- low arithmetic intensity (2 FLOP per ~12 bytes),
   so it is memory-bound and sits on the sloped roof. */
for (int i = 0; i < N; i++) y[i] = a * x[i] + y[i];
```

```python
# Roofline: which regime is a kernel in?
def attainable(intensity, peak_flops, bw):
    return min(peak_flops, intensity * bw)
ridge = 1000 / 100        # peak/BW = ridge-point intensity = 10 FLOP/byte
print("ridge point:", ridge, "FLOP/byte")
print(attainable(2, 1000, 100), attainable(20, 1000, 100))  # 200 (mem), 1000 (compute)
```

> **Practical insight:** the roofline tells you *what to fix*. A memory-bound
> kernel won't get faster from a beefier ALU -- you must raise arithmetic
> intensity (blocking/tiling, fusing ops, reusing data in cache) or buy more
> bandwidth.

**Next:** packing it all onto one chip -- the SoC.
