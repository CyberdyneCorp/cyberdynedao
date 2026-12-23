
# Epigenetics and chromatin regulation

**Epigenetics** is heritable change in gene activity without changing the DNA
sequence. Two main layers: **DNA methylation** (a methyl group on cytosine in
**CpG** islands, generally silencing) and **histone modifications** (acetylation,
methylation, etc.) that loosen or tighten chromatin.

```mermaid
flowchart TB
  CHROM["Chromatin state"] --> METH["DNA methylation (CpG)"]
  CHROM --> HIST["Histone marks"]
  HIST --> ACT["H3K4me3 / H3K27ac -> active (euchromatin)"]
  HIST --> REP["H3K9me3 / H3K27me3 -> repressed (heterochromatin)"]
  METH --> REP
```

A useful mental model is **writers** (e.g. DNMTs, HATs, HMTs add marks),
**erasers** (HDACs, demethylases remove them) and **readers** (bromo-/chromo-
domain proteins interpret them). These marks drive **X-inactivation**,
**imprinting** and cell-type identity, and are reprogrammable — the basis of
induced pluripotent stem cells.

Marks can be **bistable** and self-reinforcing: above a threshold of repressive
modification, a locus flips to a stably silenced state, giving a sharp switch
rather than a gradual dial:

```plot
{"title": "Bistable chromatin silencing switch", "xLabel": "repressive mark density (relative)", "yLabel": "probability silenced", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "silencing probability", "color": "#dc2626"}]}
```

**Next:** RNA that regulates other RNA.
