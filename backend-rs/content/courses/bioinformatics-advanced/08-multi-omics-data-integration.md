
# Multi-omics data integration

Biology is governed by interacting layers — genome, epigenome, transcriptome,
proteome, metabolome. **Multi-omics integration** combines these to explain
phenotypes that any single layer cannot. The challenge is heterogeneity:
different scales, noise models, dimensionality and missingness.

```mermaid
flowchart TB
  GEN["Genomics"] --> INT["Integration"]
  EPI["Epigenomics"] --> INT
  TRANS["Transcriptomics"] --> INT
  PROT["Proteomics"] --> INT
  INT --> MODEL["Joint model / network"]
  MODEL --> PHENO["Phenotype / mechanism"]
```

Common strategies: **early integration** (concatenate features), **late
integration** (combine per-omics models), and **intermediate** methods that
learn a shared latent space — e.g. **MOFA** (multi-omics factor analysis),
similarity network fusion, and joint matrix factorization.

A core obstacle is the **curse of dimensionality**: features vastly outnumber
samples, so model complexity must be controlled. The risk of spurious
correlations rises sharply as dimensionality grows relative to sample size,
motivating regularization and dimensionality reduction:

```plot
{"title": "Spurious-association risk vs feature/sample ratio", "xLabel": "features per sample", "yLabel": "relative false-discovery risk", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+3)", "label": "risk saturates high", "color": "#2563eb"}]}
```

**Next:** deep learning for genomics and protein structure.
