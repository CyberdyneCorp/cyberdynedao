# The cost function

To let a computer "fit" automatically, we need a single number that says how
bad the current parameters are. For regression the standard choice is
**Mean Squared Error**: average the squared gap between prediction and truth.

$$ J(w, b) = \frac{1}{n}\sum_{i=1}^{n}\bigl(\hat{y}_i - y_i\bigr)^2,\qquad \hat{y}_i = w x_i + b. $$

Squaring does two things: it makes every error positive (over- and
under-shooting both cost), and it punishes big misses much more than small
ones. Lower $J$ = better fit; **training = minimising $J$**.

Fix $b$ and vary a single weight $w$: the cost traces a **parabola** with one
lowest point — the best $w$. Slide $w$ and watch the cost (red dot) move:

```plot
{"title": "Cost J(w) is a bowl — find the bottom", "xLabel": "weight w", "yLabel": "cost J", "xRange": [-1, 5], "yRange": [0, 10], "controls": [{"name": "w", "range": [-1, 5], "value": 0, "label": "weight w"}], "functions": [{"expr": "(x - 2)^2 + 0.5", "label": "J(w)", "color": "#2563eb"}], "points": [{"xExpr": "w", "yExpr": "(w - 2)^2 + 0.5", "label": "current cost", "color": "#dc2626", "size": 7}]}
```

The minimum here is at $w = 2$. With one parameter you could just scan values.
With millions you can't — you need a method that *walks downhill* using only
the local slope. Enter gradient descent.
