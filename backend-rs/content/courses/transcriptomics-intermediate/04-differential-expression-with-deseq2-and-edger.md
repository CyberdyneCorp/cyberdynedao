
# Differential expression with DESeq2 and edgeR

**Differential expression (DE)** asks whether a gene's mean count differs
between conditions, accounting for biological variability. DESeq2 and edgeR fit a
**negative binomial generalized linear model (GLM)** per gene:

$$\log_2(\mu_{ij}) = \beta_0 + \beta_1 x_j + \log(s_j)$$

where $x_j$ encodes condition, $\beta_1$ is the **log2 fold change**, and $s_j$
is the size factor (an offset). A **Wald test** (DESeq2) or **likelihood-ratio
test** (edgeR) gives a p-value per gene.

The hard part is estimating dispersion from few replicates. Both tools
**shrink** each gene's noisy dispersion estimate toward a fitted **mean–variance
trend** (empirical Bayes), stabilizing low-replicate experiments.

```mermaid
flowchart LR
  CNT["Count matrix"] --> DISP["Estimate dispersion per gene"]
  DISP --> SHRINK["Shrink toward trend (empirical Bayes)"]
  SHRINK --> GLM["Fit NB GLM"]
  GLM --> TEST["Wald / LRT test"]
  TEST --> RES["log2FC + p-value per gene"]
```

Per-gene dispersion estimates are unreliable at low counts; shrinkage pulls them
toward a smooth trend that declines as expression rises:

```plot
{"title": "Fitted dispersion trend declines with expression", "xLabel": "mean normalized count (log scale)", "yLabel": "dispersion estimate", "xRange": [0.2, 10], "yRange": [0, 2], "grid": true, "functions": [{"expr": "0.2+1/x", "label": "dispersion trend", "color": "#dc2626"}]}
```

**Next:** controlling the flood of false positives.
