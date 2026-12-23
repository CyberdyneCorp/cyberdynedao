# Verification & debug on FPGA: simulation, ILA & coverage

Hardware bugs are expensive: you cannot single-step a chip running at 300 MHz, and
a respin of an ASIC costs millions. FPGAs are kinder (just rebuild), but you still
verify hard *before* hardware and debug methodically *on* hardware.

## Simulation: verify before you build

You test RTL in a **simulator** (Verilator, QuestaSim, Vivado XSim) by writing a
**testbench** that drives inputs and checks outputs. This is fast, fully visible
(every signal), and where most bugs should die.

- **Directed tests** - hand-written stimulus for known cases.
- **Constrained-random + assertions (UVM)** - the simulator generates legal
  random stimulus; **assertions** (SVA) flag illegal behaviour automatically.
- **Coverage** - measures how much of the design's behaviour your tests actually
  exercised (next).

```mermaid
flowchart LR
  TB["testbench"] --> DUT["design under test (RTL)"]
  DUT --> CHK["checkers / assertions"]
  TB --> COV["coverage collection"]
  CHK --> PASS["pass/fail"]
```

## Coverage: when is verification "done"?

You never test *every* input, so coverage tells you when you have tested *enough*.
Random testing hits the easy cases fast, then the curve flattens - the last few
percent (corner cases) take most of the effort:

$$\text{coverage}(n) = 1 - e^{-n/\tau}.$$

```plot
{"title": "Verification coverage vs test effort (slide difficulty tau)", "xLabel": "simulation cycles (millions)", "yLabel": "functional coverage", "xRange": [0, 50], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "tau", "range": [3, 25], "value": 10, "label": "coverage difficulty tau"}], "functions": [{"expr": "1 - exp(-x/tau)", "label": "coverage closure"}]}
```

The long tail is why teams add **directed** tests for the corners random misses.

## On-chip debug: the ILA / logic analyzer

Once on hardware, you cannot see internal signals directly - so you instantiate an
**Integrated Logic Analyzer (ILA / SignalTap)**: a debug core that uses **BRAM**
to capture chosen signals into a circular buffer, triggered on a condition, then
streams them out over JTAG. It is an oscilloscope *inside* the FPGA.

The catch: capture depth costs BRAM. Capturing $W$ bits at depth $D$ uses about
$W \times D$ bits of block RAM, so there is always a width-vs-depth budget.

```plot
{"title": "ILA capture: BRAM cost vs depth for different signal widths", "xLabel": "capture depth D (samples)", "yLabel": "BRAM used (kbit)", "xRange": [0, 8192], "yRange": [0, 600], "grid": true, "functions": [{"expr": "32*x/1000", "label": "32 signals", "color": "#2563eb"}, {"expr": "64*x/1000", "label": "64 signals", "color": "#dc2626"}]}
```

```systemverilog
// SystemVerilog assertion: req must be granted within 4 cycles (caught in sim).
assert property (@(posedge clk) req |-> ##[1:4] gnt)
  else $error("grant did not follow request in time");
```

```python
# Budget an ILA capture against an available BRAM pool.
bram_kbit = 1800        # device BRAM available for debug
for width, depth in [(32, 4096), (64, 4096), (128, 8192)]:
    used = width * depth / 1000.0
    print(f"{width} signals x {depth} deep = {used:.0f} kbit "
          f"({'fits' if used <= bram_kbit else 'too big'})")
```

**Real use:** ILAs catch the bugs that only appear with real I/O timing and
real data - a protocol corner case, a CDC glitch, a marginal interface - that
simulation never stimulated.

**Next:** push parallel speedup in code.
