
# Regularisation: ridge and lasso

When features are many or correlated, ordinary least squares overfits and produces
huge, unstable coefficients. **Regularisation** adds a penalty on coefficient size.
**Ridge** ($L_2$) shrinks coefficients smoothly:

$$\min_{\boldsymbol{\theta}} \; \|\mathbf{y}-\mathbf{X}\boldsymbol{\theta}\|^2 + \lambda\|\boldsymbol{\theta}\|_2^2,$$

while **lasso** ($L_1$) drives some coefficients to exactly zero, performing
feature selection. The strength $\lambda$ trades fit against simplicity; as
$\lambda$ grows, validation error first improves then worsens:

```plot
{"title": "Validation error vs regularisation strength", "xLabel": "log10 lambda", "yLabel": "validation error", "xRange": [-3, 3], "yRange": [0, 4], "grid": true, "functions": [{"expr": "0.4*(x+0.5)^2 + 0.6", "label": "error vs log lambda", "color": "#dc2626"}]}
```

```python
from sklearn.linear_model import RidgeCV, LassoCV
import numpy as np

alphas = np.logspace(-3, 3, 50)
ridge = RidgeCV(alphas=alphas).fit(X_tr, y_tr)
lasso = LassoCV(alphas=alphas, max_iter=10000).fit(X_tr, y_tr)
print("ridge alpha:", ridge.alpha_, " lasso nonzeros:", (lasso.coef_ != 0).sum())
```

Pick $\lambda$ by cross-validation, never by eye on the training fit.

**Next:** building informative features and reducing dimensions.
