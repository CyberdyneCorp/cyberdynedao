
# RNA-seq differential expression with DESeq2

RNA-seq yields **counts** of reads per gene per sample. Counts are
over-dispersed (variance exceeds the mean), so **DESeq2** models them with a
**negative binomial** GLM, estimating a gene-wise dispersion that is shrunk
toward a fitted mean–dispersion trend for stability with few replicates.

```r
library(DESeq2)
dds <- DESeqDataSetFromMatrix(counts, colData = info, design = ~ condition)
dds <- DESeq(dds)
res <- results(dds, contrast = c("condition", "treat", "ctrl"))
```

The pipeline: estimate **size factors** (library-size/composition normalisation),
estimate dispersions, fit the NB GLM, and test each gene's log2 fold change with a
Wald test. The effect size is the $\log_2$ fold change; the evidence is an
adjusted p-value.

```mermaid
flowchart LR
  A[Count matrix] --> B[Size-factor normalisation]
  B --> C[Dispersion estimation + shrinkage]
  C --> D[NB GLM fit]
  D --> E[Wald test per gene]
  E --> F[log2FC + adjusted p]
```

The mean–variance relationship is super-linear (variance grows faster than the
mean), which is exactly why a Poisson model is too tight:

```plot
{"title": "Mean-variance: counts are over-dispersed", "xLabel": "mean count", "yLabel": "variance", "xRange": [0,10], "yRange": [0,20], "grid": true, "functions": [{"expr": "x+0.2*x^2", "label": "NB: var = mu + a*mu^2", "color": "#2563eb"}, {"expr": "x", "label": "Poisson: var = mu", "color": "#16a34a"}]}
```

**Next:** correcting for testing thousands of genes at once.
