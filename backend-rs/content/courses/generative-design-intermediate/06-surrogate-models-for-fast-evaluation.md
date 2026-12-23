
# Surrogate models for fast evaluation

Each generative or FEA evaluation is expensive — seconds to hours. A
**surrogate** (metamodel) learns the mapping $\mathbf{x}\mapsto y$ from a modest
DOE sample, then predicts new points in microseconds, so you can explore and
optimize almost for free.

The simplest is a **polynomial response surface**, e.g. a quadratic

$$\hat{y}(\mathbf{x}) = \beta_0 + \sum_i \beta_i x_i + \sum_{i\le j}\beta_{ij} x_i x_j.$$

More capable is **Kriging / Gaussian-process regression**, which interpolates the
data *and* returns a predictive variance — an uncertainty that tells you where the
model is least trustworthy. Surrogate error falls as you add training points,
roughly as $1/\sqrt{n}$:

```plot
{"title": "Surrogate prediction error vs training samples", "xLabel": "training samples n", "yLabel": "RMSE (relative)", "xRange": [4, 60], "yRange": [0, 1], "grid": true, "functions": [{"expr": "2/sqrt(x)", "label": "RMSE ~ 1/sqrt(n)", "color": "#16a34a"}]}
```

```python
import numpy as np

# Quadratic response surface fit by least squares, then its minimizer
x = np.array([2.0, 3.0, 4.0, 5.0, 6.0])          # wall thickness (mm)
y = np.array([8.2, 5.1, 4.0, 4.4, 6.1])          # mass*compliance proxy

A = np.column_stack([np.ones_like(x), x, x**2])  # [1, x, x^2]
beta, *_ = np.linalg.lstsq(A, y, rcond=None)
x_opt = -beta[1] / (2 * beta[2])                 # vertex of the parabola
print(beta.round(3), "optimum at x =", round(x_opt, 2))
```

The workflow: sample with DOE, fit the surrogate, optimize on it (instant), then
**verify** the predicted optimum with one true solver run. **Adaptive sampling**
adds new points where the Gaussian-process variance — or the *expected
improvement* — is largest, refining the model only where it matters.

```mermaid
flowchart LR
  DOE["DOE samples"] --> FIT["Fit surrogate - RSM / Kriging"]
  FIT --> OPT["Optimize on surrogate (instant)"]
  OPT --> VERIFY["Verify with true solver"]
  VERIFY -->|"add point where uncertain"| FIT
  VERIFY -->|"converged"| OUT["Best design"]
```

**Next:** optimizing several conflicting objectives at once.
