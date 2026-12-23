
# A first linear QSAR model

The simplest QSAR is **multiple linear regression (MLR)**: model activity as a
weighted sum of descriptors,
$$pIC_{50} = c_0 + c_1 D_1 + c_2 D_2 + \dots + c_n D_n.$$
We fit the coefficients $c_i$ by **least squares**, minimizing the sum of squared
residuals between predicted and observed activity. The coefficients are
interpretable: a positive $c_i$ means increasing that descriptor raises potency.

Fit quality is summarized by the coefficient of determination
$$R^2 = 1 - \frac{\sum (y_i - \hat{y}_i)^2}{\sum (y_i - \bar{y})^2},$$
which lies between 0 and 1; higher is a tighter fit. A good model hugs the
identity line on an observed-vs-predicted plot:

```plot
{"title": "Observed vs predicted activity (ideal model)", "xLabel": "predicted pIC50", "yLabel": "observed pIC50", "xRange": [4, 9], "yRange": [4, 9], "grid": true, "functions": [{"expr": "x", "label": "y = x (perfect)", "color": "#2563eb"}]}
```

A key caution: a high $R^2$ only proves the model *fits* the data it saw, not
that it *predicts* new compounds. With many descriptors and few compounds you can
fit noise — **overfitting**. That is why the next course is all about honest
validation.

```mermaid
flowchart LR
  D["Descriptor matrix X"] --> FIT["Least-squares fit"]
  Y["Activities y"] --> FIT
  FIT --> COEF["Coefficients c_i"]
  COEF --> R2["Report R^2, residuals"]
```

**Next:** test what you have learned.
