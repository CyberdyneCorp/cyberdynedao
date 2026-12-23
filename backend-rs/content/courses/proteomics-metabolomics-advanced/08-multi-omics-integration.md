
# Multi-omics integration

No single omics layer tells the whole story. **Multi-omics integration** combines
genomics, transcriptomics, proteomics and metabolomics to model a system across
the central dogma — but the layers differ in scale, noise and missingness, making
integration a hard statistical problem.

```mermaid
flowchart TB
  G["Genome"] --> I["Integration model"]
  T["Transcriptome"] --> I
  P["Proteome"] --> I
  M["Metabolome"] --> I
  I --> O["Biomarkers / pathway activity / subtypes"]
```

Integration strategies fall into families. **Early integration** concatenates all
features into one matrix; **intermediate integration** learns a shared latent
space — methods like **MOFA** (multi-omics factor analysis), **DIABLO** (sparse
multivariate) and similarity-network fusion find joint factors explaining
variance across layers; **late integration** builds a model per omics and
combines predictions. Pathway- and network-based methods map features onto known
biology (KEGG, Reactome) to interpret the joint signal.

A central tension is the **curse of dimensionality**: each layer adds thousands of
features but samples stay scarce, so regularization (sparsity) and dimensionality
reduction are essential. The variance explained by added latent factors falls off
quickly — most signal sits in a few shared factors:

```plot
{"title": "Variance explained per latent factor", "xLabel": "factor number", "yLabel": "variance explained", "xRange": [1,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "scree (decaying)", "color": "#dc2626"}]}
```

Done well, integration yields mechanistic biomarkers and disease subtypes no
single layer reveals — the goal of systems-level molecular medicine.

**Next:** check your understanding of the advanced material.
