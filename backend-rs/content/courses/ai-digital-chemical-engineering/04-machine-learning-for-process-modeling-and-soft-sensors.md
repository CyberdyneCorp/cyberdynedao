# Machine learning for process modeling and soft sensors

Chemical engineers have always built models. **First-principles** (or
**white-box**) models come from mass and energy balances, thermodynamics
and kinetics - the equations in Aspen Plus or a reactor design. **Data-
driven** (**black-box**) models learn input-output relationships from
historian data. **Hybrid** (**grey-box**) models combine the two: physics
where you trust it, ML for the messy residual.

A flagship application is the **soft sensor** (or **inferential
sensor**). Some quality variables - product composition, a polymer's melt
index, an impurity in ppm - are measured only by a slow, expensive lab
assay or an unreliable online analyzer. A soft sensor **predicts** that
hard-to-measure variable in real time from easy-to-measure ones
(temperatures, pressures, flows), so control can act every second instead
of every hour.

A soft sensor with a gradient-boosted model:

```python
from sklearn.ensemble import GradientBoostingRegressor
from sklearn.model_selection import TimeSeriesSplit
import numpy as np

# X: fast process tags (T, P, flows, reflux ...); y: lab product purity
model = GradientBoostingRegressor(n_estimators=300, max_depth=3)

# honest validation: expanding time-ordered folds, never a random shuffle
cv = TimeSeriesSplit(n_splits=5)
scores = []
for tr, te in cv.split(X):
    model.fit(X[tr], y[tr])
    pred = model.predict(X[te])
    scores.append(np.sqrt(np.mean((pred - y[te]) ** 2)))   # RMSE
print("cross-validated RMSE:", np.mean(scores))
```

Classic process choices: **PLS** (partial least squares) and **PCR** for
correlated spectral or many-tag data; tree ensembles (**random forest**,
**gradient boosting**) for tabular nonlinearity; neural nets when data is
plentiful. Beyond accuracy, an industrial soft sensor needs:

- **Robustness to drift** - fouling, catalyst aging and sensor drift move
  the process; models need monitoring and periodic retraining.
- **Extrapolation awareness** - warn when inputs fall outside the training
  region instead of guessing confidently.
- **Interpretability** - engineers must trust it; feature importance and
  physical sanity matter for acceptance.

```mermaid
graph LR
    PHYS["First principles physics"] --> HYB["Hybrid grey box model"]
    DATA["Historian data"] --> HYB
    HYB --> SS["Soft sensor prediction"]
    SS --> CTRL["Real time control and monitoring"]
    DRIFT["Process drift"] --> RETRAIN["Monitor and retrain"]
    RETRAIN --> HYB
```

Remember: ML does not replace the engineering model - it fills the gaps.
Soft sensors turn a slow lab number into a live signal you can control on.
