# Delay & timing: RC model, logical effort & setup/hold

Speed is the currency of VLSI. To make a chip fast you must understand what makes
a gate slow.

## The RC delay model

A gate's output drives a capacitance through an on-resistance. To first order the
propagation delay is

$$t_{pd} \approx 0.69\,R\,C,$$

where $R$ is the driving transistor's on-resistance and $C$ is the load it must
charge (the next gates' gates plus wire). Bigger load = slower; stronger
(wider) driver = smaller $R$ = faster, but a wider driver is itself a bigger load
for whatever drives *it*. That tension is the heart of sizing.

Slide the load capacitance and watch delay grow linearly:

```plot
{"title": "Gate delay vs load capacitance (t = 0.69 R C, slide R)", "xLabel": "load capacitance C (fF)", "yLabel": "delay (ps)", "xRange": [0, 100], "yRange": [0, 200], "grid": true, "controls": [{"name": "R", "range": [1, 4], "value": 2, "label": "driver on-resistance (kohm)"}], "functions": [{"expr": "0.69*R*x", "label": "t_pd"}]}
```

## Logical effort

**Logical effort** is a clean way to reason about sizing and the number of
stages. The delay of a stage is

$$d = g\,h + p,$$

where $g$ is the **logical effort** (how much harder a gate is to drive than an
inverter: INV=1, NAND2=4/3, NOR2=5/3), $h$ is the **electrical effort**
(fanout = $C_{out}/C_{in}$), and $p$ is the parasitic delay. For a path, delay is
minimized when **each stage carries equal effort** $\hat{f} = (G H)^{1/N}$, and
the best number of stages makes $\hat{f} \approx 4$ (the famous "fanout-of-4").

## The critical path

A chip's clock is limited by its **slowest** combinational path between
registers - the **critical path**. You speed up a design by finding that path and
shortening it (resizing gates, restructuring logic, pipelining). Everything else
has slack.

## Setup and hold

A flip-flop needs the data **stable** around the clock edge:

- **Setup time** $t_{su}$ - data must arrive *before* the edge. Violated by a
  path that is **too slow** -> raise the clock period or speed up logic.
- **Hold time** $t_h$ - data must stay *after* the edge. Violated by a path that
  is **too fast** (a short path) -> add delay. Hold violations do **not** go away
  by slowing the clock, which makes them nasty.

$$T \ge t_{cq} + t_{logic} + t_{su}, \qquad t_{cq} + t_{logic,min} \ge t_h.$$

```systemverilog
// A two-stage pipeline shortens the critical path between flops.
module pipe (input logic clk, input logic [7:0] a, b,
             output logic [8:0] s);
  logic [7:0] ar, br;
  always_ff @(posedge clk) begin
    ar <= a; br <= b;       // stage 1
    s  <= ar + br;          // stage 2 (shorter combinational path)
  end
endmodule
```

```python
def stage_delay(g: float, h: float, p: float) -> float:
    return g * h + p  # logical-effort stage delay d = g*h + p
```

**Next:** the energy side of the ledger - power.
