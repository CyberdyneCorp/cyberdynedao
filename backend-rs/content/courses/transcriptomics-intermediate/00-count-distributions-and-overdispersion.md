
# Count distributions and overdispersion

RNA-seq counts are integers, so a natural first model is the **Poisson**
distribution, where the variance equals the mean ($\text{Var}=\mu$). Poisson
holds well for **technical** replicates. But across **biological** replicates,
the variance is consistently **larger** than the mean — a phenomenon called
**overdispersion**.

The standard fix is the **negative binomial (NB)** distribution, which adds a
**dispersion** parameter $\alpha$:

$$\text{Var}(Y) = \mu + \alpha\,\mu^2$$

When $\alpha \to 0$ the NB collapses to Poisson; larger $\alpha$ means more
biological variability. DESeq2 and edgeR both build on this model.

```mermaid
flowchart LR
  COUNTS["Gene counts"] --> POIS["Poisson (Var = mean)"]
  POIS --> OVER["Biological reps: Var > mean"]
  OVER --> NB["Negative binomial (Var = mu + a*mu^2)"]
```

The extra variance grows **quadratically** with the mean, so highly expressed
genes are noisier in absolute terms than Poisson would predict:

```plot
{"title": "Negative binomial variance exceeds the mean", "xLabel": "mean count (mu)", "yLabel": "variance", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "x", "label": "Poisson (Var=mu)", "color": "#2563eb"}, {"expr": "x+0.1*x^2", "label": "NB (Var=mu+a*mu^2)", "color": "#dc2626"}]}
```

**Next:** normalizing across samples for differential expression.
