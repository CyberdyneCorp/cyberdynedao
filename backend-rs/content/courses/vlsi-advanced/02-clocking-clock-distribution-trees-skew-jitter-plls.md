# Clocking & clock distribution: trees, skew, jitter & PLLs

A synchronous chip is only as good as its clock. Getting one clean edge to
millions of flip-flops at (nearly) the same instant is one of physical design's
hardest jobs.

## The clock tree

You cannot drive millions of loads from one buffer, so the clock is distributed
through a balanced **tree** (or an **H-tree**, or a mesh/grid for the highest
performance) of buffers, sized so every leaf flip-flop sees a similar delay and
edge rate.

```mermaid
flowchart TB
  ROOT["clock source"] --> B1["buffer"]
  B1 --> B2["buffer"]
  B1 --> B3["buffer"]
  B2 --> L1["flops"]
  B2 --> L2["flops"]
  B3 --> L3["flops"]
  B3 --> L4["flops"]
```

## Skew

**Clock skew** is the difference in clock arrival time between two flops. It eats
into the timing budget two ways:

$$T \ge t_{cq} + t_{logic} + t_{su} + t_{skew}, \qquad t_{cq} + t_{logic,min} \ge t_h + t_{skew}.$$

Positive skew toward the capturing flop *helps* setup but *hurts* hold - skew is a
double-edged sword, and uncontrolled skew causes silicon that simply does not
work. Slide skew and watch the usable timing window shrink:

```plot
{"title": "Usable data window shrinks with clock skew (period T=2 ns)", "xLabel": "clock skew (ns)", "yLabel": "usable logic budget (ns)", "xRange": [0, 1], "yRange": [0, 2], "grid": true, "controls": [{"name": "T", "range": [1, 3], "value": 2, "label": "clock period (ns)"}], "functions": [{"expr": "max(0, T - 0.15 - 0.05 - x)", "label": "budget = T - tcq - tsu - skew"}]}
```

## Jitter

**Jitter** is the cycle-to-cycle wobble in the clock edge's timing (from supply
noise, the PLL, thermal noise). Unlike skew (a fixed spatial offset), jitter is
random and must be subtracted from every cycle's budget. Together skew + jitter
are the clock **uncertainty** that signoff pads the period with.

## PLLs

A **phase-locked loop** multiplies a clean low-frequency reference (a crystal) up
to the GHz on-chip clock and locks its phase to the reference. A
phase-frequency detector compares reference and feedback, a loop filter
integrates the error, and a **voltage-controlled oscillator** generates the
output - a feedback control loop (see the Control track) that settles to lock.
Press Play to watch a PLL's frequency error decay as it acquires lock:

```plot
{"title": "PLL lock acquisition: phase error decays to zero (press Play)", "xLabel": "time (relative)", "yLabel": "phase error", "xRange": [0, 10], "yRange": [-1.1, 1.1], "grid": true, "controls": [{"name": "bw", "range": [0.3, 1.5], "value": 0.7, "label": "loop bandwidth"}], "animate": {"param": "t", "range": [0, 10], "label": "time"}, "functions": [{"expr": "exp(-bw*x)*cos(3*x)", "label": "phase error(t)"}], "points": [{"xExpr": "t", "yExpr": "exp(-bw*t)*cos(3*t)", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

```systemverilog
// Clock-domain crossing needs a synchronizer; never sample async data raw.
module sync2 (input logic clk, input logic async_in, output logic clean_out);
  logic meta;
  always_ff @(posedge clk) begin
    meta      <= async_in;   // first flop may go metastable
    clean_out <= meta;       // second flop resolves it
  end
endmodule
```

```python
def setup_budget(period_ns: float, tcq=0.15, tsu=0.05, skew=0.0, jitter=0.0) -> float:
    # logic delay budget left after clocking overheads
    return period_ns - tcq - tsu - skew - jitter
```

> **Practical insight:** crossing between clock domains (different frequencies or
> phases) is where metastability bugs hide - always use a **2-flop synchronizer**
> or an async FIFO. And budget for skew + jitter; the clock is never perfect.

**Next:** turning a netlist into manufacturable layout - physical design.
