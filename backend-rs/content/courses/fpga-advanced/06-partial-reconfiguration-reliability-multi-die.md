# Partial reconfiguration, reliability & multi-die

An FPGA's defining trick is that it can be reprogrammed - and advanced features
push that further: reprogram **part** of the chip while the rest keeps running,
survive radiation in space, and span multiple silicon dies in one package.

## Dynamic / partial reconfiguration (DPR)

You can define **reconfigurable partitions** and swap the logic in them at runtime
while the static region keeps operating. This **time-multiplexes** scarce fabric:
a chip too small to hold every accelerator at once can load each on demand.

```mermaid
flowchart LR
  STATIC["static region (always running)"] --> SLOT["reconfig partition"]
  BIT1["bitstream A (FIR filter)"] -.load.-> SLOT
  BIT2["bitstream B (FFT)"] -.swap.-> SLOT
  BIT3["bitstream C (crypto)"] -.swap.-> SLOT
```

The win is **virtual area**: how many functions you can field in a fixed fabric
grows with how many you time-share through one slot. But reconfiguration takes
time (loading a partial bitstream), so it pays only when a function is idle long
enough.

## Reliability: SEU in the field and in space

A cosmic ray or stray particle can flip a configuration bit - a **single-event
upset (SEU)**. Because the bitstream *is* the circuit, a flipped config bit can
silently change your logic. Defenses:

- **Configuration scrubbing** - continuously read back and correct config memory
  via ECC.
- **TMR (triple modular redundancy)** - triple critical logic and vote; one
  upset is outvoted.

TMR's reliability advantage over a simplex design (per-module upset probability
$p$) is that the majority voter only fails if **two or three** of the three copies
are hit:

$$R_{TMR} = 1 - \big(3p^2(1-p) + p^3\big).$$

```plot
{"title": "TMR vs simplex reliability as upset probability rises", "xLabel": "per-module upset probability p", "yLabel": "system reliability R", "xRange": [0, 0.5], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - p", "label": "simplex (one copy)", "color": "#dc2626"}, {"expr": "1 - (3*p^2*(1-p) + p^3)", "label": "TMR (vote of 3)", "color": "#16a34a"}]}
```

TMR wins decisively at low $p$ (the realistic regime) - which is why spacecraft
FPGAs run triplicated, scrubbed logic. Note the curves cross near $p=0.5$: TMR
only helps when modules are *more often right than wrong*.

## Multi-die (SSI) and 3D integration

The biggest FPGAs exceed one reticle, so vendors stitch multiple dies
(**SLRs** - super logic regions) onto a silicon interposer (**stacked silicon
interconnect**). Crossing between dies costs extra delay, so you **floorplan** to
keep critical paths within one SLR. HBM-in-package adds huge memory bandwidth
right next to the fabric.

```systemverilog
// TMR voter for one bit: majority of three redundant copies.
assign voted = (a & b) | (a & c) | (b & c);
```

```python
# Compare simplex vs TMR reliability across upset probabilities.
for p in (0.001, 0.01, 0.05, 0.2):
    simplex = 1 - p
    tmr = 1 - (3 * p**2 * (1 - p) + p**3)
    print(f"p={p:5.3f}: simplex={simplex:.5f}  TMR={tmr:.5f}")
```

**Real use:** Mars rovers and satellites use radiation-tolerant FPGAs with
scrubbing and TMR; data-center FPGAs use DPR to reload accelerators per tenant;
the largest AI/networking parts are multi-die with in-package HBM.

**Next:** finding the bugs - verification and on-chip debug.
