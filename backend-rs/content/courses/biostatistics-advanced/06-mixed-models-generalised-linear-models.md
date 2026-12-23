
# Mixed models & generalised linear models

Real biological data violate the independence assumption: repeated measures on a
patient, cells within a mouse, mice within a litter. **Mixed-effects models** add
**random effects** to capture this grouping:
$$y_{ij} = \beta_0 + \beta_1 x_{ij} + u_i + \varepsilon_{ij},\qquad u_i \sim N(0,\sigma_u^2),$$
where $u_i$ is a per-group offset. **Fixed effects** estimate population trends;
**random effects** absorb correlation within clusters, giving honest standard
errors.

**Generalised linear models (GLMs)** extend regression to non-Normal outcomes via
a **link function** and a distribution: logistic (binomial, logit link), Poisson
(log link) for counts, and **negative binomial** for overdispersed counts — the
default for RNA-seq differential expression (DESeq2, edgeR).

```mermaid
flowchart LR
  A[Outcome type] --> B{Distribution}
  B -->|Binary| C[Logistic - logit]
  B -->|Count| D[Poisson - log]
  B -->|Overdispersed count| E[Negative binomial]
  A --> F{Clustered?}
  F -->|Yes| G[Add random effects -> GLMM]
```

For counts, the **log link** means effects are multiplicative — the expected count
grows exponentially in the linear predictor:

```plot
{"title": "Log-link mean: E[y] = exp(βx)", "xLabel": "linear predictor", "yLabel": "expected count", "xRange": [0, 8], "yRange": [0, 12], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "exp(βx)", "color": "#2563eb"}]}
```

GLMMs (GLM + random effects) are the modern default for clustered, non-Normal
biological data.

**Next:** Bayesian and ML approaches to high-dimensional data.
