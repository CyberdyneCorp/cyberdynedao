
# Next-generation sequencing

**Next-generation sequencing (NGS)** reads DNA massively in parallel. The
dominant **Illumina** chemistry fragments DNA, ligates adapters, clusters
fragments by bridge amplification, and reads sequence by **sequencing-by-
synthesis** with reversible fluorescent terminators. **Long-read** platforms
(**PacBio** SMRT, **Oxford Nanopore**) read single molecules of tens of kilobases.

```mermaid
flowchart LR
  DNA["Genomic DNA"] --> FRAG["Fragment + adapters"]
  FRAG --> CLUST["Cluster / amplify"]
  CLUST --> SEQ["Sequencing by synthesis"]
  SEQ --> READS["Short / long reads + quality"]
  READS --> ALIGN["Align / assemble"]
  ALIGN --> VAR["Variant calling / quantification"]
```

Bioinformatics turns reads into biology: alignment (BWA, minimap2), assembly,
**variant calling** (GATK), and quantification (RNA-seq). Read quality is scored
on the **Phred** scale, $Q = -10\log_{10} P_{error}$, so error probability drops
exponentially as $Q$ rises (Q30 = 1 error in 1000):

```plot
{"title": "Phred quality vs error probability", "xLabel": "Phred Q (relative, tens)", "yLabel": "error probability", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.7*x)", "label": "P_error = 10^(-Q/10)", "color": "#2563eb"}]}
```

**Coverage** (mean reads per base) governs confidence; variant-detection
sensitivity rises with coverage and then saturates, so studies pick depth to hit
a target without wasteful over-sequencing.

**Next:** AI models that read the genome.
