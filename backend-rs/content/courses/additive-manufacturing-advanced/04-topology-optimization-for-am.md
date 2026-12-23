
# Topology optimization for AM

**Topology optimization (TO)** finds the material layout that minimizes
**compliance** (maximizes stiffness) for a mass budget — perfect for AM, which
can build the organic, freeform result. The classic **SIMP** (Solid Isotropic
Material with Penalization) method assigns each element a density $x_e \in [0,1]$
and penalizes intermediate values:

$$E_e(x_e) = E_{min} + x_e^{\,p}\,(E_0 - E_{min}), \qquad p \approx 3,$$

minimizing compliance $c = \mathbf{U}^\top \mathbf{K}\,\mathbf{U}$ subject to a
volume fraction $\sum x_e v_e \le V^*$. Sensitivities drive an update; a density
filter avoids checkerboarding.

```mermaid
flowchart LR
  INIT["Initialize densities x_e"] --> FEA["FE solve K U = F"]
  FEA --> SENS["Compliance + sensitivities dc/dx"]
  SENS --> FILT["Density / sensitivity filter"]
  FILT --> UPD["Optimality-criteria update"]
  UPD --> CONV{"Converged?"}
  CONV -- no --> FEA
  CONV -- yes --> RESULT["Optimized layout -> smooth -> print"]
```

The optimizer drives compliance down over iterations, converging to a stiff,
minimal-mass design:

```plot
{"title": "Topology optimization convergence", "xLabel": "iteration", "yLabel": "normalized compliance", "xRange": [0, 25], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)+0.15", "label": "compliance decreases to optimum", "color": "#16a34a"}]}
```

The OC density update used inside the loop:

```python
import numpy as np

def oc_update(x, dc, volfrac, move=0.2):
    # Optimality-criteria update for SIMP topology optimization.
    l1, l2 = 1e-9, 1e9
    while (l2 - l1) / (l1 + l2) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        xnew = np.clip(x * np.sqrt(-dc / lmid), x - move, x + move)
        xnew = np.clip(xnew, 0.0, 1.0)
        if xnew.mean() > volfrac:        # too much material -> raise multiplier
            l1 = lmid
        else:
            l2 = lmid
    return xnew
```

Add **AM-aware constraints** — overhang/self-support filters and minimum
member size — so the result prints without excessive supports.

**Next:** supports, the overhang rule and slicing strategy.
