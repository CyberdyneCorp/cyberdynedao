
# The geometric kernel: B-rep and NURBS

Beneath the UI, a **geometric kernel** (Parasolid, ACIS, Open CASCADE) stores
solids as a **boundary representation (B-rep)**: a graph of *topology* (vertices,
edges, faces, shells) bound to *geometry* (points, curves, surfaces). A valid
solid satisfies **Euler's formula** for a simple polyhedron:

$$V - E + F = 2,$$

generalized for handles/holes as $V - E + F = 2(1 - g)$ with genus $g$. Kernels
check this and orientation to keep a body "watertight".

Free-form curves and surfaces are **NURBS** (Non-Uniform Rational B-Splines). A
NURBS curve is a weighted blend of control points $P_i$ via basis functions
$N_{i,p}$:

$$C(u) = \frac{\sum_{i=0}^{n} N_{i,p}(u)\, w_i\, P_i}{\sum_{i=0}^{n} N_{i,p}(u)\, w_i}.$$

Weights $w_i$ let NURBS represent conics (circles, ellipses) exactly — impossible
with plain polynomials — which is why they are the CAD standard.

```python
import numpy as np
from scipy.interpolate import BSpline

# Cubic B-spline curve from a control polygon
ctrl = np.array([[0, 0], [1, 2], [3, 3], [4, 0], [6, 1]])
p = 3
n = len(ctrl)
knots = np.concatenate(([0]*(p+1), np.arange(1, n-p), [n-p]*(p+1)))
u = np.linspace(0, n - p, 50)
curve = np.array([BSpline(knots, ctrl[:, d], p)(u) for d in range(2)]).T
print(curve.shape)   # (50, 2) -> sampled smooth curve
```

```plot
{"title": "B-spline basis weighting -> smooth blend (Gaussian-like influence)", "xLabel": "parameter u", "yLabel": "basis function value", "xRange": [0, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-(x-3)^2)", "label": "control-point influence", "color": "#2563eb"}]}
```

```mermaid
flowchart TB
  K["Geometric kernel"] --> TOPO["Topology: V, E, F, shells (B-rep graph)"]
  K --> GEOM["Geometry: points, NURBS curves & surfaces"]
  TOPO --> VALID["Euler check V - E + F = 2(1-g)"]
  GEOM --> EXACT["NURBS weights -> exact conics"]
```

**Next:** putting the definition on the model itself with MBD and PMI.
