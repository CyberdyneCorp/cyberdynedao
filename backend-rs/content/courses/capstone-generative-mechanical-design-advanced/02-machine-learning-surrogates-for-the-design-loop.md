
# Machine-learning surrogates for the design loop

Every optimization iteration and every generative variant needs an FEA solve,
which dominates wall-clock time. A **surrogate model** learns the map
*design parameters -> performance* (compliance, peak stress, mass) from a sampled
dataset, then predicts in milliseconds, enabling rapid exploration and
gradient-free search.

```mermaid
flowchart LR
  DOE["Design of experiments (LHS samples)"] --> SIM["High-fidelity FEA"]
  SIM --> DATA["(params, responses) dataset"]
  DATA --> FIT["Train surrogate (GP / NN)"]
  FIT --> SUR["Fast predictor"]
  SUR --> SEARCH["Optimize / explore cheaply"]
  SEARCH --> CHECK["Validate best on real FEA"]
  CHECK -->|refine| DOE
```

Two workhorses:

- **Gaussian-process (Kriging)** surrogates give a prediction *and* an
  uncertainty, which **Bayesian optimization** exploits via an acquisition
  function (expected improvement) to choose the next expensive FEA wisely.
- **Neural-network** surrogates scale to high-dimensional inputs (full geometry,
  fields) where GPs struggle.

```python
import numpy as np
from sklearn.gaussian_process import GaussianProcessRegressor
from sklearn.gaussian_process.kernels import RBF, ConstantKernel as C

# Toy: predict bracket mass-penalty from two design knobs.
X = np.array([[0.2,0.3],[0.5,0.4],[0.8,0.6],[0.3,0.7],[0.6,0.2]])
y = np.array([1.8, 1.1, 0.7, 1.4, 1.0])             # measured compliance
gp = GaussianProcessRegressor(C(1.0)*RBF(0.3), normalize_y=True).fit(X, y)
mu, sd = gp.predict([[0.55, 0.45]], return_std=True)
print("predicted:", round(mu[0], 2), " +/-", round(sd[0], 2))
```

Surrogates must be **validated** (hold-out R^2, then confirm the chosen design on
real FEA); a confident-but-wrong surrogate is a classic failure mode.

The convergence to a good design accelerates sharply versus brute-force search:

```plot
{"title": "Surrogate-guided search converges faster", "xLabel": "expensive FEA evaluations", "yLabel": "best compliance found (norm.)", "xRange": [0, 25], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "0.2+0.8*exp(-0.4*x)", "label": "Bayesian / surrogate", "color": "#16a34a"}, {"expr": "0.2+0.8*exp(-0.1*x)", "label": "random search", "color": "#dc2626"}]}
```

**Next:** generative neural methods that propose geometry directly.
