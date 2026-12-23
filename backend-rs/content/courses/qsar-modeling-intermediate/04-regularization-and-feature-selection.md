
# Regularization and feature selection

Another way to control too-many-descriptors is to **penalize** large coefficients.
**Ridge regression** adds an $L_2$ penalty $\lambda\sum c_j^2$ to the least-squares
loss, shrinking coefficients toward zero and stabilizing the fit. **Lasso** uses
an $L_1$ penalty $\lambda\sum |c_j|$, which drives many coefficients exactly to
zero — performing **feature selection** automatically. **Elastic net** blends
both penalties.

The penalty strength $\lambda$ controls the bias-variance trade-off. As $\lambda$
grows, training error rises (more bias) but the model generalizes better up to a
point; tune $\lambda$ by cross-validation. The hallmark U-shaped test-error curve:

```plot
{"title": "Test error vs regularization strength", "xLabel": "log lambda", "yLabel": "prediction error", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "0.2 + 0.08*(x-5)^2", "label": "test error", "color": "#dc2626"}]}
```

Explicit selection methods — stepwise regression, genetic algorithms, recursive
feature elimination — search descriptor subsets directly. The goal is a
*parsimonious* model: the fewest interpretable descriptors that predict well, with
a sensible compounds-to-descriptors ratio (a common rule of thumb is at least 5
compounds per descriptor).

```mermaid
flowchart TB
  MANY["Many descriptors"] --> RIDGE["Ridge (L2): shrink"]
  MANY --> LASSO["Lasso (L1): shrink + select"]
  MANY --> WRAP["Wrapper: GA, RFE, stepwise"]
  RIDGE --> CV["Tune by cross-validation"]
  LASSO --> CV
  WRAP --> CV
```

**Next:** when straight lines are not enough — nonlinear and ML models.
