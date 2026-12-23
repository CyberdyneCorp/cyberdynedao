
# What scRNA-seq measures

scRNA-seq counts **mRNA molecules** per gene per cell. The biology: a gene is
transcribed into mRNA; abundant mRNA usually means active expression. After
capture, each transcript is reverse-transcribed to cDNA, amplified and
sequenced. The output for each cell is a vector of **counts** — how many reads
(or, better, unique molecules) mapped to each gene.

Two protocol families dominate. **Full-length** methods (Smart-seq2/3) sequence
the whole transcript from a few hundred plate-sorted cells, giving high
sensitivity and isoform information. **Tag-based droplet** methods (10x
Chromium, Drop-seq) sequence only the transcript's 3' (or 5') end from tens of
thousands of cells — lower per-cell depth but massive throughput.

```mermaid
flowchart LR
  MRNA["mRNA in a cell"] --> RT["Reverse transcription -> cDNA"]
  RT --> AMP["Amplification"]
  AMP --> SEQ["Sequencing"]
  SEQ --> COUNTS["Per-gene counts (this cell)"]
```

Sensitivity is limited: only a fraction of a cell's mRNA is captured (often
**10-30%** for droplet methods). Detected genes rise with sequencing depth but
**saturate** — past a point, extra reads mostly re-sequence molecules you have
already seen:

```plot
{"title": "Genes detected saturate with sequencing depth", "xLabel": "reads per cell (relative)", "yLabel": "genes detected (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1.5)", "label": "saturation curve", "color": "#16a34a"}]}
```

**Next:** how droplet platforms capture single cells.
