
# Multi-omics data integration

Modern systems biology layers **genomics, transcriptomics, proteomics,
metabolomics** and epigenomics on the same samples. Each layer is a different,
noisy view of the same underlying state, so the challenge is **integration**:
combining them into a coherent model despite differing scales, sparsity and
batch effects.

Methods span **similarity-network fusion (SNF)**, multi-omics factor analysis
(**MOFA**) that learns shared latent factors, joint dimensionality reduction
(**DIABLO**, joint NMF), and network-based fusion that maps each layer onto a
common interaction graph. The goal is to find the few latent axes of variation
that explain many measurements at once — and to link, say, a methylation change
to an expression change to a metabolite shift.

```mermaid
flowchart LR
  GEN["Genomics"] --> INT["Integration (MOFA / SNF)"]
  TRX["Transcriptomics"] --> INT
  PRO["Proteomics"] --> INT
  MET["Metabolomics"] --> INT
  INT --> FACT["Shared latent factors"]
```

A handful of latent factors typically captures most of the joint variance, so
explained variance saturates quickly with the number of factors:

```plot
{"title": "Cumulative variance explained by latent factors", "xLabel": "number of factors", "yLabel": "cumulative variance explained", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "cumulative variance", "color": "#2563eb"}]}
```

**Next:** learning network structure from single cells.
