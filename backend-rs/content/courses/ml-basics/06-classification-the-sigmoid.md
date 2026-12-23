# Classification & the sigmoid

For a yes/no question we want a probability in $[0, 1]$, not an unbounded line.
**Logistic regression** runs the linear score $z = w x + b$ through the
**sigmoid**:

$$ \sigma(z) = \frac{1}{1 + e^{-z}}. $$

It squashes any real number into $(0, 1)$: large positive $z\to 1$, large
negative $z\to 0$, and $\sigma(0)=0.5$ — the decision boundary. Slide $w$ to
see how the steepness (confidence) changes:

```plot
{"title": "The sigmoid: σ(w·x) maps scores to probabilities", "xLabel": "x", "yLabel": "P(class = 1)", "xRange": [-8, 8], "yRange": [-0.1, 1.1], "controls": [{"name": "w", "range": [0.2, 3], "value": 1, "label": "weight w"}], "functions": [{"expr": "1/(1 + exp(-w*x))", "label": "σ(w·x)", "color": "#2563eb"}, {"expr": "0.5", "label": "decision = 0.5", "color": "#9ca3af"}]}
```

We predict class 1 when $\sigma(z) > 0.5$ (i.e. $z>0$). Instead of MSE,
classification trains with **cross-entropy** (log loss), which heavily
penalises confident wrong answers — more on that in the Advanced course. The
optimiser is the same gradient descent you just wrote.
