# RTL for FPGA: combinational vs sequential logic

Synthesizable RTL is a **restricted, disciplined** subset of the HDL. The single
most important idea: every signal is either **combinational** (a function of its
inputs *right now*, mapped to LUTs) or **sequential** (held in a flip-flop,
updated on a clock edge).

## The two block styles

| Style | SystemVerilog | Maps to | Assignment |
|-------|---------------|---------|------------|
| **Combinational** | `always_comb` | LUTs (no memory) | blocking `=` |
| **Sequential** | `always_ff @(posedge clk)` | flip-flops | non-blocking `<=` |

The golden rules that keep synthesis predictable:

- Use **non-blocking** `<=` in clocked blocks, **blocking** `=` in combinational
  ones.
- A combinational block must assign its output for **every** input case, or you
  accidentally infer a **latch** (a memory element you did not want).
- Drive each signal from **one** block only.

## Inferring logic vs. instantiating it

You *describe* what you want and the tool **infers** the hardware: write `a + b`
and it infers an adder; write a clocked register and it infers flip-flops; write
the right memory pattern (next lesson) and it infers block RAM. You only manually
instantiate the special primitives the tool cannot infer.

```mermaid
flowchart LR
  IN["inputs"] --> COMB["combinational logic (LUTs)"]
  COMB --> FF["flip-flops (clocked)"]
  CLK["clk"] --> FF
  FF --> OUT["registered outputs"]
  FF --> COMB
```

## A worked register: the synchronous counter

```systemverilog
module counter #(parameter int W = 8) (
    input  logic         clk,
    input  logic         rst,   // synchronous reset
    input  logic         en,
    output logic [W-1:0] q
);
  always_ff @(posedge clk) begin
    if (rst)      q <= '0;
    else if (en)  q <= q + 1'b1;   // non-blocking in a clocked block
  end
endmodule
```

```python
# Cycle-accurate model of the same counter (state lives between cycles).
W = 8
q = 0
trace = []
en, rst = 1, 0
for _ in range(20):
    if rst:
        q = 0
    elif en:
        q = (q + 1) % (2 ** W)   # wraps like the hardware register
    trace.append(q)
print(trace)
```

## Why coding style is timing

The amount of combinational logic *between* two flip-flops sets the longest path,
which sets the maximum clock speed. A rough model: if you chain $n$ logic levels
each with delay $d$ plus routing, the path delay is

$$t_{path} \approx n\,d + t_{route}, \qquad F_{max} \approx \frac{1}{t_{path}}.$$

```plot
{"title": "More logic levels between registers lowers Fmax (slide gate delay)", "xLabel": "logic levels between flip-flops n", "yLabel": "Fmax (MHz)", "xRange": [1, 20], "yRange": [0, 600], "grid": true, "controls": [{"name": "d", "range": [0.3, 2], "value": 0.8, "label": "per-level delay d (ns)"}], "functions": [{"expr": "1000/(d*x + 1.5)", "label": "Fmax = 1000/(n*d + route)"}]}
```

Slide the gate delay: deep combinational logic between registers is exactly why
you **pipeline** (Intermediate course) to push the clock higher.

**Real use:** this discipline - combinational vs sequential, no accidental
latches, one driver per net - is what separates RTL that simulates from RTL that
actually builds and hits timing in a shipping product.

**Next:** the dedicated hardware blocks baked into the silicon.
