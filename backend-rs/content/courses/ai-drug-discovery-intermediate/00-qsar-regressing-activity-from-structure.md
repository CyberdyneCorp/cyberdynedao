# QSAR: regressing activity from structure

**Quantitative Structure-Activity Relationship** modeling assumes a molecule's
activity is a function of its structure: $y = f(\mathbf{x}) + \varepsilon$, where
$\mathbf{x}$ is a descriptor or fingerprint vector and $y$ is typically
$pIC_{50}$. The earliest QSAR (Hansch analysis) used linear models in
lipophilicity and electronic terms; modern QSAR uses random forests, gradient
boosting and neural nets.

A regression model is trained by minimizing mean squared error,

$$\text{MSE} = \frac{1}{n}\sum_{i=1}^{n}\left(y_i - \hat{y}_i\right)^2$$

and reported with $R^2$ on a held-out set. Crucially, performance improves with
data but saturates — and is bounded by experimental noise in the assay.

```plot
{"title": "QSAR skill saturates with data", "xLabel": "compounds (x100)", "yLabel": "R squared", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "R^2", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  S[Structures] --> X[Descriptors / ECFP]
  X --> T[Train regressor]
  T --> P[Predict pIC50]
  P --> V[Validate on held-out set]
```

**Next:** how to validate a QSAR model honestly.
