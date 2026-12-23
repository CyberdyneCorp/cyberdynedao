
# Linear regression on engineering data

Linear regression fits $\hat{y} = \theta_0 + \theta_1 x$ (or
$\hat{y} = \mathbf{X}\boldsymbol{\theta}$ in matrix form) by minimising squared
error. It has a closed-form **normal-equation** solution

$$\boldsymbol{\theta} = (\mathbf{X}^{\top}\mathbf{X})^{-1}\mathbf{X}^{\top}\mathbf{y},$$

which is exactly how the elastic region of a stress-strain test recovers Young's
modulus $E$ as the slope. Below, a material with $E$-like slope of 200 (units
scaled) gives a straight line until yielding:

```plot
{"title": "Linear fit of elastic stress-strain", "xLabel": "strain x", "yLabel": "stress y", "xRange": [0, 2], "yRange": [0, 400], "grid": true, "functions": [{"expr": "200*x", "label": "fit: y = 200 x", "color": "#2563eb"}]}
```

Compute the fit directly with NumPy:

```python
import numpy as np
X = np.column_stack([np.ones_like(x), x])      # design matrix [1, x]
theta = np.linalg.lstsq(X, y, rcond=None)[0]    # solves normal equations
slope = theta[1]                                # ~ Young's modulus
```

Linear models are interpretable — each coefficient is a sensitivity — and a strong
baseline. If a straight line is good enough, prefer it over anything fancier.

**Next:** when straight lines fail and we go polynomial.
