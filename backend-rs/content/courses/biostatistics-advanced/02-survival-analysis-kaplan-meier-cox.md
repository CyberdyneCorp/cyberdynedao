
# Survival analysis: Kaplan–Meier & Cox

**Survival analysis** models **time-to-event** data (death, relapse, device
failure) where some subjects are **censored** — followed without the event yet.
Censoring is information that standard regression cannot handle.

The **survival function** $S(t)=P(T>t)$ is estimated non-parametrically by the
**Kaplan–Meier** estimator, a step curve that drops at each event time. The
**log-rank test** compares survival curves between groups. A smooth exponential
survival curve illustrates the shape:

```plot
{"title": "Survival function S(t) = exp(−λt)", "xLabel": "time", "yLabel": "S(t)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "S(t)", "color": "#2563eb"}]}
```

To adjust for covariates, the **Cox proportional-hazards model** specifies the
hazard as
$$h(t\mid x) = h_0(t)\,\exp(\beta_1 x_1 + \dots + \beta_k x_k),$$
leaving the baseline hazard $h_0(t)$ unspecified (semi-parametric). Then
$e^{\beta_j}$ is a **hazard ratio**. Its key assumption — **proportional
hazards** — must be checked (e.g. Schoenfeld residuals).

```mermaid
flowchart LR
  A[Time-to-event + censoring] --> B[Kaplan-Meier curve]
  B --> C[Log-rank test]
  A --> D[Cox PH model]
  D --> E[Hazard ratios]
```

**Next:** the multiple-testing problem in genomics.
