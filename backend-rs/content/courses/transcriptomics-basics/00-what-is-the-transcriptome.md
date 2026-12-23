
# What is the transcriptome?

The **transcriptome** is the complete set of RNA molecules present in a cell,
tissue or sample at a given time. Unlike the genome, which is essentially fixed,
the transcriptome is **dynamic**: it changes with cell type, developmental stage,
environment and disease. Measuring it tells us *which genes are on, and how
strongly*.

A human cell transcribes a small fraction of its ~20,000 protein-coding genes at
any moment, plus thousands of **non-coding RNAs** (lncRNAs, miRNAs, snoRNAs).
Most of the *mass* of total RNA is **ribosomal RNA (rRNA)**, ~80–90%, while the
information-rich **messenger RNA (mRNA)** is only ~1–5%. This is why library prep
must either select mRNA or deplete rRNA.

```mermaid
flowchart LR
  GENOME["Genome (fixed DNA)"] --> TX["Transcription"]
  TX --> TRANSCRIPTOME["Transcriptome (RNA snapshot)"]
  TRANSCRIPTOME --> MRNA["mRNA (~1-5%)"]
  TRANSCRIPTOME --> RRNA["rRNA (~80-90%)"]
  TRANSCRIPTOME --> NCRNA["ncRNA (lncRNA, miRNA)"]
```

Expression levels span many orders of magnitude — a few highly expressed genes
dominate the read budget, while most genes are expressed at low levels:

```plot
{"title": "Gene expression is highly skewed (rank-abundance)", "xLabel": "gene rank", "yLabel": "relative abundance", "xRange": [0.2, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/x", "label": "abundance", "color": "#2563eb"}]}
```

**Next:** the central dogma and what RNA-seq actually counts.
