
# The count matrix

After demultiplexing barcodes, aligning reads and collapsing UMIs, the data
becomes a **count matrix**: rows are **cells** (one per valid barcode), columns
are **genes**, and each entry is the number of UMIs for that gene in that cell.
A typical experiment is ~5,000 cells x ~20,000 genes.

This matrix is **sparse**: most entries are **zero**. A given cell only has a few
thousand mRNA molecules captured spread over thousands of detected genes, so 90%+
of the matrix is zero. Zeros come in two flavours: **biological zeros** (the gene
is truly off) and **technical zeros / dropouts** (the transcript existed but was
not captured) — distinguishing them is a central challenge.

```mermaid
flowchart LR
  FASTQ["Raw reads (FASTQ)"] --> ALIGN["Align + assign barcodes"]
  ALIGN --> UMI["Collapse UMIs"]
  UMI --> MTX["Cell x gene count matrix (sparse)"]
  MTX --> DS["AnnData / Seurat object"]
```

Tools such as **Cell Ranger**, **STARsolo** and **alevin-fry** (with **kallisto |
bustools**) produce this matrix; it is stored in formats like **AnnData (.h5ad)**
for **Scanpy** or a **Seurat** object in R. Total counts per cell (the **library
size**) vary widely and must be normalized before comparing cells — a Poisson-like
mean-variance relationship dominates the raw data:

```plot
{"title": "Raw counts: variance tracks the mean (Poisson-like)", "xLabel": "mean expression", "yLabel": "variance", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "x", "label": "Poisson (var = mean)", "color": "#2563eb"}, {"expr": "x+0.3*x^2", "label": "overdispersed (real data)", "color": "#dc2626"}]}
```

**Next:** telling real cells from empty droplets and debris.
