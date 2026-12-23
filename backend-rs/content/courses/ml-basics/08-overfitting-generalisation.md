# Overfitting & generalisation

A model that nails the training data but flops on new data has **overfit** —
it memorised noise instead of learning the pattern. The opposite,
**underfitting**, is too simple to capture the trend at all. We want the
sweet spot in between.

The tell-tale picture: as model complexity grows, **training error** keeps
falling, but **validation error** (on held-out data) falls, bottoms out, then
rises. The gap between the two curves is overfitting:

```plot
{"title": "Training vs validation error", "xLabel": "model complexity", "yLabel": "error", "xRange": [0, 8], "yRange": [0, 1.2], "functions": [{"expr": "exp(-0.5*x) + 0.05", "label": "training error", "color": "#16a34a"}, {"expr": "exp(-0.5*x) + 0.05 + 0.03*(x - 3)^2", "label": "validation error", "color": "#dc2626"}]}
```

**How we control it**

- **Train/validation/test split** — tune on validation, report on test (used
  exactly once).
- **More data** — the most reliable cure.
- **Regularisation** — penalise large weights so the model stays simple.
- **Early stopping** — stop training when validation error starts rising.
- **Cross-validation** — average over several splits for a stabler estimate.

Keep this mantra: *we don't care about training accuracy; we care about
performance on data the model has never seen.*
