
# From reads to a count matrix

A sequencer outputs millions of short **reads** (FASTQ files). To know which
gene each read came from, we **align** reads to a reference genome with a
**splice-aware** aligner (e.g. **STAR**, **HISAT2**) — splice-aware because a
read can straddle an exon–exon junction. Alternatively, **pseudo-alignment**
tools (**salmon**, **kallisto**) skip base-level alignment and assign reads to
transcripts directly, which is much faster.

We then **count** reads per gene (e.g. with **featureCounts** or **HTSeq**) to
build a **count matrix**: rows = genes, columns = samples, entries = read counts.
This matrix is the input to nearly all downstream analysis.

```mermaid
flowchart LR
  FASTQ["FASTQ reads"] --> QC["QC + trim (FastQC, Trim Galore)"]
  QC --> ALN["Align (STAR) or pseudo-align (salmon)"]
  ALN --> CNT["Count per gene (featureCounts)"]
  CNT --> MAT["Count matrix (genes x samples)"]
```

Counts are **discrete and non-negative**, and a longer or more highly expressed
gene yields more reads. The expected count for a gene rises with its true
expression but saturates relative to total library size, motivating the
normalization we meet next:

```plot
{"title": "Expected gene counts vs true expression", "xLabel": "true expression (relative)", "yLabel": "expected read count", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "expected counts", "color": "#2563eb"}]}
```

**Next:** why raw counts are not comparable, and how to normalize.
