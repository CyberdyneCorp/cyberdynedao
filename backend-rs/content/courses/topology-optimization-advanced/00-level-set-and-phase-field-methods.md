
# Level-set and phase-field methods

Density (SIMP) methods optimise a field per element; **level-set methods** instead
represent the structure as the zero contour of a higher-dimensional function
$\phi(\mathbf{x})$: material where $\phi \ge 0$, void where $\phi < 0$. The boundary
moves by solving a **Hamilton–Jacobi** advection equation driven by the shape
derivative $V_n$:

$$\frac{\partial \phi}{\partial t} + V_n\,|\nabla \phi| = 0.$$

The payoff is a **crisp, smooth boundary** at every step — no grey elements — which
makes stress evaluation and CAD export cleaner. The cost is that, in its classic
form, the level set cannot easily nucleate new holes; topological derivatives or a
reaction-diffusion (phase-field) formulation are added to restore that freedom.

```python
import numpy as np

def level_set_update(phi, Vn, dt, dx):
    # first-order upwind |grad phi|, advect the boundary
    gx = np.gradient(phi, dx, axis=0)
    gy = np.gradient(phi, dx, axis=1)
    grad = np.sqrt(gx**2 + gy**2)
    return phi - dt * Vn * grad
```

```plot
{"title": "Boundary velocity decays as design converges", "xLabel": "iteration", "yLabel": "max |Vn|", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "shape converging", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  P["Level set phi(x)"] --> SD["Shape derivative -> Vn"]
  SD --> HJ["Advect: Hamilton-Jacobi"]
  HJ --> RI["Reinitialise phi (signed distance)"]
  RI --> P
```

**Next:** stress-constrained topology optimization.
