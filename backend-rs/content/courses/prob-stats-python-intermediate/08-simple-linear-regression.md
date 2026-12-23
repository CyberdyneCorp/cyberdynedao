\
# Simple linear regression

**Linear regression** fits the best straight line $y = \beta_0 + \beta_1 x$
through a cloud of points by **least squares** — minimising the sum of squared
vertical residuals. scipy gives you the slope, intercept, and inference all at
once:

```python
import numpy as np
from scipy import stats

rng = np.random.default_rng(0)
x = rng.uniform(0, 10, 80)
y = 1.0 + 0.8 * x + rng.normal(0, 1.5, 80)       # true slope 0.8, intercept 1.0

res = stats.linregress(x, y)
res.slope, res.intercept      # estimated β₁, β₀
res.rvalue ** 2               # R² — fraction of variance explained
res.pvalue                    # p-value for H0: slope == 0
res.stderr                    # standard error of the slope

# Predict at new points:
y_hat = res.intercept + res.slope * x
```

`numpy.polyfit` gives the same coefficients (handy for higher-degree fits too):

```python
beta1, beta0 = np.polyfit(x, y, deg=1)   # returns [slope, intercept]
poly = np.poly1d([beta1, beta0])         # callable: poly(x) → predictions
```

> **Read the diagnostics.** A small slope p-value means the relationship is
> unlikely to be chance; $R^2$ near 1 means the line explains most of the
> variation. Always plot the **residuals** — they should look like
> structureless noise.

Adjust the intercept $\beta_0$ and slope $\beta_1$ to fit the line over the data:

```plot
{"title": "Least-squares fit: y = β₀ + β₁x over scatter points", "xLabel": "x", "yLabel": "y", "xRange": [-0.5, 10.5], "yRange": [0, 12], "controls": [{"name": "b0", "range": [-2, 4], "value": 1, "label": "intercept β₀"}, {"name": "b1", "range": [0, 1.5], "value": 0.8, "label": "slope β₁"}], "functions": [{"expr": "b0 + b1*x", "label": "fitted line", "color": "#dc2626"}], "points": [{"x": 1, "y": 1.9, "color": "#2563eb", "size": 6}, {"x": 2.5, "y": 3.2, "color": "#2563eb", "size": 6}, {"x": 4, "y": 4.1, "color": "#2563eb", "size": 6}, {"x": 5.5, "y": 5.6, "color": "#2563eb", "size": 6}, {"x": 7, "y": 6.4, "color": "#2563eb", "size": 6}, {"x": 8.5, "y": 8.0, "color": "#2563eb", "size": 6}, {"x": 10, "y": 8.9, "label": "data", "color": "#2563eb", "size": 6}]}
```

**Next:** wrangling messy real-world tables with pandas.
