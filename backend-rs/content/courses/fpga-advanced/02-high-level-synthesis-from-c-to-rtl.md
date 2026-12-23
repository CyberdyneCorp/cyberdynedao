# High-level synthesis: from C to RTL

Writing every accelerator in RTL is slow. **High-level synthesis (HLS)** lets you
describe the *algorithm* in C/C++ and have the tool generate the RTL - schedule
operations into clock cycles, build the datapath and FSM, and infer the memories.
Tools: **Vitis HLS** (AMD), **Intel HLS**, and research flows.

## What HLS automates - and what you still steer

HLS handles scheduling and binding, but the **pragmas** you add decide the
performance. The two that matter most:

- **PIPELINE** - overlap loop iterations so a new one starts every **II**
  (initiation interval) cycles. `II=1` means one result per cycle.
- **UNROLL** - replicate the loop body $K$ times to run $K$ iterations in
  **parallel** (costs $K$x the hardware).

```mermaid
flowchart LR
  C["C/C++ algorithm + pragmas"] --> SCHED["HLS: schedule into cycles"]
  SCHED --> RTL["generated RTL (datapath + FSM)"]
  RTL --> SYN["normal synthesis / P&R"]
```

## Pipelining a loop: throughput vs II

For a loop of $N$ iterations, each doing work that takes $L$ cycles of latency,
pipelined at initiation interval $II$, the total cycles are about

$$\text{cycles} \approx (N - 1)\,II + L.$$

As $N$ grows, throughput is dominated by $II$ - so driving $II$ to 1 is the whole
game. Slide $II$:

```plot
{"title": "HLS loop cycles vs iterations for different II (slide II)", "xLabel": "loop iterations N", "yLabel": "total cycles", "xRange": [0, 1000], "yRange": [0, 5000], "grid": true, "controls": [{"name": "II", "range": [1, 8], "value": 1, "label": "initiation interval II"}], "functions": [{"expr": "(x - 1)*II + 20", "label": "cycles = (N-1)*II + latency"}]}
```

## Unrolling: parallelism for area

Unrolling by $K$ cuts the iteration count by $K$ but uses $K$ copies of the
datapath. Speedup vs hardware cost is the central HLS tradeoff:

```plot
{"title": "Unroll factor: speedup vs hardware cost (slide cost per copy)", "xLabel": "unroll factor K", "yLabel": "relative value", "xRange": [1, 16], "yRange": [0, 18], "grid": true, "controls": [{"name": "cost", "range": [0.3, 2], "value": 1, "label": "hardware cost per copy"}], "functions": [{"expr": "x", "label": "speedup ~ K", "color": "#16a34a"}, {"expr": "cost*x", "label": "hardware used", "color": "#dc2626"}]}
```

## The honest tradeoffs

HLS shrinks development time dramatically and is great for **dataflow** and
math-heavy kernels. But hand-written RTL still wins the last 20-30% of area/
performance and tight I/O timing, and HLS quality is *very* sensitive to how you
write the C (memory access patterns, fixed-point types, pragmas). It is a power
tool, not magic.

```python
# Compare a C-style scalar loop's cycles to a pipelined-II=1 estimate.
N, latency = 1024, 18
for II in (4, 2, 1):
    cycles = (N - 1) * II + latency
    print(f"II={II}: {cycles} cycles  ({N/cycles:.2f} results/cycle)")
```

**Real use:** HLS is how teams ship FPGA video codecs, genomics aligners, and ML
inference kernels in weeks instead of months; cloud FPGA accelerators (AWS F1)
are commonly authored in HLS.

**Next:** the principles behind why accelerators are fast - parallelism, dataflow,
the roofline.
