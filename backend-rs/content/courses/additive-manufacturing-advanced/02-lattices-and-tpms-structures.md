
# Lattices and TPMS structures

**Lattices** replace solid volume with a repeating cellular network — **strut-
based** (BCC, FCC, octet-truss) or **triply periodic minimal surfaces (TPMS)**
like **gyroid**, **Schwarz-P** and **diamond**. They give high stiffness- and
strength-to-weight, energy absorption and large surface area (heat exchangers,
implants).

The mechanics follow **Gibson-Ashby** scaling: a cellular solid's modulus
relates to the bulk modulus through the **relative density** $\bar{\rho} =
\rho^*/\rho_s$:

$$\frac{E^*}{E_s} = C\left(\frac{\rho^*}{\rho_s}\right)^{n},$$

with $n \approx 2$ for **bending-dominated** lattices (e.g. BCC) and $n \approx
1$ for **stretching-dominated** ones (e.g. octet-truss) — the latter are far
stiffer at the same weight:

```plot
{"title": "Gibson-Ashby: relative modulus vs relative density", "xLabel": "relative density rho*/rhos", "yLabel": "relative modulus E*/Es", "xRange": [0.05, 0.6], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "x^2", "label": "bending-dominated (n=2)", "color": "#dc2626"}, {"expr": "0.9*x", "label": "stretching-dominated (n=1)", "color": "#16a34a"}]}
```

TPMS are defined by an implicit field; thresholding it yields the surface, which
is smooth and self-supporting. A gyroid sampled on a grid in Python:

```python
import numpy as np

def gyroid(x, y, z, period=10.0, t=0.0):
    # Gyroid implicit field; isosurface f = t. period in mm.
    k = 2 * np.pi / period
    return (np.sin(k*x)*np.cos(k*y)
            + np.sin(k*y)*np.cos(k*z)
            + np.sin(k*z)*np.cos(k*x) - t)

# Build a voxel grid and mark solid where field < 0 (one of the two phases)
n = 60
g = np.linspace(0, 30, n)
X, Y, Z = np.meshgrid(g, g, g, indexing="ij")
solid = gyroid(X, Y, Z, period=10.0, t=0.0) < 0
print("relative density:", round(solid.mean(), 3))
```

Wall thickness (the $t$ offset) tunes relative density and therefore stiffness.

**Next:** topology optimization for load-driven, minimal-mass geometry.
