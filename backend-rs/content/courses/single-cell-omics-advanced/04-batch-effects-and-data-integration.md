
# Batch effects and data integration

Combining samples from different **batches** (donors, days, chemistries, labs)
introduces **technical variation** that can dominate biology: cells cluster by
batch instead of by cell type. **Integration** aligns shared cell types across
batches while preserving genuine biological differences — a delicate balance
between **over-correction** (erasing real signal) and **under-correction**.

A spectrum of methods exists. **Harmony** iteratively clusters in PCA space and
applies soft, cluster-specific linear corrections — fast and effective.
**Seurat CCA/anchors** and **MNN/fastMNN** find **mutual nearest neighbours**
across batches as anchors. **scVI** (next lesson) learns a batch-conditioned
latent space. **BBKNN** modifies the neighbour graph directly.

```mermaid
flowchart LR
  B1["Batch 1"] --> ANCH["Find shared cell types / anchors"]
  B2["Batch 2"] --> ANCH
  ANCH --> CORR["Correct embedding"]
  CORR --> JOINT["Integrated space (cell type, not batch)"]
```

Integration quality is judged by a **trade-off**: **batch mixing** (e.g. kBET,
iLISI) should be high while **biological conservation** (cell-type ARI, cLISI)
stays high — benchmarked by frameworks like **scIB**. Pushing correction
strength improves mixing but eventually destroys biology, so the useful operating
point is a knee, not the maximum:

```plot
{"title": "Integration trade-off: mixing vs biology conservation", "xLabel": "correction strength", "yLabel": "score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "batch mixing", "color": "#16a34a"}, {"expr": "1-1/(1+exp(-(x-7)))", "label": "biology conserved", "color": "#dc2626"}]}
```

**Next:** deep generative and foundation models.
