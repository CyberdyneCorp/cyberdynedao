
# Optimality criteria and MMA updates

Given sensitivities and the volume constraint, we need an **update rule**. The
**Optimality Criteria (OC)** method is a fixed-point scheme tailored to single
volume-constrained compliance. Each density is scaled by a factor
$B_e^{\eta}$ where $B_e = -(\partial c/\partial \rho_e)/(\lambda\,\partial V/\partial \rho_e)$,
clipped by a move limit $m$ and the $[0,1]$ bounds:

$$\rho_e^{\text{new}} = \max\!\big(0,\ \rho_e - m,\ \min(1,\ \rho_e + m,\ \rho_e B_e^{\eta})\big).$$

A bisection on the Lagrange multiplier $\lambda$ enforces the volume constraint
each iteration. OC is fast but limited to one constraint; the **Method of Moving
Asymptotes (MMA)** by Svanberg handles many constraints by building a convex
separable subproblem with moving asymptotes around the current point — the workhorse
for industrial topology optimization.

```python
import numpy as np

def oc_update(rho, dc, dv, volfrac, n_el, move=0.2):
    l1, l2 = 0.0, 1e9
    while (l2 - l1) / (l1 + l2 + 1e-12) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        be = np.sqrt(np.maximum(0, -dc / (dv * lmid)))
        rho_new = np.clip(rho * be, np.maximum(0, rho - move),
                          np.minimum(1, rho + move))
        if rho_new.sum() > volfrac * n_el:
            l1 = lmid          # too much material -> raise lambda
        else:
            l2 = lmid
    return rho_new
```

```plot
{"title": "OC volume bisection convergence", "xLabel": "bisection step", "yLabel": "lambda interval width", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.6*x)", "label": "halving each step", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  DC["Sensitivities dc, dv"] --> OC["OC: rho * Be^eta"]
  OC --> BI["Bisect lambda for volume"]
  BI --> MV["Apply move limit + bounds"]
```

**Next:** Heaviside projection for crisp 0/1 boundaries.
