# Steepest ascent & descent

Since $\nabla f$ points uphill, to **maximise** $f$ you step along $+\nabla f$; to **minimise** (a loss, an energy, an error) you step along $-\nabla f$. That is **gradient descent**, the workhorse of optimisation and machine learning.

$$\vec x_{n+1} = \vec x_n - \eta\,\nabla f(\vec x_n).$$

Press **Play**: the point rolls down the slope, always heading in the locally steepest-downhill direction, and settles at the minimum:

```plot
{"title": "Steepest descent: follow −∇f to the minimum", "xLabel": "x", "yLabel": "f(x)", "xRange": [-3, 3], "yRange": [0, 9], "animate": {"param": "t", "range": [0, 3], "label": "steps"}, "functions": [{"expr": "x^2", "label": "f", "color": "#2563eb"}], "points": [{"xExpr": "2.5*exp(-2*t)", "yExpr": "(2.5*exp(-2*t))^2", "color": "#dc2626", "size": 7, "trail": true}]}
```

The step size $\eta$ matters: too small is slow, too large overshoots — the same trade-off you saw in Numerical Methods.

**Next:** test what you've learned.