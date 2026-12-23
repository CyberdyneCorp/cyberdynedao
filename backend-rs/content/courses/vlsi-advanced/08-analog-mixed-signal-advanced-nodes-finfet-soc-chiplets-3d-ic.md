# Analog/mixed-signal & advanced nodes: FinFET, SoC, chiplets & 3D-IC

Real chips are not pure digital. They mix analog and digital, ride the most
advanced transistors, and increasingly stop being a single die at all.

## Analog and mixed-signal

Sensors, radios, and power are inherently **analog**. A **mixed-signal** chip
combines analog front-ends (amplifiers, **ADCs/DACs**, PLLs, references,
regulators) with a digital core. Analog does not shrink or port like digital -
it is hand-crafted, matching-sensitive, and noise-sensitive, so isolating it from
the noisy digital switching (separate supplies, guard rings, careful floorplan) is
a central mixed-signal challenge.

## FinFET and advanced transistors

As planar MOSFETs shrank, leakage and short-channel effects grew unmanageable.
The **FinFET** wraps the gate around a thin vertical fin on three sides, giving far
better electrostatic control - less leakage, lower voltage, higher speed. Beyond
FinFET come **gate-all-around / nanosheet** transistors (the gate fully surrounds
the channel). These device innovations are what kept scaling alive past ~22 nm.

The intrinsic delay of a CMOS stage scales with its parameters; as nodes shrink,
delay falls but leakage pressure rises (slide a scaling factor):

```plot
{"title": "Relative gate delay across process generations (slide node scale)", "xLabel": "process node (relative, smaller = newer)", "yLabel": "gate delay (relative)", "xRange": [0.3, 1], "yRange": [0, 12], "grid": true, "controls": [{"name": "vfac", "range": [0.7, 1], "value": 0.85, "label": "voltage scaling"}], "functions": [{"expr": "10*x/vfac", "label": "delay ~ node / Vscale"}]}
```

## SoC, chiplets and 3D-IC

- **SoC (System-on-Chip)** - integrate CPU, GPU, memory controllers, radios, and
  accelerators on one die. Built by composing reusable **IP blocks** over standard
  on-chip buses/networks (AXI, NoC). Your phone is an SoC.
- **Chiplets** - instead of one huge die, build several smaller dies (each on its
  best-suited process) and connect them in a package over a die-to-die link. Better
  yield (small dies have fewer defects) and mix-and-match nodes - the strategy
  behind modern CPUs and GPUs.
- **3D-IC** - stack dies vertically with **through-silicon vias (TSVs)**, putting
  memory right on top of logic for huge bandwidth at low energy. High-bandwidth
  memory (HBM) on AI accelerators is the headline example.

```mermaid
flowchart LR
  CPU["CPU chiplet"] --> INT["interposer / die-to-die link"]
  GPU["GPU chiplet"] --> INT
  IO["I/O chiplet"] --> INT
  INT --> HBM["stacked HBM (3D)"]
```

```systemverilog
// An SoC composes IP blocks over a standard bus interface.
module soc_top (input logic clk, rst_n);
  cpu      u_cpu  (.clk, .rst_n);
  accel    u_acc  (.clk, .rst_n);
  mem_ctrl u_mem  (.clk, .rst_n);
  // ...wired together by an AXI/NoC fabric
endmodule
```

```python
def yield_gain(die_area_rel: float, defect_density: float = 0.5) -> float:
    import math
    # smaller dies (chiplets) yield better: simple Poisson yield model
    return math.exp(-defect_density * die_area_rel)
```

> **Practical insight:** the industry's growth now comes as much from
> **packaging and integration** (chiplets, 3D, advanced packaging) as from
> shrinking transistors. "More than Moore" - heterogeneous integration - is the
> frontier.

**Next:** run a scaling experiment yourself.
