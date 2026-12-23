# Validation, splits and applicability domain

The fastest way to fool yourself is a **random train/test split**. Real
projects ask a model to predict *novel* chemistry, so honest validation uses a
**scaffold split** (Bemis-Murcko scaffolds): molecules sharing a core go to the
same fold, forcing the model to generalize across chemical series.

Always beware **data leakage**: near-duplicate molecules, or normalizing using
test-set statistics, inflate scores. Use **cross-validation** for small sets:

$$\text{CV error} = \frac{1}{k}\sum_{j=1}^{k}\text{MSE}_j$$

A model is only trustworthy inside its **applicability domain** — the region of
chemical space close to its training data. Predictions for molecules far from
any training point (low Tanimoto similarity) should be flagged as unreliable.

```plot
{"title": "Confidence falls outside the applicability domain", "xLabel": "distance from training data", "yLabel": "prediction reliability", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "reliability", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  D[Dataset] --> SC[Scaffold split]
  SC --> TR[Train]
  SC --> TE[Test on unseen scaffolds]
  TE --> AD{Inside applicability domain?}
  AD -->|Yes| Trust[Trust prediction]
  AD -->|No| Flag[Flag uncertain]
```

**Next:** learning the representation itself with graph neural networks.
