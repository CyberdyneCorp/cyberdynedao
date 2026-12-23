
# Overfitting, bias and variance

A model that is too simple **underfits** (high bias): it misses real structure. A
model that is too flexible **overfits** (high variance): it memorises noise and
fails on new data. Total expected error decomposes as

$$\mathbb{E}[(y-\hat{y})^2] = \text{bias}^2 + \text{variance} + \sigma^2_{\text{noise}},$$

and the sweet spot minimises the sum. Plotting error against model complexity, the
training error keeps falling while the validation error turns back up:

```plot
{"title": "Validation error vs model complexity", "xLabel": "complexity (poly degree)", "yLabel": "error", "xRange": [1, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "0.3*(x-5)^2 + 0.5", "label": "validation error (U-shape)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  L["Too simple"] --> B["High bias - underfit"]
  R["Too complex"] --> V["High variance - overfit"]
  B --> S["Sweet spot: tune on validation"]
  V --> S
```

Defences: hold out a validation set, use **cross-validation**, add
**regularisation** (penalise large coefficients), and prefer the simplest model
that explains the data — Occam's razor for engineers.

**Next:** measuring how good a model really is.
