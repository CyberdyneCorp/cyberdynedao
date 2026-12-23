
# Design of experiments and ML process models

Process windows depend on many coupled parameters, so brute-force trials are
expensive. **Design of experiments (DOE)** — full/fractional factorials,
response-surface and Taguchi designs — extracts the most information from the
fewest runs by varying factors systematically. A second-order **response
surface** fits a quadratic model

$$y = \beta_0 + \sum_i \beta_i x_i + \sum_i \beta_{ii} x_i^2 + \sum_{i<j}\beta_{ij} x_i x_j$$

and locates the optimum analytically. Increasingly, **machine-learning
surrogates** (Gaussian-process regression, gradient boosting) model the
process from experimental + simulation data, and **Bayesian optimisation** picks
the next experiment to run.

```plot
{"title": "Surrogate model converges toward the true optimum", "xLabel": "experiment / iteration", "yLabel": "best objective so far (relative)", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "optimality gap", "color": "#16a34a"}]}
```

```python
import numpy as np
from sklearn.linear_model import LinearRegression
from sklearn.preprocessing import PolynomialFeatures

# DOE: speed and feed (coded -1..+1), measured surface roughness Ra
X = np.array([[-1,-1],[1,-1],[-1,1],[1,1],[0,0],[1,0],[0,1]], float)
Ra = np.array([0.8, 1.4, 1.1, 2.0, 1.0, 1.6, 1.3])
poly = PolynomialFeatures(degree=2, include_bias=False)
Xp = poly.fit_transform(X)
model = LinearRegression().fit(Xp, Ra)
print("R^2 =", round(model.score(Xp, Ra), 3))
# predict roughness at mid speed, low feed
print("Ra pred:", round(model.predict(poly.transform([[0, -1]]))[0], 2))
```

The payoff is a validated, low-cost **process model** that predicts quality,
defines robust operating windows, and feeds closed-loop control.

**Next:** turning it into design rules.
