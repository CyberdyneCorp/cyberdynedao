
# From DNA to reads: sequencing technologies

**Next-generation sequencing (NGS)** reads millions of DNA fragments in
parallel. The workflow is always the same shape: extract DNA, build a
**library** (fragment, then add platform-specific **adapters**), amplify or
load it, and sequence. What differs is the **chemistry**.

**Illumina** dominates short reads: fragments form clonal clusters by **bridge
amplification** on a flow cell, then **sequencing-by-synthesis** images one
**reversible-terminator** base per cycle (reads of ~100–300 bp, error
<0.1%, mostly substitutions). **PacBio HiFi** circularizes a fragment and reads
it many times (**circular consensus**), giving long (~15 kb), highly accurate
reads. **Oxford Nanopore** threads single strands through a protein pore and
measures the **ionic current**, giving very long reads (10 kb–1 Mb) at higher
but improving error rates, with no amplification.

```mermaid
flowchart LR
  DNA["Genomic DNA"] --> LIB["Library prep + adapters"]
  LIB --> ILL["Illumina: SBS, short reads"]
  LIB --> PB["PacBio HiFi: CCS, long+accurate"]
  LIB --> ONT["Nanopore: current signal, ultra-long"]
```

Read length trades off against per-base accuracy and cost; platform choice
follows the biological question:

```plot
{"title": "Read length vs platform (illustrative)", "xLabel": "platform index", "yLabel": "log10 read length (bp)", "xRange": [0, 6], "yRange": [2, 6], "grid": true, "functions": [{"expr": "2+0.6*x", "label": "log10 read length", "color": "#2563eb"}]}
```

**Next:** the FASTQ format and Phred quality scores.
