
# Experimental design and replication

Good RNA-seq starts before any sequencing. The dominant source of uncertainty in
detecting differential expression is **biological variability** between
replicates — not sequencing noise. Three principles guide design:

- **Replication**: use **biological replicates** (independent samples), not just
  technical ones. Three is a practical minimum; more replicates beat more depth
  for detecting moderate fold changes.
- **Randomization and blocking**: spread conditions across sequencing lanes and
  days to avoid **batch effects** being confounded with biology.
- **Depth**: ~20–30 million reads per sample is typical for gene-level
  differential expression; isoform work needs more.

```mermaid
flowchart LR
  Q["Biological question"] --> REP["Biological replicates >= 3"]
  Q --> RAND["Randomize across batches"]
  REP --> POW["Statistical power"]
  RAND --> POW
  POW --> DE["Reliable differential expression"]
```

Statistical **power** — the chance of detecting a real effect — rises with
replicate number and saturates: going from 2 to 4 replicates helps far more than
8 to 10:

```plot
{"title": "Power rises with replicates and saturates", "xLabel": "biological replicates per group", "yLabel": "power to detect change", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "power", "color": "#dc2626"}]}
```

**Next:** check your understanding of RNA-seq fundamentals.
