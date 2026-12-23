
# Hypothesis testing & p-values

A hypothesis test pits a **null** $H_0$ (no effect) against an **alternative**
$H_1$. You compute a **test statistic**, then a **p-value**: the probability of a
result at least this extreme *if $H_0$ were true*.

```mermaid
flowchart LR
  A[State H0 and H1] --> B[Pick alpha]
  B --> C[Compute test statistic]
  C --> D[Get p-value]
  D --> E{p < alpha?}
  E -->|Yes| F[Reject H0]
  E -->|No| G[Fail to reject H0]
```

Two error types govern everything:
- **Type I (α)**: rejecting a true $H_0$ — a false positive (often α = 0.05).
- **Type II (β)**: failing to reject a false $H_0$. **Power** = $1-\beta$.

A small p-value means the data are surprising under $H_0$; it does **not** measure
effect size or the probability $H_0$ is true. Power rises with sample size — the
detection rate of a real effect climbs and saturates toward 1:

```plot
{"title": "Statistical power vs sample size", "xLabel": "sample size", "yLabel": "power (1 − β)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "power", "color": "#16a34a"}]}
```

Always pair a p-value with an effect size and CI; "statistically significant" and
"clinically important" are different claims.

**Next:** comparing means.
