
# Single-cell network inference

**Single-cell RNA-seq (scRNA-seq)** measures thousands of cells individually,
exposing heterogeneity invisible in bulk data and giving the many observations
needed to *infer* regulatory networks. **GRN inference** estimates which genes
regulate which from expression patterns. Tree-ensemble methods (**GENIE3**,
**GRNBoost2**) rank regulators by feature importance; **SCENIC** adds
motif-based pruning to keep biologically plausible edges.

Because cells lie along developmental trajectories, **pseudotime** ordering and
**RNA velocity** (using the ratio of unspliced to spliced reads to infer the
direction of change) turn a static snapshot into dynamics, enabling
**dynamic** GRN inference. Deep-learning approaches — variational autoencoders
(scVI) and graph neural networks — denoise the sparse data and learn embeddings
that improve inference.

```mermaid
flowchart LR
  SC["scRNA-seq matrix"] --> PT["Pseudotime / RNA velocity"]
  SC --> IMP["Denoise (scVI / VAE)"]
  PT --> GRN["GRN inference (SCENIC)"]
  IMP --> GRN
  GRN --> NET["Regulatory network"]
```

Inference accuracy (e.g. AUPRC against a gold standard) improves with the number
of profiled cells but plateaus once the network is well constrained:

```plot
{"title": "GRN inference accuracy vs number of cells", "xLabel": "thousands of cells", "yLabel": "AUPRC (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(2/x)^2)", "label": "AUPRC", "color": "#16a34a"}]}
```

**Next:** integrating everything into a whole-cell model.
