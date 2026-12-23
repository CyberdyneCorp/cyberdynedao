
# RNA-seq and differential expression

**RNA-seq** measures gene expression by sequencing the transcriptome. Reads are
either aligned (STAR, HISAT2) or pseudo-aligned (**Salmon**, **kallisto**) to
quantify per-gene or per-transcript counts. The central question is
**differential expression**: which genes change between conditions?

Counts are **over-dispersed** (variance exceeds the mean), so a simple Poisson
model fails. **DESeq2** and **edgeR** use the **negative binomial**
distribution, with $\text{Var} = \mu + \alpha\mu^2$ where $\alpha$ is the
dispersion, estimated robustly by shrinking gene-wise estimates toward a fitted
trend.

```mermaid
flowchart LR
  FASTQ["RNA-seq reads"] --> QUANT["Quantify (Salmon/STAR)"]
  QUANT --> COUNTS["Count matrix"]
  COUNTS --> NORM["Normalize (size factors)"]
  NORM --> NB["Negative binomial model"]
  NB --> DE["DE genes + adjusted p-values"]
```

Variance rising faster than the mean is exactly the over-dispersion that
motivates the negative binomial:

```plot
{"title": "Count variance vs mean (over-dispersion)", "xLabel": "mean expression mu", "yLabel": "variance", "xRange": [0, 10], "yRange": [0, 60], "grid": true, "functions": [{"expr": "x + 0.5*x^2", "label": "mu + alpha*mu^2", "color": "#dc2626"}]}
```

Thousands of simultaneous tests demand **multiple-testing correction**
(Benjamini-Hochberg FDR) to control false discoveries.

**Next:** making analyses reproducible with workflow managers.
