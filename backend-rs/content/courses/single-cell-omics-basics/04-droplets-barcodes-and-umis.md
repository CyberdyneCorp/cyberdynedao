
# Droplets, barcodes and UMIs

Droplet platforms isolate cells using **microfluidics**: a cell suspension and a
stream of **gel beads** (each coated with millions of primers) are co-flowed with
oil so that each aqueous droplet ideally contains **one cell + one bead**. Lysis
inside the droplet releases mRNA, which binds the bead's primers.

Each primer carries two short synthetic sequences:

- a **cell barcode** — identical on one bead, so every transcript from that
  droplet is tagged with the same barcode, marking which cell it came from;
- a **unique molecular identifier (UMI)** — a random ~10-12 nt tag that is
  *different* on each primer, so each captured mRNA molecule gets a unique label.

```mermaid
flowchart LR
  CELLS["Cell suspension"] --> MIX["Microfluidic junction"]
  BEADS["Barcoded gel beads"] --> MIX
  OIL["Oil"] --> MIX
  MIX --> DROP["Droplet: 1 cell + 1 bead"]
  DROP --> LIB["Barcoded + UMI-tagged library"]
```

UMIs let us **collapse PCR duplicates**: many reads sharing the same cell
barcode, gene and UMI are counted as **one** original molecule. This converts
read counts into molecule counts, removing amplification bias. Loading more
cells raises throughput but also the **doublet rate** (two cells in one droplet),
which grows roughly linearly with the number of cells loaded (Poisson statistics):

```plot
{"title": "Doublet rate rises with cells loaded", "xLabel": "cells loaded (thousands)", "yLabel": "approx doublet rate", "xRange": [0, 10], "yRange": [0, 0.1], "grid": true, "functions": [{"expr": "0.008*x", "label": "~0.8% per 1000 cells", "color": "#dc2626"}]}
```

**Next:** the count matrix that all analysis starts from.
