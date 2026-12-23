# Uncertainty quantification and decision risk

A point prediction is not enough to spend synthesis budget on; you need to know
how *confident* the model is. **Uncertainty quantification (UQ)** separates
**aleatoric** uncertainty (irreducible assay noise) from **epistemic**
uncertainty (the model not having seen similar chemistry).

Practical tools: **deep ensembles** (variance across independently trained
models), **Monte Carlo dropout**, and **conformal prediction**, which yields
calibrated prediction intervals with a guaranteed coverage rate. Well-calibrated
uncertainty grows for molecules far from the training data — and those should be
explored cautiously or de-prioritized.

```plot
{"title": "Epistemic uncertainty grows away from training data", "xLabel": "distance from training data", "yLabel": "predicted uncertainty", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "uncertainty", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Pred[Prediction] --> UQ[Uncertainty estimate]
  UQ --> Cal{Calibrated + confident?}
  Cal -->|yes| Act[Advance candidate]
  Cal -->|no| Hold[Gather more data]
```

Decisions should weigh predicted value against its uncertainty — a slightly less
potent but well-characterized candidate often beats a high-risk one with a wide
interval.

**Next:** assembling the decision dossier that ends the project.
