
# Computational cycle optimization

Modern thermodynamic design is computational: couple an accurate **property
library** (CoolProp / REFPROP) to a cycle model, then let an optimizer search
design variables (pressure ratios, reheat pressures, pinch points) against an
objective (efficiency, net power, cost, exergy destruction) subject to
constraints (turbine exit quality, material temperature limits).

```mermaid
flowchart LR
  X[design vars: rp, p_reheat...] --> M[Cycle model + CoolProp]
  M --> F[objective: -eta]
  F --> O[Optimizer SLSQP/GA]
  O -->|update X| X
  O --> S[optimal design]
```

A typical loop maximises efficiency over Brayton pressure ratio with
`scipy.optimize`:

```python
import numpy as np
from scipy.optimize import minimize_scalar

gamma, eta_c, eta_t = 1.4, 0.85, 0.88
T1, T3 = 300.0, 1500.0
cp = 1.005

def neg_eff(rp):
    T2s = T1 * rp**((gamma-1)/gamma)
    T2 = T1 + (T2s - T1)/eta_c            # real compressor
    T4s = T3 * rp**(-(gamma-1)/gamma)
    T4 = T3 - eta_t*(T3 - T4s)            # real turbine
    w_net = cp*(T3 - T4) - cp*(T2 - T1)
    q_in = cp*(T3 - T2)
    return -w_net/q_in if q_in > 0 else 0.0

res = minimize_scalar(neg_eff, bounds=(2, 50), method="bounded")
print(f"optimal rp = {res.x:.1f}, eta = {-res.fun:.3f}")
```

Convergence of such a gradient search is fast and monotone in well-posed cycles:

```plot
{"title": "Optimizer convergence: objective vs iteration", "xLabel": "iteration", "yLabel": "objective gap", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "e^(-0.4 k)", "color": "#16a34a"}]}
```

Beyond gradients: **genetic algorithms** and **Bayesian optimization** handle
non-convex, multi-objective trade-offs (efficiency vs capital cost), and
**surrogate / ML models** replace slow property calls inside the loop. This is
the state of the art in power-plant and ORC (organic Rankine cycle) design.

**Next:** the final check across gas cycles, refrigeration, exergy and
optimization.
