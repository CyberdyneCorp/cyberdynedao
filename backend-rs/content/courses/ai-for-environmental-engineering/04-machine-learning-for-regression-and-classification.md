# Machine learning for regression and classification

Most environmental ML falls into two supervised tasks. **Regression**
predicts a continuous number - a BOD concentration, a PM2.5 level, a
streamflow in cubic metres per second. **Classification** predicts a
category - "is this water potable?", "is this a flood pixel?", "is this
sensor faulty?". The method you reach for depends on which of these you
have framed.

Common workhorses, roughly in order of complexity:

- **Linear and logistic regression** - simple, interpretable baselines.
  Always start here; a fancy model that cannot beat linear regression is
  telling you something.
- **Decision trees** - human-readable if-then splits.
- **Random forests and gradient boosting** (XGBoost, LightGBM) - ensembles
  of trees, the reliable default for tabular environmental data.
- **Neural networks** - powerful for images and sequences, data-hungry and
  harder to interpret.

The non-negotiable discipline is **honest validation**. You split data
into **train** and **test** sets, fit only on train, and judge on the
unseen test set. For regression you report **RMSE** or **MAE**; for
classification, **precision** and **recall** (accuracy alone lies when
classes are imbalanced - and environmental events like spills are rare).

A worked regression example predicting dissolved oxygen from routine
parameters:

```python
from sklearn.ensemble import RandomForestRegressor
from sklearn.model_selection import train_test_split
from sklearn.metrics import mean_absolute_error

X = df[["temperature", "bod", "nitrate", "flow"]]
y = df["dissolved_oxygen"]

X_tr, X_te, y_tr, y_te = train_test_split(X, y, test_size=0.2, random_state=0)
model = RandomForestRegressor(n_estimators=300).fit(X_tr, y_tr)

pred = model.predict(X_te)
print("MAE:", mean_absolute_error(y_te, pred), "mg/L")
```

Two failure modes to internalize. **Overfitting**: the model memorizes the
training data (great on train, poor on test) - use simpler models, more
data, or regularization. **Data leakage**: a feature secretly contains the
answer (predicting a lab result from a field kit that measured the same
thing) - it looks brilliant in testing and fails in production.

```mermaid
graph TD
    DATA["Labeled data"] --> SPLIT["Train test split"]
    SPLIT --> TRAIN["Fit on train only"]
    TRAIN --> EVAL["Evaluate on unseen test"]
    EVAL --> REG["Regression uses RMSE or MAE"]
    EVAL --> CLS["Classification precision and recall"]
    EVAL --> CHECK["Watch for overfitting and leakage"]
```

Remember: start simple, validate on unseen data, and choose the metric
that matches the decision - a missed spill costs far more than a false
alarm, so recall may matter more than accuracy.
