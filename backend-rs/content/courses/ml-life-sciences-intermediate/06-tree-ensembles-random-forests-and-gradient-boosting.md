
# Tree ensembles: random forests and gradient boosting

A single **decision tree** splits feature space by recursive yes/no questions; it
is interpretable but unstable. **Ensembles** combine many trees for far better
accuracy and are the default strong baseline on tabular biological data.

**Random forests** train many trees on bootstrap samples with random feature
subsets, then average them — reducing variance through decorrelation. **Gradient
boosting** (XGBoost, LightGBM) instead adds trees **sequentially**, each fitting
the residual errors of the current ensemble, reducing bias.

```mermaid
flowchart TB
  DATA["Training data"] --> RF["Random forest: parallel, bagged trees"]
  DATA --> GB["Gradient boosting: sequential residual trees"]
  RF --> AVG["Average / vote (variance down)"]
  GB --> ADD["Additive correction (bias down)"]
```

Both report **feature importance**, useful for nominating candidate biomarkers
(but not causal proof). Ensemble error falls as trees are added, with strongly
diminishing returns — more trees never overfit a random forest but stop helping:

```plot
{"title": "Ensemble error vs number of trees", "xLabel": "number of trees", "yLabel": "test error", "xRange": [1, 100], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.2 + 0.6/sqrt(x)", "label": "error plateaus", "color": "#dc2626"}]}
```

**Next:** finding structure without labels.
