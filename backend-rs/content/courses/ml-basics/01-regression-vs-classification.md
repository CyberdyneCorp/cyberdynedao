# Regression vs classification

Both are supervised — the difference is the **output**.

- **Regression** predicts a continuous number: house price, temperature,
  tomorrow's demand.
- **Classification** predicts a discrete label: spam / not-spam, which digit,
  which species.

The simplest model of all is a **straight line**, $\hat{y} = w x + b$, with a
**slope** $w$ and an **intercept** $b$. "Learning" here means choosing $w$ and
$b$ so the line passes as close as possible to the data. Drag the sliders and
try to fit the cloud of points by eye:

```plot
{"title": "Fit a line: ŷ = w·x + b", "xLabel": "x", "yLabel": "y", "xRange": [0, 10], "yRange": [0, 12], "controls": [{"name": "w", "range": [-1, 3], "value": 0.5, "label": "slope w"}, {"name": "b", "range": [-2, 6], "value": 1, "label": "intercept b"}], "functions": [{"expr": "w*x + b", "label": "ŷ = w·x + b", "color": "#2563eb"}], "points": [{"x": 1, "y": 2.1, "color": "#dc2626"}, {"x": 3, "y": 3.9, "color": "#dc2626"}, {"x": 5, "y": 6.2, "color": "#dc2626"}, {"x": 7, "y": 7.8, "color": "#dc2626"}, {"x": 9, "y": 10.1, "color": "#dc2626"}]}
```

Doing this by eye is fine for one line. With thousands of parameters we need a
way to **measure** how wrong a fit is, and an automatic way to improve it.
That's the next two lessons: the **cost function** and **gradient descent**.
