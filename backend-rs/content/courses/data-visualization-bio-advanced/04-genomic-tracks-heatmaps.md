
# Genomic tracks & heatmaps

Genomic data are **positional**: every value lives at a coordinate on a
chromosome. The dominant idiom is the **genome browser** (IGV, UCSC, JBrowse),
which stacks aligned **tracks** sharing a common horizontal genomic axis — gene
models, read pileups (BAM), peaks (ChIP-seq), coverage (bigWig) and variants
(VCF). Vertical alignment lets the eye correlate, for instance, a ChIP-seq peak
with a promoter.

```mermaid
flowchart TB
  A[Genomic coordinate axis] --> B[Gene model track]
  A --> C[RNA-seq coverage]
  A --> D[ChIP-seq peaks]
  A --> E[Variant track]
```

For genome-wide summaries, two encodings dominate. The **Manhattan plot** of a
GWAS puts chromosomal position on $x$ and $-\log_{10} p$ on $y$, so the strongest
associations *rise* above the multiple-testing threshold line. The **clustered
heatmap** displays an expression matrix (genes × samples) with a colour scale,
flanked by dendrograms from hierarchical clustering that reorder rows and columns
so co-regulated blocks become visible.

```plot
{"title": "Manhattan plot significance: -log10 p", "xLabel": "p-value", "yLabel": "-log10(p)", "xRange": [0.001, 1], "yRange": [0, 3], "grid": true, "functions": [{"expr": "0-log(x)/log(10)", "label": "Signal strength", "color": "#16a34a"}]}
```

Two rules: a diverging, zero-centred scale on row-scaled ($z$-score) data so
over- and under-expression read symmetrically; and a perceptually-uniform
sequential map for raw intensities so equal steps look equal.

**Next:** rendering molecules and structures.
