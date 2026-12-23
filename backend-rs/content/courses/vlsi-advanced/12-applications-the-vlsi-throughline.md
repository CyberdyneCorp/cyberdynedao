# Applications & the VLSI throughline

Everything in this track converges on real silicon. Here is where the ideas show
up in chips you use every day - and the throughline that ties them together.

## Where it all lands

- **Smartphone SoC (e.g. application processors).** A textbook integration of
  every topic: multi-core CPUs and a GPU (datapath + memory), aggressive
  **DVFS + clock gating + power gating + multi-Vt** for battery life, on-die
  SRAM caches, DRAM controllers, PLLs, and analog/RF front-ends - all on an
  advanced **FinFET** node, full of scan and MBIST for test.
- **CPUs and GPUs.** Deep pipelines (timing/critical-path engineering), huge
  SRAM cache hierarchies, fast adders and multipliers, elaborate clock trees, and
  now **chiplets** stitched over an interposer to beat the yield of one giant die.
- **AI accelerators (TPUs / NPUs).** Literally **arrays of multipliers** doing
  matrix multiply, fed by **HBM stacked in 3D** for bandwidth - the datapath and
  3D-IC lessons made into a product.
- **Memory chips.** DRAM and NAND flash are pure array-and-sense-amplifier design
  pushed to the density limit; the densest VLSI made.
- **FPGAs.** Reconfigurable seas of LUTs and DSP/RAM blocks - the **same RTL** you
  write, mapped to a fabric instead of standard cells, used for prototyping and
  low-volume, update-in-the-field systems.
- **Mixed-signal & sensors.** Image sensors, RF transceivers, power-management
  ICs, and the ADC/DAC bridges between the analog world and the digital core.

## The end-to-end picture

```mermaid
flowchart LR
  SPEC["spec"] --> RTL["RTL (SystemVerilog)"]
  RTL --> SYN["synthesis"]
  SYN --> PD["physical design: floorplan/place/CTS/route"]
  PD --> SIGN["signoff: STA + power + DRC/LVS + DFT"]
  SIGN --> FAB["fab -> packaging (SoC / chiplet / 3D)"]
  FAB --> PROD["product"]
```

## The throughline

A MOSFET is a switch; complementary switches make a CMOS gate that burns almost
no static power; gates make combinational and sequential logic; **delay** (RC,
logical effort) and **power** ($\alpha C V^2 f$ + leakage) govern how fast and how
hot it runs; **wires** increasingly set the pace; a **flow** (RTL -> synthesis ->
physical design -> signoff -> GDSII) turns intent into silicon; **clocking**,
**low-power** technique, and **test** make it actually work in volume; and
**packaging** (SoC, chiplets, 3D) is the new frontier of integration.

The devices and nodes keep changing - planar to FinFET to nanosheet, one die to
chiplets to 3D stacks - but the chain from a logic equation to a manufacturable,
testable, power-budgeted layout is the constant skill of the VLSI engineer.

The energy-delay relationship sums up the whole discipline - you are always
trading speed against power, and the art is finding the right point:

```plot
{"title": "The fundamental energy-delay tradeoff of a CMOS design", "xLabel": "delay (relative)", "yLabel": "energy per operation (relative)", "xRange": [0.5, 4], "yRange": [0, 12], "grid": true, "controls": [{"name": "tech", "range": [0.5, 2], "value": 1, "label": "technology factor (smaller = newer node)"}], "functions": [{"expr": "tech*(2 + 8/x)", "label": "energy(delay) frontier"}]}
```

A newer node (slide the technology factor down) pushes the whole curve toward
**both** lower energy and lower delay - that is what a process generation buys
you, and why the industry keeps chasing it.

That is VLSI: from one switch to a billion, from a logic equation to a chip in
your pocket.
