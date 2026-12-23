# Optical fibers: modes and numerical aperture

An **optical fiber** is a hair-thin glass waveguide: a high-index **core** trapping
light by total internal reflection inside a lower-index **cladding**. How that
core is shaped sets everything about the fiber.

## Step-index vs graded-index

- **Step-index:** uniform core index with an abrupt step down to the cladding.
  Rays zig-zag; different paths take different times.
- **Graded-index:** the core index decreases smoothly from center to edge, so
  rays follow gentle curves and arrive nearly together - far less spreading.

## Single-mode vs multimode

A **mode** is an allowed light path (field pattern) the fiber supports. The count
depends on core size and the **V-number**:

$$V = \frac{2\pi a}{\lambda}\,\mathrm{NA},$$

where $a$ is the core radius. When $V < 2.405$ only **one** mode propagates -
**single-mode fiber** (tiny ~9 um core, used for long-haul). Larger cores carry
**many modes** - **multimode fiber** (50-62.5 um, cheap, short links).

## Numerical aperture

The **numerical aperture (NA)** is the light-gathering cone - how steeply light
can enter and still be guided:

$$\mathrm{NA} = \sqrt{n_{core}^2 - n_{clad}^2} = \sin\theta_{max}.$$

Slide the cladding index and watch the acceptance angle shrink as the two indices
get closer:

```plot
{"title": "Fiber acceptance angle vs cladding index (core n=1.48)", "xLabel": "cladding index n_clad", "yLabel": "acceptance angle (degrees)", "xRange": [1.4, 1.479], "yRange": [0, 30], "grid": true, "controls": [{"name": "ncore", "range": [1.46, 1.50], "value": 1.48, "label": "core index n_core"}], "functions": [{"expr": "deg(asin(sqrt(max(0, ncore^2 - x^2))))", "label": "acceptance angle"}]}
```

The number of modes in a multimode fiber grows roughly as $V^2/2$, so a larger
core or higher NA carries more modes (more light, but more spreading):

```plot
{"title": "Approx mode count vs V-number (multimode regime)", "xLabel": "V-number", "yLabel": "number of modes (approx)", "xRange": [2.405, 30], "yRange": [0, 450], "grid": true, "functions": [{"expr": "x^2/2", "label": "modes ~ V^2/2"}]}
```

```matlab
ncore = 1.48; nclad = 1.46;
NA = sqrt(ncore^2 - nclad^2);      % ~0.24
theta_max = asind(NA);             % acceptance half-angle
a = 4.5e-6; lam = 1310e-9;
V = 2*pi*a/lam*NA;                 % V-number
```

```python
import numpy as np
ncore, nclad = 1.48, 1.46
NA = np.sqrt(ncore**2 - nclad**2)  # ~0.24
theta_max = np.degrees(np.arcsin(NA))
a, lam = 4.5e-6, 1310e-9
V = 2*np.pi*a/lam*NA               # V-number
```

> **Real-world hook:** single-mode fiber carries the entire long-haul internet
> and undersea cables; cheap multimode fiber wires up data centers and buildings.
> NA also describes how much light a fiber can grab from an LED or laser.

**Next:** why a signal weakens and smears - loss and dispersion.
