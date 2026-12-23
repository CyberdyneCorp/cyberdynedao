
# Dot plots: visualising sequence relatedness

A **dot plot** is the simplest way to *see* the relationship between two
sequences before any alignment algorithm runs. One sequence labels the rows, the
other the columns, and a dot is placed wherever two residues match. Diagonal
runs of dots reveal regions of similarity at a glance.

```mermaid
flowchart LR
  X["Sequence X on x-axis"] --> GRID["Match matrix"]
  Y["Sequence Y on y-axis"] --> GRID
  GRID --> DIAG["Diagonals = similar regions"]
  DIAG --> READ["Read structure visually"]
```

The patterns are interpretable: a single main diagonal means the sequences are
globally similar; broken or shifted diagonals signal **insertions and
deletions**; off-diagonal segments reveal **repeats**; and an anti-diagonal
hints at an **inverted** (reverse-complement) region. To suppress random
single-residue noise, dot plots use a sliding **window** and a **threshold**,
plotting a dot only when enough residues in the window match.

Random matches grow with sequence size: for two random DNA sequences, the
expected number of chance dots scales with the product of their lengths, so
larger comparisons need stricter windows.

```plot
{"title": "Expected chance dots vs sequence length", "xLabel": "sequence length", "yLabel": "expected random dots", "xRange": [0, 100], "yRange": [0, 2600], "grid": true, "functions": [{"expr": "0.25*x*x/4", "label": "~ L^2 / alphabet", "color": "#dc2626"}]}
```

Dot plots remain a fast diagnostic — for self-comparison, repeats and rearrangements.

**Next:** the alphabets and substitution patterns that scoring captures.
