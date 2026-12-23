# Validating the model honestly

The easiest way to ship a useless model is a **random train/test split**. Your
project must predict *novel* chemistry, so validate with a **scaffold split**
(Bemis-Murcko frameworks): molecules sharing a core go to the same fold, forcing
generalization across series.

Guard against **data leakage** — near-duplicate molecules straddling the split,
or scaling features with test-set statistics, both inflate scores. For small
sets use $k$-fold cross-validation:

$$\text{CV error} = \frac{1}{k}\sum_{j=1}^{k}\text{MSE}_j$$

A prediction is only trustworthy inside the **applicability domain** — the
region of chemical space near training data. Flag predictions for molecules with
low Tanimoto similarity to anything seen.

```mermaid
flowchart LR
  D[Dataset] --> SC[Scaffold split]
  SC --> TR[Train]
  SC --> TE[Test on unseen scaffolds]
  TE --> AD{Inside applicability domain?}
  AD -->|yes| Trust[Trust prediction]
  AD -->|no| Flag[Flag uncertain]
```

```plot
{"title": "Reliability falls outside the applicability domain", "xLabel": "distance from training data", "yLabel": "reliability", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "reliability", "color": "#dc2626"}]}
```

**Next:** using the validated model to screen a large library.
