
# Isoform and transcript-level quantification

Genes produce multiple **isoforms** via alternative splicing, and the same gene
can shift its isoform usage without changing total output. Quantifying isoforms
is hard because reads from **shared exons** are ambiguous. Tools like **salmon**,
**kallisto** and **RSEM** resolve this with a probabilistic model, assigning
reads to transcripts via **expectation–maximization (EM)** to maximize the
likelihood of the observed reads.

Downstream, **differential transcript usage (DTU)** (e.g. **DEXSeq**,
**DRIMSeq**) detects proportion shifts, while **tximport** aggregates transcript
estimates to robust gene-level counts. **rMATS** quantifies specific splicing
events (exon skipping, intron retention) as **percent spliced-in (PSI)**.

```mermaid
flowchart LR
  READS["Reads"] --> EM["EM assignment to isoforms (salmon)"]
  EM --> TXQ["Transcript-level estimates"]
  TXQ --> GENE["tximport -> gene counts"]
  TXQ --> DTU["DTU: DEXSeq / DRIMSeq"]
  TXQ --> PSI["rMATS PSI per event"]
```

The EM algorithm increases the data log-likelihood at every iteration and
converges, with the largest gains in the first few rounds:

```plot
{"title": "EM log-likelihood rises and converges", "xLabel": "EM iteration", "yLabel": "relative log-likelihood", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "log-likelihood", "color": "#2563eb"}]}
```

**Next:** measuring expression one cell at a time.
