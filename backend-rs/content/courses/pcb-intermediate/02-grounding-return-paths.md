# Grounding & return paths

Beginners think about how current gets **to** a chip; experts think about how it
gets **back**. Every signal current flows in a complete **loop**, and the return
path is half of it.

## Current returns underneath the signal

At DC, return current spreads to take the lowest-**resistance** path. But at high
frequency it takes the lowest-**inductance** path, which is the route that
**minimises loop area** - and that is the copper **directly beneath the signal
trace** on the reference plane. The signal and its return hug each other:

```mermaid
flowchart LR
  DRV["driver"] -->|signal trace| RCV["receiver"]
  RCV -->|"return current (in plane, under the trace)"| DRV
```

A small loop area means low inductance, low emitted radiation, and low
susceptibility to noise. This single idea drives most layout rules.

## Why a solid plane is gold

A continuous ground plane lets the return current flow **right under every trace**,
wherever the trace goes, automatically minimising loop area. That is why a
4-layer board with a solid plane is so much quieter than a 2-layer board with a
scattered ground.

## The trap: gaps and splits

If a slot, a split, or a row of vias **breaks the plane** under a signal, the
return current cannot follow directly - it must detour **around** the gap. That
detour:

- **enlarges the loop area** (more inductance, more EMI),
- creates a **voltage difference** across the gap (noise into other circuits).

Slide the gap width and watch the return-loop area (and thus inductance) climb:

```plot
{"title": "Return loop area vs plane gap the current must detour around (slide trace length)", "xLabel": "gap width (mm)", "yLabel": "extra loop area (mm^2)", "xRange": [0, 10], "yRange": [0, 60], "grid": true, "controls": [{"name": "len", "range": [2, 12], "value": 6, "label": "detour length (mm)"}], "functions": [{"expr": "x*len", "label": "extra loop area"}]}
```

## Split planes and ground loops

- **Split planes** (e.g. analog vs digital ground) can help isolate noise - but
  **never route a signal across the split**, or its return is severed. Join the
  grounds at a single point, ideally under the ADC.
- **Ground loops** - two ground connections at different potentials let current
  circulate, injecting noise (the classic audio "hum"). Prefer a **single-point
  (star) ground** for low-frequency/analog, a **solid plane** for high-frequency.

```matlab
% Loop inductance scales with loop area; keep it tiny
mu0 = 4*pi*1e-7;
area = 6e-3 * 2e-3;                % loop ~ 6 mm x 2 mm (m^2)
L_est = mu0 * area / 1e-3;         % crude estimate, henries
```

```python
import numpy as np
mu0 = 4*np.pi*1e-7
area = 6e-3 * 2e-3                 # loop area (m^2)
L_est = mu0 * area / 1e-3          # crude estimate, H
```

> **Practical insight:** before routing a fast signal, ask "where does its return
> current flow, and is the plane under it continuous the whole way?" Keep a solid
> reference plane and never cut it under high-speed nets.

**Next:** when a trace stops being a wire - transmission lines.
