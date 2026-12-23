
# Single-cell and spatial target discovery

Bulk assays average over heterogeneous tissue, hiding the cell type that drives
disease. **Single-cell RNA-seq (scRNA-seq)** profiles thousands of individual
cells, letting us pinpoint *which cell type or state* expresses a candidate
target — critical for efficacy and for predicting on-target toxicity in healthy
tissues. **Spatial transcriptomics** adds the missing coordinates, showing where
in the tissue (e.g. tumour core vs margin) the target is expressed.

The pipeline clusters cells into types, finds **cell-type marker genes**, and
tests for disease-vs-control changes *within* a cell type. A good target is
ideally **cell-type-restricted** in disease and largely absent from vital normal
cell types.

```mermaid
flowchart LR
  CELLS["scRNA-seq cells"] --> QC["QC & normalise"]
  QC --> DR["Dimensionality reduction (PCA/UMAP)"]
  DR --> CLUST["Clustering -> cell types"]
  CLUST --> MARK["Marker / DE per cell type"]
  MARK --> CTX["Cell-type-resolved targets"]
  SPAT["Spatial transcriptomics"] --> CTX
```

Cell-type **specificity** is quantified with entropy-like indices (e.g. the tau
score): a target expressed in one cell type scores near 1, one expressed
everywhere scores near 0. Specificity climbs sharply as expression concentrates
in fewer cell types — a saturating gain that maps directly onto therapeutic
selectivity.

```plot
{"title": "Target specificity vs expression concentration", "xLabel": "concentration of expression in target cell type", "yLabel": "specificity index (tau-like)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "specificity", "color": "#16a34a"}]}
```

**Next:** machine-learning target prediction.
