
# Design of experiments and sensitivity

Because each CAD-CAE evaluation is costly, you choose sample points
deliberately — **Design of Experiments (DOE)**. A full factorial grid explodes
as $L^{k}$ for $L$ levels and $k$ factors, so practitioners use **fractional
factorials**, **Latin Hypercube Sampling (LHS)** for space-filling coverage, or
**Sobol** sequences. LHS gives uniform marginal coverage with far fewer points
than a grid.

DOE feeds **sensitivity analysis**: which parameters actually move the response?
**Main-effect** and **Sobol** indices rank factors so you fix the irrelevant ones
and optimize only the influential few. Grid cost grows exponentially while
space-filling designs scale linearly with the budget you set:

```plot
{"title": "Samples needed: full-factorial grid vs space-filling DOE", "xLabel": "number of factors k", "yLabel": "samples (log-ish, relative)", "xRange": [1, 8], "yRange": [0, 260], "grid": true, "functions": [{"expr": "3^x", "label": "full factorial 3^k", "color": "#dc2626"}, {"expr": "20*x", "label": "space-filling (linear budget)", "color": "#16a34a"}]}
```

```python
import numpy as np

rng = np.random.default_rng(0)

def latin_hypercube(n, k, bounds):
    # n space-filling samples over k factors within the given bounds
    cut = np.linspace(0, 1, n + 1)
    u = cut[:-1] + rng.random((n, k)) * (1.0 / n)
    for j in range(k):                       # shuffle each column independently
        u[:, j] = rng.permutation(u[:, j])
    lo, hi = bounds[:, 0], bounds[:, 1]
    return lo + u * (hi - lo)

bounds = np.array([[2.0, 6.0], [5.0, 15.0]])   # thickness, rib height
X = latin_hypercube(12, 2, bounds)
print(X.shape, X.min(axis=0).round(2), X.max(axis=0).round(2))
```

```mermaid
flowchart LR
  DV["Design variables + ranges"] --> DOE["DOE - LHS / Sobol / fractional"]
  DOE --> RUNS["Batch of CAD-CAE runs"]
  RUNS --> SENS["Sensitivity / Sobol indices"]
  SENS --> KEEP["Keep influential factors"]
  KEEP --> NEXT["Reduced design problem"]
```

**Next:** fitting a cheap surrogate so you stop calling the expensive solver.
