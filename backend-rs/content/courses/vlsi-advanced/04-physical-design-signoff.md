# Physical design & signoff

**Physical design** turns the synthesized gate netlist into a real, manufacturable
layout, then **signoff** proves it will work. This is where timing, power, and
geometry all become concrete.

## The physical-design flow

```mermaid
flowchart LR
  NETLIST["gate netlist"] --> FP["floorplan"]
  FP --> PLACE["placement"]
  PLACE --> CTS["clock-tree synthesis"]
  CTS --> ROUTE["routing"]
  ROUTE --> EXT["parasitic extraction"]
  EXT --> STA["static timing analysis"]
  STA --> SIGN["signoff (DRC/LVS, power, IR)"]
```

## Floorplanning

Decide where the big blocks, memory macros, and I/O pads go, and lay down the
**power grid**. A good floorplan keeps communicating blocks close (short wires =
less delay and power) and leaves room for routing. Floorplanning early mistakes
are the most expensive to fix.

## Clock-tree synthesis (CTS)

Build the balanced clock tree discussed in the clocking lesson, minimizing skew
and meeting the clock's edge-rate targets. CTS happens after placement (it needs
to know where the flops are) and before final routing.

## Static timing analysis (STA)

**STA** checks *every* path's timing **without simulating vectors** - it
propagates worst-case delays and verifies setup and hold on all paths across
**corners** (process/voltage/temperature: slow-cold, fast-hot, etc.). It reports
**slack** = required time - arrival time; **negative slack** is a violation. STA
is exhaustive and fast, which is why it - not simulation - signs off timing.

A path's slack worsens as the clock period tightens; below a critical period it
goes negative (fails). Slide the clock period:

```plot
{"title": "Setup slack vs clock period (negative = timing FAIL)", "xLabel": "path delay (ns)", "yLabel": "setup slack (ns)", "xRange": [0.5, 4], "yRange": [-2, 2], "grid": true, "controls": [{"name": "period", "range": [1, 4], "value": 2.5, "label": "clock period (ns)"}], "functions": [{"expr": "period - 0.2 - x", "label": "slack = T - overhead - path"}, {"expr": "0*x", "label": "fail line", "color": "#dc2626"}]}
```

## Parasitic extraction

After routing, **extraction** measures the actual R and C of every wire (into a
SPEF file). Re-running STA with these *real* parasitics is what catches the "met
timing in synthesis, fails after route" surprises from the interconnect lesson.

## Signoff

The final gate: **timing** (STA, all corners), **physical** (DRC/LVS),
**power/IR-drop** (the supply grid must deliver current without sagging),
**electromigration**, and **signal integrity** (crosstalk). Pass all, and you
**tape out** to GDSII.

```systemverilog
// Constraints (SDC) drive physical design - the clock and I/O timing:
//   create_clock -period 2.5 -name clk [get_ports clk]
//   set_input_delay 0.4 -clock clk [all_inputs]
//   set_output_delay 0.4 -clock clk [all_outputs]
module top (input logic clk, input logic [7:0] a, output logic [7:0] y);
  always_ff @(posedge clk) y <= a + 8'd1;
endmodule
```

```python
def setup_slack(period_ns: float, path_ns: float, overhead_ns: float = 0.2) -> float:
    return period_ns - overhead_ns - path_ns  # negative slack = timing fail
```

> **Practical insight:** "timing closure" - iterating physical design until STA is
> clean at all corners with margin - is where most of a chip's schedule goes.
> Good floorplanning and realistic constraints up front save weeks later.

**Next:** proving the silicon works - design for test.
