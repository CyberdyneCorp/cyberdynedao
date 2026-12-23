
# Evaluating models: metrics and residuals

A single number rarely tells the whole story, so engineers report several. For
regression the staples are **RMSE** (in the units of $y$), **MAE** (robust to
outliers), and the **coefficient of determination**

$$R^2 = 1 - \frac{\sum_i (y_i-\hat{y}_i)^2}{\sum_i (y_i-\bar{y})^2},$$

which is the fraction of variance explained ($1.0$ is perfect, $0$ is no better
than predicting the mean).

Just as important is the **residual plot** $r_i = y_i - \hat{y}_i$. Healthy
residuals scatter randomly around zero; a curved or fanning pattern signals a
missing feature or non-constant variance.

```python
from sklearn.metrics import r2_score, mean_absolute_error
import numpy as np

resid = y_te - model.predict(X_te)
print("RMSE:", np.sqrt(np.mean(resid**2)))
print("MAE :", mean_absolute_error(y_te, model.predict(X_te)))
print("R2  :", r2_score(y_te, model.predict(X_te)))
```

```mermaid
flowchart LR
  P["Predictions"] --> R["Residuals r = y - yhat"]
  R --> D{"Pattern?"}
  D -->|random scatter| OK["Model OK"]
  D -->|curve / funnel| FIX["Add feature / transform"]
```

**Next:** check your understanding of ML fundamentals.
