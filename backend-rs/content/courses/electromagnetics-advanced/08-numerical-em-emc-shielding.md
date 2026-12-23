# Numerical EM, EMC & shielding

Real structures - a phone, a car, an aircraft - are far too complex to solve
Maxwell's equations by hand. Engineers turn to **computational
electromagnetics** and to the discipline of keeping systems from interfering -
**EMC**.

## Solving Maxwell numerically

| Method | Idea | Best for |
|--------|------|----------|
| **FDTD** | step the fields forward in time on a grid (finite-difference time-domain) | broadband, transients, antennas |
| **FEM** | mesh the volume into elements, solve in frequency | complex geometry, resonators |
| **MoM** | solve for surface currents (method of moments) | wire/surface antennas, scattering |

**FDTD** is the most intuitive: discretize space and time, then leapfrog $E$ and
$B$ from one equation to the next, exactly as Maxwell's curl equations dictate -
which is what the lab almost does for a transmission line. Stability requires the
**Courant condition** $c\,\Delta t \le \Delta x / \sqrt{d}$, so finer grids need
smaller time steps:

```plot
{"title": "FDTD stability: max time step shrinks with cell size (slide dim)", "xLabel": "grid cell size dx (mm)", "yLabel": "max stable dt (ps)", "xRange": [0.5, 10], "yRange": [0, 35], "grid": true, "controls": [{"name": "d", "range": [1, 3], "value": 2, "label": "dimensions"}], "functions": [{"expr": "x/(0.3*sqrt(d))", "label": "Courant limit"}]}
```

## EMC: coexisting without interference

Every fast-switching circuit both **emits** noise and is **susceptible** to it.
**EMC** (electromagnetic compatibility) is engineering so devices neither jam
others nor get jammed - and pass mandatory FCC/CE limits.

```mermaid
flowchart LR
  SRC["noise source (switching, clock)"] --> PATH["coupling path (radiated / conducted)"]
  PATH --> VICTIM["victim circuit"]
  PATH --> FIX["break the path: shield, filter, ground"]
```

The three levers: reduce the **source**, break the **coupling path**, or harden
the **victim**.

## Shielding

A conductive enclosure (a **Faraday cage**) reflects and absorbs incident fields.
Shielding effectiveness, in dB, grows with conductivity, thickness, and
frequency - but every **slot, seam, and cable penetration leaks**. A gap acts
like a slot antenna; the leakage rises sharply as a slot approaches a half
wavelength. Slide frequency to see shielding degrade as wavelength nears the slot
size:

```plot
{"title": "Shielding leakage rises as wavelength nears the slot size", "xLabel": "frequency (GHz)", "yLabel": "leakage (relative)", "xRange": [0.1, 10], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "L", "range": [1, 6], "value": 3, "label": "slot length (cm)"}], "functions": [{"expr": "clamp(L*x/15, 0, 1)", "label": "leakage ~ slot / wavelength"}]}
```

## Where this shows up

CEM tools (Ansys HFSS, CST, Sonnet, open-source meep/openEMS) design every
**antenna, chip package, and connector**. EMC and shielding decide whether a
product **passes certification**: medical devices, automotive (a car is a rolling
EMC nightmare), avionics, and consumer electronics all live or die by it.

```matlab
c = 3e8; dx = 1e-3; dim = 3;
dt_max = dx/(c*sqrt(dim));         % FDTD Courant stability limit (s)
```

```python
import numpy as np
c, dx, dim = 3e8, 1e-3, 3
dt_max = dx/(c*np.sqrt(dim))       # Courant limit (s)
```

**Next:** put a line and its reflections in code.
