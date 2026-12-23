
# Optimality criteria and density filtering

Given sensitivities, how do we update densities? The classic, robust choice is the
**optimality-criteria (OC)** method, a fixed-point update derived from the KKT
conditions. Each element scales by its sensitivity-to-Lagrange-multiplier ratio,
clamped to a move limit $m$:

$$x_e^{\text{new}} = \max\!\Big(x_{\min},\; \max\!\big(x_e - m,\; \min(1,\; \min(x_e + m,\; x_e\, B_e^{\eta}))\big)\Big),\quad B_e = \frac{-\partial c/\partial x_e}{\lambda\,\partial V/\partial x_e}$$

The multiplier $\lambda$ is found by bisection so the volume constraint is met.

Raw SIMP suffers two numerical pathologies: **checkerboarding** (artificial
stiff chequer patterns) and **mesh dependence** (finer meshes give finer, thinner
members). The cure is a **filter** with radius $r_{\min}$ that smooths
sensitivities (or densities) over a neighbourhood, imposing a minimum feature
size:

```mermaid
flowchart LR
  S["Element sensitivities"] --> FILT["Filter radius r_min"]
  FILT --> OC["OC update + bisection on lambda"]
  OC --> CHK{"converged?"}
  CHK -->|no| S
  CHK -->|yes| OUT["Final layout"]
```

```python
import numpy as np

def oc_update(x, dc, volfrac, move=0.2):
    # One optimality-criteria step; bisection enforces volume fraction.
    l1, l2 = 1e-9, 1e9
    while (l2 - l1) / (l1 + l2) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        xnew = np.clip(x * np.sqrt(-dc / lmid), x - move, x + move)
        xnew = np.clip(xnew, 1e-3, 1.0)
        l1, l2 = (lmid, l2) if xnew.mean() > volfrac else (l1, lmid)
    return xnew
```

This OC + filter loop is the heart of Sigmund's famous 99-line MATLAB code.

**Next:** validating a candidate with linear static FEA.
