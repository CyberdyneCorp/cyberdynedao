# PCB stackup & materials

The **stackup** is the layer-by-layer recipe of the board: how many copper
layers, how thick each is, and what insulator separates them. It sets impedance,
current capacity, cost, and how easy the board is to route.

## What it is made of

- **FR4** - the default substrate: woven glass-epoxy laminate. Cheap, sturdy,
  good to a few GHz. Its **relative permittivity** is about $\varepsilon_r
  \approx 4.3$ (it drifts with frequency), which sets trace impedance.
- **Copper foil** - the conductor, specified by **weight**: 0.5 oz, 1 oz (~35
  um), 2 oz... heavier copper carries more current and spreads more heat.
- **Prepreg & core** - the bonding (prepreg) and rigid (core) glass-epoxy layers
  that build up a multilayer sandwich.
- **High-frequency laminates** (Rogers, PTFE) - lower loss and stable
  $\varepsilon_r$ for RF/microwave, at higher cost.

## Layer counts and planes

| Layers | Typical use |
|--------|-------------|
| 2 | simple/hobby, low speed |
| 4 | signal / GND / PWR / signal - the workhorse |
| 6-8 | dense or high-speed digital |
| 10+ | servers, RF, HDI phones |

A **plane** is a whole copper layer dedicated to **ground** or **power**. Planes
give a low-impedance supply, a clean current **return path** (Intermediate
course), and shielding. The classic 4-layer stack puts signals on the outside and
a solid GND + PWR pair in the middle.

```mermaid
flowchart TB
  L1["L1 top - signals"] --> L2["L2 - GND plane"]
  L2 --> L3["L3 - PWR plane"]
  L3 --> L4["L4 bottom - signals"]
```

## Trace, space and vias

- **Trace width / space** - the minimum copper width and gap your fab can make.
  Cheap process: 6 mil / 6 mil (about 0.15 mm). HDI: down to ~3 mil.
- **Via** - a plated hole connecting layers. Through-hole vias go all the way;
  **blind** (outer to inner) and **buried** (inner to inner) vias save space on
  dense boards at higher cost.

## Dielectric thickness sets impedance

A trace over a plane is a transmission line whose impedance depends on trace
**width** $w$, **dielectric height** $h$, and $\varepsilon_r$. As a first feel,
the microstrip impedance **falls** as the trace gets wider relative to the
dielectric - slide the dielectric height $h$:

```plot
{"title": "Microstrip impedance vs trace width (slide dielectric height h)", "xLabel": "trace width w (mm)", "yLabel": "Z0 (ohm)", "xRange": [0.1, 1], "yRange": [0, 120], "grid": true, "controls": [{"name": "h", "range": [0.1, 0.4], "value": 0.2, "label": "dielectric height h (mm)"}], "functions": [{"expr": "87/sqrt(4.3+1.41)*ln(5.98*h/(0.8*x+0.035))", "label": "Z0 (microstrip approx)"}]}
```

```matlab
% Wheeler/IPC microstrip impedance approximation
er = 4.3; h = 0.2; w = 0.3; t = 0.035;     % mm
Z0 = 87/sqrt(er+1.41) * log(5.98*h/(0.8*w + t));
```

```python
import numpy as np
er, h, w, t = 4.3, 0.2, 0.3, 0.035          # mm
Z0 = 87/np.sqrt(er+1.41) * np.log(5.98*h/(0.8*w + t))
```

> **Practical insight:** decide the stackup **before** you route a fast board.
> The fab gives you a stackup table with the exact dielectric heights and
> $\varepsilon_r$ - feed those into the impedance calculator, not textbook
> defaults.

**Next:** placing parts and routing copper without breaking the rules.
