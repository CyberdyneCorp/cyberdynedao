
# Polygenic risk scores and genomic prediction

A **polygenic (risk) score (PRS/PGS)** aggregates the effects of many variants
into one number predicting an individual's genetic liability:

$$\text{PRS}_i = \sum_j \hat\beta_j\, x_{ij},$$

the sum over SNPs $j$ of the estimated effect $\hat\beta_j$ times the genotype
$x_{ij}$ (0/1/2 copies). Effects come from GWAS summary statistics.

```mermaid
flowchart LR
  GWAS["GWAS summary stats (betas)"] --> ADJ["LD adjustment (clumping / LDpred / PRS-CS)"]
  ADJ --> SCORE["Weighted sum over genotype"]
  SCORE --> RISK["Individual risk distribution"]
  RISK --> STRAT["Risk stratification / screening"]
```

Naive scores double-count correlated SNPs, so methods **adjust for LD**:
clumping + thresholding, or Bayesian shrinkage (**LDpred2**, **PRS-CS**). The
same machinery in animal and plant breeding is **genomic prediction**
(GBLUP, Bayesian alphabet), now also tackled with deep learning.

Prediction accuracy ($R^2$ or AUC) rises with **training GWAS sample size** but
plateaus at a ceiling set by the trait's $h^2$ and the SNP panel — diminishing
returns that motivate ever-larger biobanks:

```plot
{"title": "PRS accuracy vs training sample size", "xLabel": "training N (relative)", "yLabel": "prediction accuracy (R^2)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "accuracy", "color": "#2563eb"}]}
```

A critical caveat: scores trained in one ancestry **transfer poorly** to others
because LD and allele frequencies differ — a major equity problem in genomic
medicine.

**Next:** genetics in the clinic.
