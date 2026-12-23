
# Chromosomes and genome organization

Genomic DNA is not naked: it is wrapped around **histone** octamers to form
**nucleosomes**, then coiled into **chromatin** and, during mitosis, condensed
into **chromosomes**. Eukaryotic chromosomes carry a **centromere** (for
spindle attachment) and **telomeres** (protective repeat caps, ...TTAGGG... in
humans) that shorten with each division.

Genomes mix **euchromatin** (open, gene-rich, transcribed) and
**heterochromatin** (condensed, repeat-rich, mostly silent). Beyond the nuclear
genome, eukaryotes carry small **organellar genomes**: the circular
**mitochondrial** genome (~16.6 kb in humans) and, in plants, the chloroplast
genome.

```mermaid
flowchart TB
  DNA["Double helix"] --> NUC["Nucleosome (DNA + histones)"]
  NUC --> FIBER["30 nm chromatin fiber"]
  FIBER --> CHR["Condensed chromosome"]
  CHR --> CEN["Centromere"]
  CHR --> TEL["Telomeres"]
```

Gene density is uneven along a chromosome: gene-rich euchromatic arms versus
gene-poor pericentromeric heterochromatin. A simplified density profile peaks
away from the centromere:

```plot
{"title": "Gene density varies along a chromosome", "xLabel": "position along arm (relative)", "yLabel": "relative gene density", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-((x-7)^2)/6)", "label": "gene density", "color": "#16a34a"}]}
```

**Next:** what genes and the non-coding genome actually contain.
