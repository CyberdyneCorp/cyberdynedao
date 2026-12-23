
# Polynomial features and nonlinearity

Many engineering relationships curve: drag rises with the square of velocity, a
beam's deflection scales with $L^3$. We keep the *linear* machinery but enrich the
inputs with **polynomial features** $[1, x, x^2, x^3, \dots]$. The model stays
linear in its parameters, so the same least-squares solver applies.

A cubic deflection curve $\delta = \tfrac{FL^3}{3EI}$ in $x$ (length) bends upward:

```plot
{"title": "Cantilever tip deflection vs length", "xLabel": "length x", "yLabel": "deflection", "xRange": [0, 3], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.37*x^3", "label": "delta ~ x^3", "color": "#16a34a"}]}
```

```python
from sklearn.preprocessing import PolynomialFeatures
from sklearn.pipeline import make_pipeline
from sklearn.linear_model import LinearRegression

model = make_pipeline(PolynomialFeatures(degree=3), LinearRegression())
model.fit(x.reshape(-1, 1), y)
```

The danger: raise the degree too far and the curve wiggles through every noisy
point. Choosing the right complexity is the central tension of ML — the next
lesson on overfitting.

**Next:** the bias-variance trade-off and overfitting.
