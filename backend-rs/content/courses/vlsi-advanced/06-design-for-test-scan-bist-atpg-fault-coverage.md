# Design for test: scan, BIST, ATPG & fault coverage

A chip that works in simulation can still come back from the fab with
**manufacturing defects** - a shorted via, an open wire. **Design for test
(DFT)** builds in structures to find those defects cheaply on a tester, because
you cannot probe a billion internal nodes.

## The fault model

DFT abstracts physical defects into a tractable model - most commonly the
**stuck-at fault**: a node permanently stuck at 0 or 1. A 100k-gate block has
~200k stuck-at faults (each node stuck-at-0 and stuck-at-1); the goal is a set of
test patterns that **detects** as many as possible.

## Scan chains

Ordinary flip-flops are not observable or controllable from the pins. **Scan**
replaces them with **scan flops** that, in test mode, chain together into one
giant **shift register**:

```mermaid
flowchart LR
  SI["scan-in pin"] --> FF1["scan FF"] --> FF2["scan FF"] --> FF3["scan FF"] --> SO["scan-out pin"]
```

To test: **shift in** a known state, pulse the clock once (let the logic compute),
then **shift out** the captured result and compare. Scan turns the impossible
"observe every internal flop" into a simple shift-in/shift-out.

## ATPG

**Automatic Test Pattern Generation** is a tool that, given the netlist and fault
model, computes the minimal set of scan patterns that detects the faults. More
patterns = higher coverage but longer (costlier) test time.

## Fault coverage

**Fault coverage** is the fraction of modeled faults the patterns detect. High
coverage (often 99%+) is required because **undetected** faults mean defective
chips ship. Coverage rises with pattern count but with diminishing returns:

```plot
{"title": "Fault coverage vs number of test patterns (diminishing returns)", "xLabel": "test patterns (thousands)", "yLabel": "fault coverage (%)", "xRange": [0, 20], "yRange": [0, 100], "grid": true, "controls": [{"name": "rate", "range": [0.2, 1], "value": 0.5, "label": "pattern effectiveness"}], "functions": [{"expr": "100*(1 - exp(-rate*x))", "label": "coverage"}]}
```

## BIST

**Built-In Self-Test** puts the test *on the chip*: an on-chip pattern generator
(often an LFSR) stimulates the logic or memory, and a **signature analyzer**
compresses the responses into one signature compared against the golden value.
**MBIST** (memory BIST) is standard for the SRAM/DRAM arrays, which scan cannot
test well. BIST enables fast, at-speed, in-field testing with little tester
support.

```systemverilog
// A scan flop in test mode selects the scan-in path over functional data.
module scan_ff (input logic clk, test_en, d, scan_in,
                output logic q);
  always_ff @(posedge clk)
    q <= test_en ? scan_in : d;   // shift in test mode, compute in functional
endmodule
```

```python
def fault_coverage(patterns_k: float, rate: float = 0.5) -> float:
    import math
    return 100.0 * (1.0 - math.exp(-rate * patterns_k))  # diminishing returns
```

> **Practical insight:** DFT is not optional - test cost and yield directly hit
> the bottom line. Budget scan, MBIST, and coverage targets from the start;
> retrofitting test into a finished design is painful and never as good.

**Next:** the analog edges and the most advanced silicon.
