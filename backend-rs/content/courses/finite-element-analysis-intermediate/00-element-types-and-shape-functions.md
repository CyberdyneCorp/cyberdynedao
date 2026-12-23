
# Element types and shape functions

Elements are classified by **dimension** (1D bar/beam, 2D triangle/quad, 3D
tet/hex) and by **order** (linear vs quadratic). Order sets the polynomial degree
of the interpolation and therefore the accuracy. A **linear** (2-node) element has
constant strain; a **quadratic** (3-node) element adds a mid-side node and lets
strain vary linearly — far more accurate for bending.

For a 3-node quadratic line on the reference coordinate $\xi \in [-1, 1]$:

$$N_1 = \tfrac{1}{2}\xi(\xi-1), \quad N_2 = 1-\xi^2, \quad N_3 = \tfrac{1}{2}\xi(\xi+1).$$

```plot
{"title": "Quadratic shape functions on the reference element", "xLabel": "xi", "yLabel": "N(xi)", "xRange": [-1, 1], "yRange": [-0.3, 1.1], "grid": true, "functions": [{"expr": "0.5*x*(x-1)", "label": "N1 (left node)", "color": "#2563eb"}, {"expr": "1 - x^2", "label": "N2 (mid node)", "color": "#16a34a"}, {"expr": "0.5*x*(x+1)", "label": "N3 (right node)", "color": "#dc2626"}]}
```

```python
import numpy as np

xi = np.array([-1.0, 0.0, 1.0])            # the three node locations
N = np.vstack([0.5 * xi * (xi - 1),        # N1
               1 - xi ** 2,                # N2
               0.5 * xi * (xi + 1)]).T     # N3
print("Kronecker-delta property (should be identity):\n", np.round(N, 6))
print("partition of unity (rows sum to 1):", np.round(N.sum(axis=1), 6))
```

Triangles use **area (barycentric) coordinates**; quads and bricks use tensor
products of 1D functions. Higher order buys accuracy per element but costs more
integration points and a denser system — the classic **h- vs p-refinement** choice.

**Next:** mapping real elements to a reference element.
