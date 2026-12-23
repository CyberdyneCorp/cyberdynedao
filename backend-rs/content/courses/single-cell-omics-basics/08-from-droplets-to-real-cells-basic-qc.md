
# From droplets to real cells: basic QC

Not every barcode is a healthy cell. **Quality control (QC)** filters out empty
droplets, debris, dying cells and doublets before analysis. Three per-cell
metrics drive most decisions:

- **Total counts** (library size) — too low suggests an empty droplet or
  ambient-RNA-only barcode; an extreme high may flag a doublet.
- **Number of detected genes** — very low means little signal.
- **Mitochondrial fraction** — the percentage of counts from mitochondrial
  genes. When a cell's membrane breaks, cytoplasmic mRNA leaks out but
  mitochondria are retained, so **dying/stressed cells show a high mito %**.

```mermaid
flowchart TB
  BARCODE["Each barcode"] --> Q1{"Counts in range?"}
  Q1 -- no --> DROP1["Discard (empty/doublet)"]
  Q1 -- yes --> Q2{"Mito % low?"}
  Q2 -- no --> DROP2["Discard (dying)"]
  Q2 -- yes --> KEEP["Keep: real cell"]
```

A **barcode rank plot** (counts per barcode, sorted descending, on log-log axes)
typically shows a "knee": a steep cliff separating real cells (left) from the
ambient background of empty droplets (right). Thresholds are chosen near the knee,
but should always be sanity-checked against the metric distributions rather than
applied blindly:

```plot
{"title": "Barcode rank plot: the knee separates cells from empties", "xLabel": "barcode rank (log)", "yLabel": "total counts (log)", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "5-4/(1+exp(-(x-5)))", "label": "counts vs rank", "color": "#2563eb"}]}
```

**Next:** test your single-cell foundations.
