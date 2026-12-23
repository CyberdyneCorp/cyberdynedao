# Building the QSAR activity model

With a curated dataset and representations in hand, the first model predicts
activity from structure — **Quantitative Structure-Activity Relationship
(QSAR)**. You learn a function $y = f(\mathbf{x}) + \varepsilon$ where
$\mathbf{x}$ is an ECFP fingerprint (or descriptor vector) and $y$ is
$pIC_{50}$.

Start with a strong, fast baseline: a **random forest** or **gradient boosting**
(XGBoost, LightGBM) on ECFP. These dominate small-to-medium chemical datasets
and are hard to beat without far more data. Training minimizes mean squared
error,

$$\text{MSE} = \frac{1}{n}\sum_{i=1}^{n}\left(y_i - \hat{y}_i\right)^2$$

```mermaid
flowchart LR
  S[Curated structures] --> X[ECFP / descriptors]
  X --> RF[Random forest / XGBoost]
  RF --> P[Predict pIC50]
  P --> M[Metrics: R^2, RMSE]
```

Predictive skill rises with data then saturates, bounded by assay noise — a key
expectation to set before you over-engineer the model.

```plot
{"title": "QSAR R-squared saturates with data", "xLabel": "compounds (x100)", "yLabel": "R squared", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "R^2", "color": "#2563eb"}]}
```

**Next:** validating that model without fooling yourself.
