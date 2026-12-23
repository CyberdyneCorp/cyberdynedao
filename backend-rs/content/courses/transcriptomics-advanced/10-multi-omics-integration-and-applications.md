
# Multi-omics integration and applications

The transcriptome is one layer; biology emerges from integrating it with others.
**Multi-omics** combines RNA-seq with **chromatin accessibility** (ATAC-seq),
**DNA methylation**, **proteomics** and **genotype** to build mechanistic
pictures — for example linking a regulatory variant to a chromatin change to a
transcript to a protein.

Key integrative analyses include **eQTL mapping** (variants associated with
expression; GTEx), **multi-modal single cell** (10x Multiome: RNA + ATAC in the
same cell, integrated by tools like **MOFA+**, **Seurat WNN** and **scVI**), and
**deconvolution** of bulk samples into cell-type proportions (**CIBERSORTx**).
Clinically, RNA-seq drives **tumor subtyping**, **biomarker discovery** and
**fusion-gene** detection.

```mermaid
flowchart LR
  RNA["RNA-seq"] --> INT["Integration (MOFA+, WNN)"]
  ATAC["ATAC-seq"] --> INT
  METH["Methylation"] --> INT
  GENO["Genotype (eQTL)"] --> INT
  INT --> APP["Subtyping, biomarkers, mechanism"]
```

As more omics layers are integrated, the explained biological variance rises but
with diminishing returns, so layer choice should be hypothesis-driven:

```plot
{"title": "Explained variance vs number of omics layers", "xLabel": "omics layers integrated", "yLabel": "explained variance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "explained variance", "color": "#16a34a"}]}
```

**Next:** check your mastery of advanced transcriptomics.
