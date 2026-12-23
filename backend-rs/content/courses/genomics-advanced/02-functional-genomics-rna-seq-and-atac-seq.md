
# Functional genomics: RNA-seq and ATAC-seq

**Functional genomics** measures what the genome does. **RNA-seq** quantifies
transcription: reads are aligned (**STAR**, **HISAT2**) or pseudo-aligned
(**Salmon**, **kallisto**), counted per gene, and tested for **differential
expression** with negative-binomial models in **DESeq2** or **edgeR**. The
negative binomial captures **overdispersion** — biological variance exceeding a
Poisson model — and shrinkage stabilizes estimates at low counts.

**ATAC-seq** maps **open chromatin**: a hyperactive **Tn5 transposase** inserts
adapters only into accessible DNA, marking active promoters and enhancers.
**ChIP-seq** and **CUT&RUN** locate protein-DNA binding and histone marks. Peaks
are called with **MACS2**. Together these layers reconstruct the regulatory state
of a cell.

```mermaid
flowchart LR
  RNA["RNA-seq"] --> EXPR["Gene expression"]
  ATAC["ATAC-seq"] --> OPEN["Open chromatin"]
  CHIP["ChIP-seq"] --> BIND["TF / histone binding"]
  EXPR --> REG["Regulatory model of the cell"]
  OPEN --> REG
  BIND --> REG
```

RNA-seq counts are overdispersed: variance grows faster than the mean (negative
binomial, $\sigma^2 = \mu + \alpha\mu^2$), unlike the Poisson line:

```plot
{"title": "Negative-binomial variance exceeds Poisson (mean-variance)", "xLabel": "mean count mu", "yLabel": "variance", "xRange": [0, 10], "yRange": [0, 30], "grid": true, "functions": [{"expr": "x+0.2*x^2", "label": "negative binomial", "color": "#dc2626"}, {"expr": "x", "label": "Poisson", "color": "#2563eb"}]}
```

**Next:** resolving genomics one cell at a time.
