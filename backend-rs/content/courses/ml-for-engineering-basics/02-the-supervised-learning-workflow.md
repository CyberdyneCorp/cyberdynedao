
# The supervised learning workflow

Every supervised project follows the same loop: collect labelled data, split it,
choose a model, fit by minimising a **loss**, then evaluate on data the model has
never seen. The objective for regression is usually the mean squared error

$$\text{MSE} = \frac{1}{n}\sum_{i=1}^{n}\bigl(y_i - \hat{y}_i\bigr)^2,$$

where $\hat{y}_i = f(\mathbf{x}_i;\boldsymbol{\theta})$ is the prediction and
$\boldsymbol{\theta}$ the parameters tuned during training.

```mermaid
flowchart LR
  C["Collect data (x, y)"] --> S["Split: train / val / test"]
  S --> M["Choose model + loss"]
  M --> F["Fit theta on train"]
  F --> V["Tune on validation"]
  V --> E["Report on held-out test"]
```

The cardinal rule: **never report performance on data used to fit or tune.** The
held-out test set is your only honest estimate of how the model generalises.

```python
from sklearn.model_selection import train_test_split
from sklearn.linear_model import LinearRegression
from sklearn.metrics import mean_squared_error

X_tr, X_te, y_tr, y_te = train_test_split(X, y, test_size=0.2, random_state=0)
model = LinearRegression().fit(X_tr, y_tr)
print("test MSE:", mean_squared_error(y_te, model.predict(X_te)))
```

**Next:** the simplest learner — linear regression.
