
# Verification, validation and the grid-convergence index

A CFD result is only useful if its **uncertainty** is quantified. Two distinct
activities (ASME V&V 20, AIAA G-077):

- **Verification** — "solving the equations right": code verification (method of
  manufactured solutions) and **solution verification** (discretisation error via
  mesh refinement).
- **Validation** — "solving the right equations": comparing against trusted
  **experimental data** with its own uncertainty.

The **Grid Convergence Index (GCI)** by Roache estimates discretisation
uncertainty from three systematically refined meshes. With refinement ratio
$r=h_{coarse}/h_{fine}$ and observed order $p$, the fine-grid GCI is

$$\mathrm{GCI}_{fine} = \frac{F_s\,|\,\varepsilon\,|}{r^{p}-1},\qquad \varepsilon=\frac{\phi_{fine}-\phi_{med}}{\phi_{fine}},$$

with safety factor $F_s\approx1.25$ for three grids. A small GCI and an observed
order near the scheme's formal order signal a mesh-converged solution.

```plot
{"title": "Quantity of interest converging with mesh refinement", "xLabel": "h^p (representative cell size)", "yLabel": "drag coefficient C_D", "xRange": [0, 1], "yRange": [0.3, 0.45], "grid": true, "functions": [{"expr": "0.32 + 0.1*x", "label": "Richardson extrapolation to h->0", "color": "#2563eb"}]}
```

```python
import numpy as np

# GCI from three grids (fine, medium, coarse)
phi1, phi2, phi3 = 0.322, 0.335, 0.360   # fine, medium, coarse C_D
r = 2.0                                   # refinement ratio
p = np.log((phi3 - phi2)/(phi2 - phi1)) / np.log(r)   # observed order
eps = (phi2 - phi1)/phi1
GCI = 1.25*abs(eps)/(r**p - 1)
print(f"observed order p={p:.2f}, GCI_fine={GCI*100:.2f}%")
```

**Next:** the full end-to-end CFD workflow in practice.
