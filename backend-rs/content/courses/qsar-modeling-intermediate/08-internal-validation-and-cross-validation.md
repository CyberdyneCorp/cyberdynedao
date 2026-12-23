
# Internal validation and cross-validation

A high training $R^2$ proves nothing about prediction. **Internal validation**
estimates predictive power using only the training set. The standard tool is
**k-fold cross-validation**: split the data into k parts, train on k-1 and predict
the held-out part, rotate, and aggregate. **Leave-one-out (LOO)** is the extreme
$k=n$ case.

The cross-validated metric is $q^2$ (often $Q^2$):
$$q^2 = 1 - \frac{\sum (y_i - \hat{y}_{i,\,\text{pred}})^2}{\sum (y_i - \bar{y})^2},$$
computed from *predictions made on held-out points*. A model is generally
considered acceptable only when $q^2 > 0.5$; the gap between $R^2$ and $q^2$
exposes overfitting — a large gap is a red flag.

```plot
{"title": "R^2 keeps rising while q^2 turns down (overfitting)", "xLabel": "model complexity", "yLabel": "score", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - exp(-0.4*x)", "label": "R^2 (fit)", "color": "#2563eb"}, {"expr": "exp(-0.12*(x-4)^2)", "label": "q^2 (predictive)", "color": "#dc2626"}]}
```

Robustness is further checked with **y-randomization** (Y-scrambling): permute the
activities, refit, and confirm the scrambled models are much worse — otherwise the
original fit was chance correlation.

```mermaid
flowchart LR
  DATA["Training set"] --> KF["k-fold split"]
  KF --> CV["Predict held-out folds"]
  CV --> Q2["q^2 > 0.5?"]
  Q2 --> YR["y-randomization sanity check"]
```

**Next:** the gold standard — external validation on truly unseen compounds.
