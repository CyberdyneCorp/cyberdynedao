
# Differential expression done rigorously

Robust DE is a statistics problem. Microarray-era tools like **limma** model
log-intensities with linear models and **empirical Bayes** shrinkage of variance;
RNA-seq tools like **DESeq2** and **edgeR** model raw counts with a **negative
binomial** distribution, estimating a gene-specific *dispersion* that captures
biological variability beyond Poisson noise.

The core statistic is a **moderated** version of the fold-change-over-error
ratio. Empirical Bayes borrows information across thousands of genes to stabilise
each gene's variance estimate, which dramatically improves power when sample
sizes are small.

```mermaid
flowchart LR
  COUNTS["Count matrix"] --> NORM["Size-factor / TMM normalisation"]
  NORM --> DISP["Estimate dispersion (shrinkage)"]
  DISP --> FIT["Fit NB / linear model per gene"]
  FIT --> TEST["Wald / LRT test"]
  TEST --> FDR["BH FDR control"]
  FDR --> RANK["Ranked DE genes"]
```

Because we test ~20,000 genes, multiple testing is unavoidable. The
**Benjamini–Hochberg** procedure controls the expected proportion of false
positives among the calls (the FDR). The number of true discoveries that survive
a fixed FDR rises with effect size: genes with larger $|\log_2 FC|$ and lower
variance clear the threshold first.

```plot
{"title": "Statistical power rises with effect size", "xLabel": "true log2 fold-change", "yLabel": "probability of detection (power)", "xRange": [0, 5], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(2*x-3)))", "label": "power", "color": "#2563eb"}]}
```

**Next:** prioritising candidates with network topology.
