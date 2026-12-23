
# Robust and reliability-based design optimization

A deterministic optimum often sits right on a constraint — perfect on paper, fragile
in reality, because manufacturing tolerances and loads vary. Two complementary
philosophies handle this. **Robust Design Optimization (RDO)** seeks designs whose
performance is *insensitive* to variation, typically minimizing a blend of the mean
and standard deviation of the response:

$$\min_{\mathbf{x}}\; \mu_f(\mathbf{x}) + k\,\sigma_f(\mathbf{x}).$$

**Reliability-Based Design Optimization (RBDO)** instead enforces that the
probability of constraint violation stays below a target — a chance constraint
$P[g(\mathbf{x},\mathbf{u}) > 0] \le P_f$, often evaluated with FORM/SORM or Monte
Carlo. The result is a design pulled *back* from the deterministic boundary by a
safety margin sized to the actual scatter, not a blanket factor of safety.

```mermaid
flowchart LR
  U["Uncertain inputs (tolerances, loads)"] --> P["Propagate uncertainty"]
  P --> M["Mean & variance of response"]
  M --> RDO["RDO: minimize mu + k*sigma"]
  P --> RB["Reliability: P[g>0] <= Pf"]
  RDO --> S["Robust / reliable optimum"]
  RB --> S
```

```python
import numpy as np
rng = np.random.default_rng(0)
def robust_objective(x, k=2.0, n=10000):
    # x is the nominal design; manufacturing adds Gaussian noise.
    samples = x + rng.normal(0, 0.1, n)
    f = (samples - 1.0)**2
    return f.mean() + k * f.std()          # penalize variability
```

A flat-bottomed (robust) optimum tolerates input scatter far better than a sharp
deterministic one, even if its nominal value is slightly worse.

```plot
{"title": "Sharp vs robust optimum under input scatter", "xLabel": "design x", "yLabel": "objective", "xRange": [-2, 4], "yRange": [0, 5], "grid": true, "functions": [{"expr": "4*(x-1)^2", "label": "sharp optimum", "color": "#dc2626"}, {"expr": "0.6*(x-1)^2 + 0.5", "label": "robust (flat) optimum", "color": "#16a34a"}]}
```

**Next:** letting the structure itself be the variable — topology optimization.
