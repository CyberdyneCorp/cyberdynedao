
# Next-generation sequencing

**Next-generation sequencing (NGS)** reads millions to billions of fragments in
parallel, collapsing the cost per base by orders of magnitude. The dominant
platform, **Illumina**, uses **sequencing by synthesis**: fragmented DNA is
ligated to adapters, **clonally amplified** into clusters by bridge
amplification on a flow cell, then sequenced one base per cycle using
**reversible-terminator** fluorescent nucleotides imaged each round.

Illumina reads are short (~**100-300 bp**) but extremely numerous and accurate.
**Long-read** platforms complement them: **Oxford Nanopore** measures ionic
current as DNA threads through a protein pore, and **PacBio HiFi** reads a
circular template many times for high-accuracy long reads. Long reads span
repeats and structural variants that short reads cannot resolve.

```mermaid
flowchart LR
  LIB["Library: fragment + adapters"] --> CLUST["Cluster amplification"]
  CLUST --> SBS["Sequencing by synthesis"]
  SBS --> IMG["Per-cycle imaging"]
  IMG --> READS["Millions of short reads"]
```

Cost per genome has fallen faster than Moore's law — an exponential decline that
made population-scale genomics feasible:

```plot
{"title": "Sequencing cost per genome (schematic decline)", "xLabel": "years since 2008", "yLabel": "relative cost", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.6*x)", "label": "relative cost", "color": "#dc2626"}]}
```

**Next:** coverage and how we line reads up to a reference.
