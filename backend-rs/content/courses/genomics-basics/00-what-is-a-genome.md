
# What is a genome?

A **genome** is the complete set of genetic material in a cell — all of its DNA,
including coding genes, regulatory elements, and the large non-coding fraction.
**Genetics** studies single genes and their inheritance; **genomics** studies
the genome as a whole: its sequence, structure, function and evolution, usually
with high-throughput data and computation.

Genome sizes vary enormously. The human genome is about **3.2 billion base pairs
(3.2 Gb)** across 23 chromosome pairs, with roughly **20,000 protein-coding
genes** — under 2% of the sequence. *E. coli* has ~4.6 Mb; the wheat genome is
~16 Gb. Size does not track complexity (the **C-value paradox**), because much of
a large genome is repetitive and non-coding.

```mermaid
flowchart LR
  GENOME["Genome (all DNA)"] --> CODING["Coding genes (~2%)"]
  GENOME --> REG["Regulatory elements"]
  GENOME --> REPEAT["Repeats & transposons"]
  GENOME --> NC["Non-coding RNA & introns"]
```

Genome size in base pairs spans many orders of magnitude across the tree of
life, so we usually reason in log scale:

```plot
{"title": "Genome size grows steeply across organisms (log scale view)", "xLabel": "organism rank (simple to complex)", "yLabel": "log10 genome size (bp)", "xRange": [0, 10], "yRange": [6, 11], "grid": true, "functions": [{"expr": "6+0.5*x", "label": "log10 bp", "color": "#2563eb"}]}
```

**Next:** how DNA is packaged into chromosomes.
