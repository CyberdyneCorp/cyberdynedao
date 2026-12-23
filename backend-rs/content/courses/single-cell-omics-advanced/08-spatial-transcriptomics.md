
# Spatial transcriptomics

Dissociating tissue for scRNA-seq discards **where** each cell was. **Spatial
transcriptomics (ST)** measures expression while preserving **tissue
coordinates**, revealing niches, gradients and microenvironments. Two technology
families dominate:

- **Imaging-based** (**MERFISH**, **seqFISH+**, **Xenium**, **CosMx**):
  single-molecule FISH with combinatorial barcodes images **hundreds to
  thousands of targeted genes** at **subcellular** resolution.
- **Sequencing-based** (**Visium**, **Slide-seq/Slide-seqV2**, **Stereo-seq**):
  capture mRNA on a spatially barcoded array, giving **transcriptome-wide**
  coverage at spot resolution (Visium spots span several cells; Slide-seq and
  Stereo-seq approach single-cell).

```mermaid
flowchart LR
  TISSUE["Tissue section"] --> IMG["Imaging-based: MERFISH/Xenium (targeted, subcellular)"]
  TISSUE --> SEQ["Seq-based: Visium/Slide-seq (whole tx, spots)"]
  IMG --> MAP["Gene expression + (x,y) coordinates"]
  SEQ --> MAP
  MAP --> NICHE["Spatial domains & niches"]
```

There is a fundamental **resolution-vs-coverage trade-off**: imaging methods give
subcellular resolution but a limited gene panel; sequencing methods give the
whole transcriptome but coarser spots. Analysis adds spatial questions:
**deconvolving** multi-cell spots (cell2location, RCTD), finding **spatially
variable genes** (SpatialDE, SPARK), detecting **spatial domains** (SpaGCN), and
inferring **cell-cell communication** from ligand-receptor proximity (CellPhoneDB,
Squidpy). Spatial autocorrelation (e.g. Moran's I) typically **decays with
distance** between spots:

```plot
{"title": "Spatial autocorrelation decays with distance", "xLabel": "distance between spots", "yLabel": "expression correlation", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "correlation decay", "color": "#16a34a"}]}
```

**Next:** test your advanced single-cell and spatial knowledge.
