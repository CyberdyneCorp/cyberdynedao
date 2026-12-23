# RF & mixed-signal layout

When sensitive analog/RF shares a board with noisy digital, layout decides whether
the radio hears the signal or the switching regulator. The themes are
**partitioning**, **isolation**, and disciplined **grounding**.

## Partition the board by function

Physically separate the **noisy** (digital, switching supplies, clocks) from the
**quiet** (precision analog, RF front-end, ADC inputs). Group each domain, give it
its own clean local supply, and route signals so they never wander through a
foreign domain.

```mermaid
flowchart LR
  RF["RF / antenna front-end"] --- ANALOG["precision analog + ADC"]
  ANALOG --- DIGITAL["digital MCU / DSP"]
  DIGITAL --- POWER["switching supplies"]
```

## Isolation and grounding

- **One solid ground plane** under RF is usually best - it gives a continuous
  return and a reference for controlled impedance. The old "cut the plane" advice
  often makes EMC worse.
- For mixed analog/digital with an ADC, keep both grounds as **one plane** but
  **partition the placement** so digital return currents do not flow under analog.
  Join domains under the converter.
- **Guard rings and ground stitching vias** fence sensitive nodes and stop fields
  leaking between sections.
- Keep noisy clocks and switchers far from the antenna and ADC inputs.

## Controlled impedance and matching for RF

RF traces are transmission lines that must hold **50 ohm** (or the system
impedance) and connect to **impedance-matching networks** so power transfers
instead of reflecting. A mismatch wastes power and detunes the radio. The matched
condition (load = source impedance) is where delivered power peaks - the same
maximum-power-transfer idea from circuits:

```plot
{"title": "Delivered RF power vs load match (source 50 ohm), peak at the match", "xLabel": "load resistance (ohm)", "yLabel": "relative delivered power", "xRange": [0, 200], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "4*50*x/(50+x)^2", "label": "delivered power"}, {"expr": "1", "label": "matched maximum", "color": "#16a34a"}]}
```

## Antennas on the PCB

Many products use a **PCB antenna** (a trace - inverted-F, meander) or a chip
antenna. Rules: give it a **keep-out** (no copper/ground under or near it), place
it at a **board edge**, keep it clear of metal and the battery, and respect the
manufacturer's reference layout exactly. A few millimetres of stray ground can
detune it badly.

```matlab
% Quarter-wave PCB trace antenna physical length (with FR4 shortening)
c = 3e8; f = 2.45e9; er_eff = 3.0;
lambda = c/f;
quarter = (lambda/4)/sqrt(er_eff);   % shortened by the dielectric
```

```python
import numpy as np
c, f, er_eff = 3e8, 2.45e9, 3.0
lam = c/f
quarter = (lam/4)/np.sqrt(er_eff)     # shortened quarter-wave length
```

> **Practical insight:** for RF, **copy the chip vendor's reference layout** for
> the antenna and matching network first, then optimise. The physics is
> unforgiving and a measured VNA sweep beats any guess.

**Next:** making it buildable, testable and reliable for the long haul.
