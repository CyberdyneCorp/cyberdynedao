# Interconnect & wire delay

For decades, transistors got faster every generation - but **wires did not**. In
modern chips, interconnect delay often dominates, and a big part of physical
design is fighting it.

## Wires are distributed RC

A wire has resistance per unit length and capacitance to its neighbors and to the
substrate. A wire of length $L$ has $R \propto L$ and $C \propto L$, so its
intrinsic delay grows as

$$t_{wire} \propto R C \propto L^2.$$

That **quadratic** in length is the problem: double the wire, quadruple the
delay. Slide a per-length factor and watch wire delay blow up with length:

```plot
{"title": "Wire delay grows with the square of length (slide RC per length)", "xLabel": "wire length (mm)", "yLabel": "wire delay (ps)", "xRange": [0, 5], "yRange": [0, 200], "grid": true, "controls": [{"name": "rc", "range": [2, 12], "value": 6, "label": "RC per mm^2 factor"}], "functions": [{"expr": "rc*x*x", "label": "t_wire ~ L^2"}]}
```

## Repeaters break the quadratic

Insert **buffers (repeaters)** along a long wire to chop it into shorter
segments. With $k$ equal segments the delay becomes roughly linear in $L$ instead
of quadratic (each segment is $L/k$, and there are $k$ of them):

$$t \approx k\left(t_{buf} + r c (L/k)^2\right),$$

which you minimize by choosing the optimal number and size of repeaters. Long
buses, clock lines, and reset nets are full of inserted repeaters.

## Scaling makes it worse

As features shrink, wires get thinner and closer, so resistance per length
**rises** and coupling capacitance grows - while gate delays fall. The crossover
is why interconnect, not the transistor, sets the pace on advanced nodes, and why
chips use **many metal layers** (thick, low-resistance layers up top for global
routing and the power grid; thin dense layers below for local connections).

```mermaid
flowchart LR
  SRC["driver"] --> W1["wire seg"] --> B1["repeater"] --> W2["wire seg"] --> B2["repeater"] --> SINK["load"]
```

```systemverilog
// You don't write repeaters in RTL - the tool inserts them. But you can
// pipeline a long on-chip link to hide its latency:
module link (input logic clk, input logic [7:0] d, output logic [7:0] q);
  logic [7:0] hop1, hop2;
  always_ff @(posedge clk) begin
    hop1 <= d; hop2 <= hop1; q <= hop2;  // 3-cycle pipelined wire
  end
endmodule
```

```python
def wire_delay(length_mm: float, rc_per_mm2: float = 6.0) -> float:
    return rc_per_mm2 * length_mm**2  # unbuffered: quadratic in length
```

> **Practical insight:** "it met timing in synthesis but fails after place and
> route" almost always means **wire delay** the early estimate missed. Floorplan
> to keep communicating blocks close, and let the tool insert repeaters.

**Next:** building arithmetic - adders and multipliers.
