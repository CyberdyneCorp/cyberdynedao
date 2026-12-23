# Hardware acceleration: parallelism, dataflow & the roofline

An FPGA accelerates by building **exactly** the parallel datapath a problem
needs - no instruction fetch, no caches, hundreds of operations every cycle. The
art is matching the architecture to the algorithm.

## The three kinds of parallelism

- **Spatial / data parallelism** - replicate hardware to process many data
  elements at once (the unroll lever).
- **Pipeline parallelism** - deep pipelines keep every stage busy on a stream
  (one result per cycle once full).
- **Task / dataflow parallelism** - independent kernels run concurrently, passing
  data through FIFOs (AXI-Stream), so the whole graph runs at the rate of its
  slowest stage.

```mermaid
flowchart LR
  IN["stream in"] --> K1["kernel 1"] --> F1["FIFO"] --> K2["kernel 2"] --> F2["FIFO"] --> K3["kernel 3"] --> OUT["stream out"]
```

## Amdahl's law: the parallel ceiling

If a fraction $p$ of the work is parallelizable and you accelerate that part by
$s$, the overall speedup is bounded:

$$\text{Speedup} = \frac{1}{(1 - p) + \dfrac{p}{s}}.$$

The serial remainder $(1-p)$ caps everything - slide $p$:

```plot
{"title": "Amdahl's law: speedup vs accelerator speedup s (slide parallel fraction p)", "xLabel": "accelerator speedup s on the parallel part", "yLabel": "overall speedup", "xRange": [1, 100], "yRange": [0, 25], "grid": true, "controls": [{"name": "p", "range": [0.5, 0.99], "value": 0.9, "label": "parallelizable fraction p"}], "functions": [{"expr": "1/((1 - p) + p/x)", "label": "overall speedup"}]}
```

## The roofline: are you compute- or memory-bound?

Performance is capped by *either* peak compute *or* memory bandwidth times the
**operational intensity** $I$ (operations per byte moved):

$$\text{Perf} = \min\big(\text{Peak}_{compute},\; BW \times I\big).$$

Below the "ridge" intensity you are **memory-bound** (the slanted roof); above it
you are **compute-bound** (the flat roof). Slide bandwidth:

```plot
{"title": "Roofline: attainable performance vs operational intensity (slide bandwidth)", "xLabel": "operational intensity (ops/byte)", "yLabel": "performance (GOPS)", "xRange": [0.1, 40], "yRange": [0, 600], "grid": true, "controls": [{"name": "bw", "range": [5, 60], "value": 20, "label": "memory bandwidth (GB/s)"}], "functions": [{"expr": "min(500, bw*x)", "label": "min(peak compute, BW * I)"}]}
```

The takeaway: feeding data is usually the bottleneck. FPGAs win by keeping data
**on-chip** (BRAM, streaming) to raise operational intensity instead of thrashing
external memory.

```systemverilog
// A systolic MAC array tile: each cell multiplies and passes data on (dataflow).
always_ff @(posedge clk) begin
  acc  <= acc + a_in * b_in;   // local multiply-accumulate (a DSP slice)
  a_out <= a_in;  b_out <= b_in;  // stream operands to neighbours
end
```

```python
# Roofline: where does a kernel land for a given FPGA?
peak_gops, bw = 500.0, 20.0      # 500 GOPS compute, 20 GB/s memory
for I in (0.5, 2, 8, 25):        # ops per byte
    perf = min(peak_gops, bw * I)
    bound = "memory" if bw * I < peak_gops else "compute"
    print(f"intensity {I:5.1f} ops/byte -> {perf:6.1f} GOPS ({bound}-bound)")
```

**Real use:** FPGA ML accelerators (Microsoft Brainwave, Xilinx DPU) are systolic
DSP arrays sized to stay compute-bound; SDR and radar use streaming dataflow to
hit deterministic, low latency a GPU cannot match.

**Next:** changing the hardware while it runs - partial reconfiguration and
reliability.
