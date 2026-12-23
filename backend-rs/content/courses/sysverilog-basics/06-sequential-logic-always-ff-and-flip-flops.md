# Sequential logic: always_ff and flip-flops

Combinational logic forgets instantly. To *remember*, you need **state**, and
state lives in **flip-flops** that update on a clock edge. `always_ff` is how you
describe them.

## The D flip-flop

```systemverilog
// One D flip-flop with an asynchronous active-low reset.
module dff (
    input  logic clk, rst_n,
    input  logic d,
    output logic q
);
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) q <= 1'b0;   // reset wins
    else        q <= d;      // otherwise capture d on the rising edge
  end
endmodule
```

Two rules make this synthesizable and correct:

- Use **non-blocking** assignment `<=` in `always_ff` (all flops sample their
  inputs, then update together -- matching real hardware).
- The sensitivity list is the **clock and reset only**. Data does not appear; the
  flop only looks at `d` at the clock edge.

## A counter is a flop plus an adder

```systemverilog
module counter #(parameter int W = 4) (
    input  logic         clk, rst_n, en,
    output logic [W-1:0] count
);
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n)   count <= '0;
    else if (en)  count <= count + 1'b1;   // wraps at 2^W automatically
  end
endmodule
```

A `W`-bit counter counts `0..2^W-1` then wraps -- a sawtooth in time:

```plot
{"title": "A 3-bit counter wraps every 8 clocks (modulo arithmetic)", "xLabel": "clock tick", "yLabel": "count value", "xRange": [0, 24], "yRange": [0, 8], "grid": true, "functions": [{"expr": "mod(floor(x), 8)", "label": "count = tick mod 8"}]}
```

## Clocked timing

```mermaid
flowchart LR
  D["d (data)"] --> FF["D flip-flop"]
  CLK["clk (edge)"] --> FF
  FF --> Q["q (held until next edge)"]
```

> **Blocking vs non-blocking:** use `=` in `always_comb`, `<=` in `always_ff`.
> Mixing them is the single most common source of simulation-vs-synthesis bugs.

**Next:** put state to work -- finite-state machines (Intermediate course).
