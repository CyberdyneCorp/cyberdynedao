
# Deep generative and foundation models

Single-cell data is ideal for **deep learning**: millions of high-dimensional,
noisy, sparse observations. **scVI** (single-cell Variational Inference) is the
workhorse: a **variational autoencoder** that models counts with a **zero-inflated
or standard negative binomial** likelihood, encoding each cell into a low-
dimensional **latent space** while conditioning on batch to integrate. From it
follow **scANVI** (semi-supervised annotation), **totalVI** (CITE-seq protein +
RNA) and **PeakVI** (ATAC).

```mermaid
flowchart LR
  COUNTS["Count matrix + batch"] --> ENC["Encoder q(z|x)"]
  ENC --> Z["Latent z (batch-corrected)"]
  Z --> DEC["Decoder -> NB / ZINB params"]
  DEC --> RECON["Reconstructed counts"]
  Z --> USE["Clustering, integration, DE"]
```

The newest frontier is **foundation models** — transformers pretrained on tens of
millions of cells (**scGPT**, **Geneformer**, **scFoundation**). By learning
general "grammar" of gene co-expression, they can be **fine-tuned** for cell-type
annotation, perturbation prediction, batch integration and gene-network
inference, often with little labelled data. As with NLP, performance tends to
**scale** with pretraining cells and parameters (with diminishing returns):

```plot
{"title": "Foundation-model performance scales with pretraining data", "xLabel": "log pretraining cells", "yLabel": "downstream performance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "performance vs scale", "color": "#2563eb"}]}
```

**Next:** putting cells back in space.
