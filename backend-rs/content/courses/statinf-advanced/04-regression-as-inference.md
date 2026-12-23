# Regression as inference

**Linear regression** fits $y = \beta_0 + \beta_1 x$ by least squares — but it is
also *inference*: each coefficient $\beta$ comes with a standard error, a
confidence interval and a p-value (is this slope really non-zero?). $R^2$ reports
the fraction of variance explained, and the **residuals** should look like
structureless noise. Fit the line to the data:

```plot
{"title": "Regression: fit y = β₀ + β₁x, then judge the residuals", "xLabel": "x", "yLabel": "y", "xRange": [-0.5, 5.5], "yRange": [0, 8], "controls": [{"name": "b0", "range": [-1, 3], "value": 1, "label": "intercept β₀"}, {"name": "b1", "range": [0, 2], "value": 1, "label": "slope β₁"}], "functions": [{"expr": "b0 + b1*x", "label": "fit", "color": "#dc2626"}], "series": [{"points": [[0, 1.1], [1, 1.9], [2, 3.2], [3, 3.8], [4, 5.3], [5, 5.9]], "label": "data", "color": "#2563eb"}], "points": [{"x": 0, "y": 1.1, "color": "#2563eb", "size": 6}, {"x": 1, "y": 1.9, "color": "#2563eb", "size": 6}, {"x": 2, "y": 3.2, "color": "#2563eb", "size": 6}, {"x": 3, "y": 3.8, "color": "#2563eb", "size": 6}, {"x": 4, "y": 5.3, "color": "#2563eb", "size": 6}, {"x": 5, "y": 5.9, "color": "#2563eb", "size": 6}]}
```

Multiple regression, logistic regression (for yes/no outcomes) and regularised
variants (ridge/lasso) extend this — the boundary where classical statistics
becomes machine learning.

**Next:** resampling and the bias-variance trade-off.
