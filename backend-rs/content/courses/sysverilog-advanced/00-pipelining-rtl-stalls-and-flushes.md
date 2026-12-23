# Pipelining RTL: stalls and flushes

Pipelining overlaps work: while one stage computes, the next operates on the
previous result. In RTL each stage boundary is a **pipeline register**, and the
control logic can **stall** (freeze) or **flush** (bubble) it.

## The pipeline register

```systemverilog
module pipe_reg #(parameter int W = 32) (
    input  logic         clk, rst_n,
    input  logic         stall,   // hold current value
    input  logic         flush,   // inject a zero/NOP bubble
    input  logic [W-1:0] d,
    output logic [W-1:0] q
);
  always_ff @(posedge clk or negedge rst_n) begin
    if      (!rst_n) q <= '0;
    else if (flush)  q <= '0;
    else if (!stall) q <= d;      // if stalled, q keeps its value
  end
endmodule
```

## A 2-stage multiply-accumulate

Stage 1 multiplies, stage 2 adds. The pipeline register between them lets a new
multiply start every cycle:

```systemverilog
module mac2 #(parameter int W = 16) (
    input  logic                clk, rst_n,
    input  logic [W-1:0]        a, b,
    output logic [2*W:0]        acc
);
  logic [2*W-1:0] prod_q;
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) begin prod_q <= '0; acc <= '0; end
    else begin
      prod_q <= a * b;            // stage 1: multiply, register the product
      acc    <= acc + prod_q;     // stage 2: accumulate the registered product
    end
  end
endmodule
```

## Throughput vs latency

Pipelining does not cut a single result's latency -- it raises **throughput** to
one result per cycle once the pipe is full. With N items and k stages it takes
`N + k - 1` cycles, approaching a `k`x speedup:

```plot
{"title": "Pipeline speedup vs item count (slide stage count k)", "xLabel": "items N", "yLabel": "speedup", "xRange": [1, 100], "yRange": [0, 9], "grid": true, "controls": [{"name": "k", "range": [2, 8], "value": 4, "label": "stages k"}], "functions": [{"expr": "x*k/(x + k - 1)", "label": "speedup"}, {"expr": "k", "label": "limit = k", "color": "#94a3b8"}]}
```

```mermaid
flowchart LR
  IN["a, b"] --> S1["stage 1: multiply"]
  S1 --> PR["pipe reg"]
  PR --> S2["stage 2: accumulate"]
  S2 --> OUT["acc"]
```

**Next:** write each block once -- parameterization and generate.
