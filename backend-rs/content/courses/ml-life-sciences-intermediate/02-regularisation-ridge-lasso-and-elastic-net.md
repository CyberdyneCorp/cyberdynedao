
# Regularisation: ridge, lasso and elastic net

When features outnumber samples, unregularised models overfit. **Regularisation**
adds a penalty on weight size to the loss, shrinking weights toward zero.

**Ridge** ($L_2$) minimises $\sum (y_i - \hat{y}_i)^2 + \lambda \sum_j w_j^2$;
it shrinks all weights smoothly and handles correlated genes well. **Lasso**
($L_1$) penalises $\lambda \sum_j |w_j|$, driving some weights *exactly* to zero
and so performing automatic **feature selection** — invaluable for finding a
small panel of predictive genes. **Elastic net** mixes both, keeping sparsity
while sharing weight across correlated features.

```mermaid
flowchart LR
  LOSS["Fit term + penalty"] --> RIDGE["Ridge L2: shrink all"]
  LOSS --> LASSO["Lasso L1: sparse, selects features"]
  LOSS --> EN["Elastic net: L1 + L2"]
```

The penalty strength $\lambda$ is a hyperparameter chosen by CV. As $\lambda$
grows, coefficient magnitudes shrink toward zero — the **regularisation path**:

```plot
{"title": "Coefficient magnitude vs regularisation strength", "xLabel": "regularisation strength lambda", "yLabel": "coefficient magnitude", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "5*exp(-0.5*x)", "label": "weights shrink toward 0", "color": "#dc2626"}]}
```

Too little $\lambda$ overfits; too much underfits — so the optimal value is found
by minimising cross-validated error.

**Next:** measuring classifier performance honestly.
