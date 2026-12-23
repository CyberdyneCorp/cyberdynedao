
# GLMs and hypothesis testing

When the response is not continuous-Normal, use a **generalised linear model**
(`glm`): a linear predictor passed through a **link** function with a chosen
error family.

- **Binary outcome** -> logistic regression: `family = binomial`, logit link.
  $\log\frac{p}{1-p} = \beta_0 + \beta_1 x$.
- **Counts** -> Poisson (or negative binomial) regression: `family = poisson`,
  log link.

```r
glm(responder ~ dose, data = cells, family = binomial)
```

For simple comparisons, the classic **tests** still matter and must match the
data: Student's *t*-test (two means), ANOVA (more than two groups), the
chi-square / Fisher exact test (categorical association), and the Wilcoxon /
Mann–Whitney (non-parametric). Each returns a **p-value**: the probability of data
this extreme if the null hypothesis were true. The logistic mean curve is a
sigmoid in the predictor:

```plot
{"title": "Logistic regression mean response", "xLabel": "predictor", "yLabel": "P(event)", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "logit fit", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  A{Response type?} -->|Continuous| B[lm / t-test / ANOVA]
  A -->|Binary| C[Logistic glm]
  A -->|Count| D[Poisson / NB glm]
```

A small p-value flags evidence against the null; it is not the probability the
null is true.

**Next:** packaging it all into a reproducible report.
