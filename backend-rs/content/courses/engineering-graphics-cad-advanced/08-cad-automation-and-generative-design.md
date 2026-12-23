
# CAD automation and generative design

CAD systems expose **APIs** (SOLIDWORKS API, NX Open, Onshape REST/FeatureScript,
pythonOCC) to script repetitive work — configuration tables, drawing generation,
**design automation**. A parametric model plus a script becomes a *design
generator* that produces a family of parts from a spec.

**Generative design** and **topology optimization** invert the workflow: instead
of drawing geometry then checking it, you state loads, supports and a target, and
the algorithm *computes* the optimal material layout. The classic **SIMP**
(Solid Isotropic Material with Penalization) method assigns each element a density
$\rho_e \in [0,1]$ and minimizes compliance (maximizes stiffness) subject to a
volume fraction:

$$\min_{\rho}\; C(\rho)=\mathbf{U}^{\top}\mathbf{K}(\rho)\,\mathbf{U}
\quad \text{s.t.}\quad \frac{V(\rho)}{V_0}\le f,\;\; 0<\rho_{\min}\le\rho_e\le 1,$$

with element stiffness penalized as $E_e = E_{\min} + \rho_e^{\,p}(E_0-E_{\min})$,
$p \approx 3$, to push densities toward solid/void. Solved by iterative FE +
sensitivity analysis, compliance converges over the iterations:

```plot
{"title": "Topology optimization: compliance vs iteration (convergence)", "xLabel": "iteration", "yLabel": "normalized compliance", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "compliance convergence", "color": "#dc2626"}]}
```

```python
import numpy as np

# One SIMP optimality-criteria density update step (bisection on Lagrange mult.)
def oc_update(x, dc, volfrac, move=0.2):
    l1, l2 = 0.0, 1e9
    while (l2 - l1) / (l1 + l2 + 1e-9) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        xnew = np.clip(x * np.sqrt(-dc / lmid), x - move, x + move)
        xnew = np.clip(xnew, 1e-3, 1.0)
        if xnew.mean() > volfrac:   # too much material -> raise multiplier
            l1 = lmid
        else:
            l2 = lmid
    return xnew

x = np.full(20, 0.4)            # initial densities
dc = -np.linspace(1, 2, 20)    # (toy) compliance sensitivities
print(round(oc_update(x, dc, 0.4).mean(), 3))  # ~0.4 volume fraction held
```

```mermaid
flowchart LR
  SPEC["Loads + supports + volume target"] --> FE["FE solve -> compliance"]
  FE --> SENS["Sensitivity dC/drho"]
  SENS --> UPD["OC / MMA density update"]
  UPD --> FILT["Filter (mesh independence)"]
  FILT -->|"not converged"| FE
  FILT -->|"converged"| GEN["Optimized geometry -> smooth -> CAD"]
```

ML-driven generative tools (Fusion 360 Generative Design, nTop) and surrogate
models now explore thousands of manufacturable candidates against cost, weight
and process constraints.

**Next:** check your understanding of parametric modelling, kernels and generative design.
