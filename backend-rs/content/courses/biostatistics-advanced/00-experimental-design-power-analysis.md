
# Experimental design & power analysis

Good design is decided **before** data collection. Core principles
(Fisher): **randomisation** (breaks confounding), **replication** (estimates
error), **blocking** (removes nuisance variation), and **blinding** (removes bias).

A **power analysis** sizes the study so a real effect is likely detected. Power
depends on the effect size $\delta$, the variability $\sigma$, the significance
level $\alpha$, and the sample size $n$. For two means,
$$n \approx \frac{2\,(z_{1-\alpha/2}+z_{1-\beta})^2\,\sigma^2}{\delta^2}.$$
Smaller effects and noisier measurements demand dramatically larger $n$.

```mermaid
flowchart LR
  A[Effect size delta] --> P[Power calc]
  B[Variance sigma sq] --> P
  C[Alpha] --> P
  D[Target power] --> P
  P --> N[Required sample size n]
```

Required $n$ falls off steeply as the detectable effect grows — designing for an
implausibly tiny effect is what makes studies infeasible:

```plot
{"title": "Required n vs effect size (illustrative)", "xLabel": "effect size δ", "yLabel": "required n", "xRange": [0.2, 3], "yRange": [0, 50], "grid": true, "functions": [{"expr": "16/x^2", "label": "n ∝ 1/δ²", "color": "#dc2626"}]}
```

Underpowered studies waste resources and produce noisy, irreproducible findings.

**Next:** analysing time-to-event data.
