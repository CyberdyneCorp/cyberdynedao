
# From PDEs to a grid: discretisation

A computer cannot store a continuous field, so CFD replaces derivatives with
**algebraic approximations** evaluated at a finite set of points or cells. Three
families dominate:

- **Finite Difference (FDM)** — approximate derivatives via Taylor series on a
  structured grid. Simple but awkward on complex geometry.
- **Finite Element (FEM)** — weighted-residual weak form; strong for structural
  and some flow problems.
- **Finite Volume (FVM)** — integrate the conservation law over each cell.
  **Conservative by construction**, so it dominates commercial CFD
  (OpenFOAM, Fluent, Star-CCM+).

A central-difference second derivative on spacing $\Delta x$ is

$$\left.\frac{\partial^2 \phi}{\partial x^2}\right|_i \approx \frac{\phi_{i+1}-2\phi_i+\phi_{i-1}}{\Delta x^2},$$

with **truncation error** $O(\Delta x^2)$: halving the spacing cuts the error by
about four for a second-order scheme.

```plot
{"title": "Discretisation error vs mesh spacing (orders 1 and 2)", "xLabel": "mesh spacing dx (normalised)", "yLabel": "error (normalised)", "xRange": [0.05, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "first order O(dx)", "color": "#dc2626"}, {"expr": "x^2", "label": "second order O(dx^2)", "color": "#2563eb"}]}
```

```python
import numpy as np

phi = lambda x: np.sin(x)          # exact field
x0 = 1.0
for dx in (0.1, 0.05, 0.025):
    approx = (phi(x0+dx) - 2*phi(x0) + phi(x0-dx)) / dx**2
    print(f"dx={dx:.3f}: d2phi={approx:.5f}, exact={-np.sin(x0):.5f}")
```

**Next:** the finite-volume idea of fluxes through cell faces.
