
# Collinearity and PLS regression

Real descriptor sets are **collinear** (logP, MR and volume all rise together)
and often number more variables than compounds ($p > n$). Ordinary least squares
then becomes unstable or undefined: tiny data changes swing the coefficients
wildly, and the inverse $(X^{T}X)^{-1}$ is ill-conditioned.

**Partial least squares (PLS) regression** is the workhorse cure, and the engine
of 3D-QSAR. Instead of regressing on the raw descriptors, PLS extracts a few
orthogonal **latent variables** (components) that are linear combinations of
descriptors chosen to maximize covariance with the *activity*. Regressing on a
handful of components sidesteps collinearity and the $p>n$ problem.

The number of components is the key hyperparameter. Predictive performance,
measured by cross-validated $q^2$, rises then falls as components are added —
too few underfit, too many refit noise:

```plot
{"title": "Cross-validated q^2 vs number of PLS components", "xLabel": "number of components", "yLabel": "q^2", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.2*(x-4)^2)", "label": "q^2", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  X["Collinear descriptors (p > n)"] --> LV["Extract latent components"]
  Y["Activity"] --> LV
  LV --> REG["Regress on few components"]
  REG --> Q2["Choose components by max q^2"]
```

**Next:** regularization and choosing the descriptors that matter.
