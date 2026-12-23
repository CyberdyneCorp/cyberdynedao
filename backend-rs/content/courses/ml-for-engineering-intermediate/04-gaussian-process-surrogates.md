
# Gaussian process surrogates

A **Gaussian process (GP)** treats the unknown function as a distribution over
functions, defined by a mean and a covariance **kernel** $k(\mathbf{x},\mathbf{x}')$.
After conditioning on data it returns not just a prediction but a **variance** —
priceless in engineering, where you must know *how much to trust* a surrogate. A
common choice is the squared-exponential kernel

$$k(\mathbf{x},\mathbf{x}') = \sigma_f^2 \exp\!\left(-\frac{\|\mathbf{x}-\mathbf{x}'\|^2}{2\ell^2}\right).$$

Predictive uncertainty grows away from the training points; here the standard
deviation widens like a bell as you move from a sampled location:

```plot
{"title": "GP predictive uncertainty vs distance from data", "xLabel": "distance from nearest sample", "yLabel": "predictive std", "xRange": [0, 5], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "1 - exp(-0.6*x)", "label": "std grows with distance", "color": "#2563eb"}]}
```

```python
from sklearn.gaussian_process import GaussianProcessRegressor
from sklearn.gaussian_process.kernels import RBF, ConstantKernel as C

kernel = C(1.0) * RBF(length_scale=1.0)
gp = GaussianProcessRegressor(kernel=kernel, normalize_y=True).fit(X_tr, y_tr)
mean, std = gp.predict(X_te, return_std=True)   # mean AND uncertainty
```

GPs shine with small, expensive datasets and underpin Bayesian optimization.

**Next:** neural networks and gradient descent.
