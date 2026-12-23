
# Single-cell omics and CRISPR

**Single-cell RNA sequencing (scRNA-seq)** measures the transcriptome of
thousands of individual cells, revealing heterogeneity hidden in bulk averages.
Cells are isolated (droplet microfluidics, e.g. 10x Genomics), barcoded,
reverse-transcribed with **UMIs** (to count molecules, not reads), and
sequenced.

```mermaid
flowchart LR
  CELLS["Dissociated cells"] --> DROP["Droplet barcoding + UMI"]
  DROP --> LIB["cDNA library"]
  LIB --> SEQ["Sequencing"]
  SEQ --> MAT["Cell x gene matrix"]
  MAT --> EMB["QC -> normalize -> PCA -> UMAP -> cluster"]
  EMB --> CELLTYPE["Cell-type / state annotation"]
```

Downstream, dimensionality reduction (**PCA**, then **UMAP/t-SNE**) and
clustering (Leiden) define cell types; **pseudotime** orders cells along
differentiation trajectories. The number of distinct cell states resolved rises
with sequencing depth but saturates — capturing the rare populations last:

```plot
{"title": "Detected cell states vs sequencing depth", "xLabel": "reads per cell (relative)", "yLabel": "fraction of states detected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1.5)", "label": "saturating detection", "color": "#16a34a"}]}
```

**CRISPR–Cas9** enables precise genome editing: a guide RNA targets Cas9 to a
genomic locus where it cuts; repair by NHEJ (knockouts) or HDR (knock-ins)
rewrites the sequence. **CRISPRi/a** (dCas9 fused to repressors/activators) tunes
expression without cutting, and pooled **CRISPR screens** map gene function
genome-wide — increasingly read out by single-cell sequencing (Perturb-seq).

**Next:** letting machines analyse the images.
