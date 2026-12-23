
# Generating omics data: metabolomics & proteomics

LC-MS/MS and NMR are the engines of **omics** — measuring whole classes of small
molecules (**metabolomics**) or proteins (**proteomics**) at once. In
shotgun proteomics, proteins are digested (trypsin) into peptides, separated by
nano-LC, fragmented by MS/MS, and matched to a sequence database. In
metabolomics, untargeted LC-MS catalogues thousands of features per sample.

```mermaid
flowchart LR
  SAMP["Biological sample"] --> EXT["Extraction / digestion"]
  EXT --> LC["LC separation"]
  LC --> MS["High-res MS/MS"]
  MS --> FEAT["Feature detection & alignment"]
  FEAT --> ANNO["Annotation / database search"]
  ANNO --> MAT["Feature x sample matrix"]
```

The output is a high-dimensional **feature x sample matrix** — often more
features ($p$) than samples ($n$), the classic "large $p$, small $n$" regime.
Raw data need careful preprocessing: peak picking, retention-time alignment,
normalisation (to total ion current or internal standards), missing-value
imputation, and log transformation to stabilise variance.

A central challenge is **multiple testing**: with thousands of features tested at
once, false positives explode unless controlled. The false discovery rate grows
sharply with the number of tests, motivating Benjamini-Hochberg correction:

```plot
{"title": "Expected false positives vs number of features tested", "xLabel": "features tested (thousands)", "yLabel": "false positives at alpha=0.05", "xRange": [0, 10], "yRange": [0, 520], "grid": true, "functions": [{"expr": "50*x", "label": "0.05 x N", "color": "#dc2626"}]}
```

Identification confidence is reported at defined levels (e.g. Metabolomics
Standards Initiative levels 1-4), because an accurate mass alone rarely pins down
a single compound.

**Next:** turning these matrices into knowledge with chemometrics and AI.
