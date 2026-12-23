
# Surrogate models and response surfaces

A **surrogate** (metamodel) approximates the expensive function $f(\mathbf{x})$
from a handful of DOE evaluations, so further design exploration costs almost
nothing. The simplest is a **response surface** — a polynomial fit, e.g. a
quadratic

$$\hat{y}(\mathbf{x}) = \beta_0 + \sum_i \beta_i x_i + \sum_{i\le j} \beta_{ij} x_i x_j.$$

More powerful is **Kriging / Gaussian-process regression (GPR)**, which
interpolates the samples *and* returns a predictive variance — an uncertainty
estimate that drives smart sampling. Surrogate accuracy improves as training
points are added, with prediction error falling roughly as a power of the sample
count:

```plot
{"title": "Surrogate prediction error vs training samples", "xLabel": "training samples", "yLabel": "RMSE (relative)", "xRange": [4, 60], "yRange": [0, 1], "grid": true, "functions": [{"expr": "2/sqrt(x)", "label": "error ~ 1/sqrt(n)", "color": "#16a34a"}]}
```

```python
import numpy as np

# Least-squares quadratic response surface for one factor (extends to many)
x = np.array([2.0, 3.0, 4.0, 5.0, 6.0])             # design variable
y = np.array([41.0, 30.0, 25.0, 27.0, 36.0])        # solver response

A = np.column_stack([np.ones_like(x), x, x**2])     # [1, x, x^2]
beta, *_ = np.linalg.lstsq(A, y, rcond=None)
x_opt = -beta[1] / (2 * beta[2])                    # vertex of the parabola
print(beta.round(3), round(x_opt, 2))               # fitted RSM + its minimizer
```

The payoff: optimize on the surrogate (milliseconds per evaluation), then verify
the predicted optimum with one true solver run. **Adaptive sampling** — adding
points where the GP variance or the expected improvement is largest — refines the
surrogate only where it matters.

```mermaid
flowchart LR
  DOE["DOE samples"] --> FIT["Fit surrogate - RSM / Kriging"]
  FIT --> OPTM["Optimize on surrogate (cheap)"]
  OPTM --> VERIFY["Verify with true solver"]
  VERIFY -->|"add point where uncertain"| FIT
  VERIFY -->|"converged"| OUT["Optimal design"]
```

**Next:** the optimization algorithms that search the design space.
