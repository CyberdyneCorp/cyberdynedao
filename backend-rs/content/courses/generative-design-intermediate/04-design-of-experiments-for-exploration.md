
# Design of experiments for exploration

Beyond a single topology run, you often have a handful of high-level parameters
(rib count, wall thickness, fillet radius, material) and want to know how each
affects performance. Because each evaluation is a full simulation, you sample the
parameter space deliberately — **Design of Experiments (DOE)**.

A full-factorial grid needs $L^k$ runs for $L$ levels and $k$ factors and explodes
fast. **Latin Hypercube Sampling (LHS)** and **Sobol sequences** are
*space-filling*: they cover the space far better per sample, scaling with your
budget rather than exponentially with $k$.

```plot
{"title": "Runs required: full-factorial grid vs space-filling DOE", "xLabel": "number of factors k", "yLabel": "samples (relative)", "xRange": [1, 8], "yRange": [0, 260], "grid": true, "functions": [{"expr": "3^x", "label": "full factorial 3^k", "color": "#dc2626"}, {"expr": "25*x", "label": "space-filling (linear budget)", "color": "#16a34a"}]}
```

```python
import numpy as np

rng = np.random.default_rng(0)

def latin_hypercube(n, bounds):
    # n space-filling samples; bounds is (k, 2) of [lo, hi]
    k = len(bounds)
    cut = np.linspace(0, 1, n + 1)
    u = cut[:-1] + rng.random((n, k)) * (1.0 / n)
    for j in range(k):                          # de-correlate columns
        u[:, j] = rng.permutation(u[:, j])
    lo, hi = bounds[:, 0], bounds[:, 1]
    return lo + u * (hi - lo)

bounds = np.array([[2.0, 6.0],     # wall thickness (mm)
                   [2.0, 8.0],     # rib count
                   [1.0, 5.0]])    # fillet radius (mm)
X = latin_hypercube(15, bounds)
print(X.shape, X.min(axis=0).round(1), X.max(axis=0).round(1))
```

DOE feeds **sensitivity ranking**: fit a quick linear model and read which factor
moves the response most, so you drop the irrelevant ones and shrink the problem.

```mermaid
flowchart LR
  PARAMS["High-level parameters + ranges"] --> DOE["DOE - LHS / Sobol"]
  DOE --> RUNS["Batch of generative / FEA runs"]
  RUNS --> RANK["Rank factor influence"]
  RANK --> REDUCE["Fix weak factors, keep strong ones"]
  REDUCE --> NEXT["Smaller, focused search"]
```

**Next:** replacing the expensive solver with a cheap surrogate.
