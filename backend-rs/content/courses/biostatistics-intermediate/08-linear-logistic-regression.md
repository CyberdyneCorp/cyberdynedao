
# Linear & logistic regression

Regression models how an outcome depends on predictors.

**Linear regression** fits a continuous outcome:
$$y = \beta_0 + \beta_1 x_1 + \dots + \beta_k x_k + \varepsilon,$$
estimating $\beta$ by **least squares**. Each $\beta_j$ is the change in $y$ per
unit of $x_j$ holding the others fixed — this **adjustment** is how we control for
confounders. $R^2$ reports the fraction of variance explained.

**Logistic regression** handles a binary outcome (disease yes/no) by modelling
the **log-odds** linearly:
$$\log\frac{p}{1-p} = \beta_0 + \beta_1 x,\qquad p = \frac{1}{1+e^{-(\beta_0+\beta_1 x)}}.$$
The predicted probability follows an S-curve, and $e^{\beta_j}$ is an **odds
ratio** — the workhorse of clinical risk modelling:

```plot
{"title": "Logistic dose-response curve", "xLabel": "predictor x", "yLabel": "probability", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "P(outcome)", "color": "#2563eb"}]}
```

Always check assumptions (linearity, independence, residual behaviour) and beware
**collinearity**, which destabilises individual coefficients.

**Next:** test your core methods.
