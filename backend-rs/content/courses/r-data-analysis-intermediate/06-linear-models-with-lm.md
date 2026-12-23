
# Linear models with lm()

A linear model relates a continuous response to predictors:
$y = \beta_0 + \beta_1 x_1 + \dots + \beta_p x_p + \varepsilon$, with errors
$\varepsilon \sim N(0,\sigma^2)$. In R the **formula** `y ~ x` is the interface.

```r
fit <- lm(response ~ dose + group, data = cells)
summary(fit)        # coefficients, std errors, p-values, R^2
confint(fit)        # confidence intervals
```

Each coefficient $\beta_j$ is the expected change in $y$ per unit of $x_j$,
*holding the others fixed*. A factor predictor enters as dummy variables relative
to its reference level. The model is fit by **ordinary least squares**, minimising
$\sum (y_i - \hat y_i)^2$.

Always check assumptions with `plot(fit)`: residuals vs fitted (linearity,
constant variance) and a Q–Q plot (normality). The simplest case, one predictor,
is just a straight line through the cloud:

```plot
{"title": "Fitted regression line y = 1 + 0.8x", "xLabel": "x", "yLabel": "y", "xRange": [0,10], "yRange": [0,10], "grid": true, "functions": [{"expr": "1+0.8*x", "label": "OLS fit", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  A[Formula y ~ x] --> B[lm fits by OLS]
  B --> C[summary: betas, R^2]
  C --> D[Check residual plots]
  D --> E[Predict / interpret]
```

**Next:** generalised linear models and hypothesis tests.
