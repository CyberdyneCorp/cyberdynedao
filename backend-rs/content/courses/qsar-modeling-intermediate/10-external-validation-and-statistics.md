
# External validation and statistics

Cross-validation can still be optimistic. The **gold standard** is **external
validation**: set aside a **test set** that never touches model building (training,
feature selection or hyperparameter tuning), then measure prediction on it. The
external metric is usually $R^2_{ext}$ (sometimes written $Q^2_{F1/F2/F3}$ in the
OECD-aligned literature).

A trustworthy model satisfies several criteria together — not just one number.
Tropsha's widely used thresholds require $q^2 > 0.5$ and external $R^2 > 0.6$,
with the regression of observed vs predicted passing through the origin (slope
$k$ near 1). Always report error in original units too: the **root mean square
error (RMSE)**
$$RMSE = \sqrt{\frac{1}{n}\sum (y_i - \hat{y}_i)^2}$$
tells you the typical prediction error in pIC50 units, which RMSE shrinks toward
zero as predictions improve.

```plot
{"title": "External RMSE falls as the model improves", "xLabel": "model quality index", "yLabel": "external RMSE (pIC50)", "xRange": [0, 10], "yRange": [0, 1.6], "grid": true, "functions": [{"expr": "1.5*exp(-0.4*x)", "label": "RMSE", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  ALL["Full dataset"] --> SPLIT["Train / external test split"]
  SPLIT --> BUILD["Build model on train only"]
  BUILD --> EXT["Predict external test"]
  EXT --> CRIT["Check q^2 > 0.5, R2_ext > 0.6, slope ~ 1, RMSE"]
```

**Next:** test what you have learned.
