
# Long-read, spatial and deep learning

Short reads fragment transcripts, leaving isoform structure ambiguous.
**Long-read RNA-seq** (**Oxford Nanopore**, **PacBio Iso-Seq**) sequences
full-length cDNA or **native RNA**, reading whole isoforms — including novel
splicing and poly(A) length — though with higher per-base error.

**Spatial transcriptomics** (**Visium**, **MERFISH**, **Slide-seq**) keeps the
**tissue coordinates** of each measurement, mapping expression onto histology.

**Deep learning** now pervades the field: **scVI** (variational autoencoders)
models scRNA-seq counts and corrects batch in a latent space; **Enformer** and
**Borzoi** predict expression from DNA sequence with transformers; **scGPT** and
**Geneformer** are foundation models pretrained on millions of cells for transfer
to annotation and perturbation tasks.

```mermaid
flowchart LR
  RNA["RNA sample"] --> LONG["Long-read: full isoforms"]
  RNA --> SPAT["Spatial: expression + coordinates"]
  RNA --> SC["Single-cell counts"]
  SC --> DL["Deep models: scVI, scGPT"]
  LONG --> DL
  SPAT --> DL
  DL --> PRED["Denoise, integrate, predict"]
```

Foundation-model performance on downstream tasks improves with pretraining scale
but shows diminishing returns — a familiar saturating curve:

```plot
{"title": "Foundation-model accuracy vs pretraining scale", "xLabel": "pretraining cells (log relative)", "yLabel": "downstream accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "8*x/(2+x)/10", "label": "accuracy", "color": "#2563eb"}]}
```

**Next:** integrating multi-omics with the transcriptome.
