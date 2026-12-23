
# Lattice infill and multiscale design

Solid optimized members can be made lighter still by replacing bulk with
**lattices** — periodic or graded cellular structures only additive manufacturing
can build. The design becomes **multiscale**: a macro layout (topology) plus a
micro unit cell whose relative density sets local stiffness.

Cell stiffness scales with **relative density** $\bar\rho$ via a Gibson-Ashby
power law:

$$\frac{E^*}{E_s} = C\left(\frac{\rho^*}{\rho_s}\right)^{n}$$

with $n \approx 2$ for bending-dominated cells (kelvin, octet under bending) and
$n \approx 1$ for stretch-dominated cells (octet truss) — the latter far stiffer
per gram.

```plot
{"title": "Gibson-Ashby: relative modulus vs relative density", "xLabel": "relative density rho*/rho_s", "yLabel": "relative modulus E*/E_s", "xRange": [0, 0.6], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "x", "label": "stretch-dominated n=1", "color": "#16a34a"}, {"expr": "x^2", "label": "bending-dominated n=2", "color": "#dc2626"}]}
```

**Triply periodic minimal surfaces** (TPMS) such as gyroid and Schwarz-P are
popular: smooth, self-supporting, no stress-concentrating nodes, and easy to
grade by varying an offset. A gyroid is the implicit isosurface

$$\sin x\cos y + \sin y\cos z + \sin z\cos x = t$$

where the threshold $t$ tunes wall thickness and thus local density.

```python
import numpy as np

def gyroid(x, y, z, t=0.0):
    # Gyroid implicit field; solid where value <= t.
    return (np.sin(x)*np.cos(y) + np.sin(y)*np.cos(z) + np.sin(z)*np.cos(x)) - t

xs = np.linspace(0, 2*np.pi, 5)
print("on-surface sign change:", np.sign(gyroid(xs, xs, xs)))
```

You map the macro density field onto local lattice $\bar\rho$, giving stiffness
exactly where the load path demands it.

**Next:** baking additive-manufacturing constraints into the optimizer.
