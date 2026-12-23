# Metastability & the MTBF of a synchronizer

When a flip-flop's setup/hold window is violated (which is *guaranteed* to
sometimes happen on an asynchronous crossing), its output can hang at an
in-between voltage for a while before resolving randomly to 0 or 1. That is
**metastability**, and you manage it statistically, not by elimination.

## The exponential resolution and MTBF

The probability the device is *still* undecided after a settling time $t$ decays
exponentially with the flip-flop's resolution time constant $\tau$. The classic
**mean time between failures** for a synchronizer is

$$\text{MTBF} = \frac{e^{\,t/\tau}}{f_{clk}\,f_{data}\,T_w},$$

where $f_{clk}$ is the sampling clock, $f_{data}$ the rate of asynchronous events,
and $T_w$ a small "metastability window." The headline: **MTBF grows
exponentially with settling time** - so giving the signal **one more clock cycle**
to settle buys astronomically more reliability.

```plot
{"title": "Synchronizer MTBF vs settling time (log10 years, slide tau)", "xLabel": "settling time available (ns)", "yLabel": "log10(MTBF in years)", "xRange": [1, 12], "yRange": [-6, 18], "grid": true, "controls": [{"name": "tau", "range": [0.2, 1], "value": 0.4, "label": "resolution time constant tau (ns)"}], "functions": [{"expr": "x/(tau*2.3026) - 9", "label": "log10(MTBF years), schematic"}]}
```

Press Play to watch a metastable node ring near the half-rail and then resolve
(here, settle toward logic 1) - the longer it dithers, the closer it creeps to a
captured failure:

```plot
{"title": "A flip-flop resolving out of metastability (press Play)", "xLabel": "time (settling units)", "yLabel": "node voltage (0 = low rail, 1 = high rail)", "xRange": [0, 10], "yRange": [-0.1, 1.1], "grid": true, "animate": {"param": "t", "range": [0, 10], "label": "time"}, "functions": [{"expr": "0.5 + 0.5*(1 - exp(-x/3))*sign(sin(2))", "label": "resolving node v(t)", "color": "#7c3aed"}], "points": [{"xExpr": "t", "yExpr": "0.5 + 0.5*(1 - exp(-t/3))*sign(sin(2))", "label": "now", "color": "#dc2626", "size": 7, "trail": true}]}
```

## The 2-flip-flop synchronizer

The standard fix for a **single-bit** crossing: two flip-flops in the destination
clock back-to-back. The first may go metastable; it gets a full clock period to
resolve before the second samples it.

```mermaid
flowchart LR
  ASYNC["async signal"] --> FF1["FF1 (may go metastable)"]
  FF1 --> FF2["FF2 (resamples after 1 cycle)"]
  FF2 --> SAFE["clean signal in dest domain"]
  CLKD["dest clock"] --> FF1
  CLKD --> FF2
```

The settling time available is one clock period minus overhead; a **3-FF**
synchronizer adds another period for very high reliability or very fast clocks.

```systemverilog
module sync2 (input logic clk, input logic d_async, output logic q);
  logic ff1;
  always_ff @(posedge clk) begin
    ff1 <= d_async;   // may go metastable; resolves within a cycle
    q   <= ff1;       // clean
  end
endmodule
```

```python
import math
# MTBF for a 2-FF synchronizer with one clock period of settling.
fclk, fdata, Tw, tau = 200e6, 1e6, 0.1e-9, 0.3e-9
t_settle = 1 / fclk - 1e-9          # ~ one period minus overhead
mtbf_s = math.exp(t_settle / tau) / (fclk * fdata * Tw)
print(f"MTBF ~ {mtbf_s/3.15e7:.2e} years")  # 3.15e7 s/year
```

> **Practical insight:** you cannot make metastability impossible - only
> astronomically unlikely. The free lever is *time*: add a flip-flop stage and
> the MTBF jumps by orders of magnitude. Never sync a multi-bit bus bit-by-bit;
> use a FIFO or a Gray-coded handshake.

**Real use:** every chip that mixes clock domains - a phone SoC, a network switch,
a disk controller - relies on exactly these synchronizers; a missing one causes
the maddening "fails once a week in the field" bug.

**Next:** the memory structures that actually move data between domains.
