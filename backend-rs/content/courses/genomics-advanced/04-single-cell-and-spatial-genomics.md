
# Single-cell and spatial genomics

Bulk assays average over millions of cells, hiding heterogeneity. **Single-cell
RNA-seq (scRNA-seq)** profiles each cell separately by tagging transcripts with a
**cell barcode** and a **unique molecular identifier (UMI)** that removes PCR
duplicates. Platforms like **10x Chromium** capture thousands of cells in
droplets. The data is a sparse cell-by-gene matrix analyzed in **Scanpy** or
**Seurat**.

The workflow normalizes counts, selects highly variable genes, reduces dimension
(**PCA -> UMAP**), and **clusters** cells into types; **trajectory inference**
orders cells along differentiation. **Spatial transcriptomics** (Visium, MERFISH)
adds back physical coordinates, mapping expression to tissue architecture.
**Multi-omics** (e.g. scRNA + scATAC) profiles several layers per cell.

```mermaid
flowchart LR
  CELLS["Single cells (barcode + UMI)"] --> MATRIX["Cell x gene matrix"]
  MATRIX --> NORM["Normalize + HVG"]
  NORM --> DR["PCA -> UMAP"]
  DR --> CLUST["Cluster -> cell types"]
  CLUST --> TRAJ["Trajectory inference"]
```

scRNA-seq matrices are extremely **sparse**: the fraction of nonzero entries
("dropout") drops as cell numbers and gene sparsity grow:

```plot
{"title": "Single-cell matrices are sparse (schematic)", "xLabel": "genes profiled (relative)", "yLabel": "fraction nonzero entries", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "fraction detected", "color": "#16a34a"}]}
```

**Next:** moving beyond a single linear reference genome.
