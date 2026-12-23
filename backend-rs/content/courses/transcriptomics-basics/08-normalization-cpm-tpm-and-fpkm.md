
# Normalization: CPM, TPM and FPKM

Raw counts are not comparable across samples or genes because of two nuisances:
**sequencing depth** (some libraries are bigger) and **gene length** (longer
genes catch more reads). Normalization corrects these.

- **CPM** (counts per million) divides by library size: $\text{CPM} =
  \frac{c \times 10^6}{N}$, where $c$ is the gene's count and $N$ the total
  mapped reads. It fixes depth but not length.
- **FPKM/RPKM** additionally divides by gene length in kilobases.
- **TPM** (transcripts per million) normalizes by length **first**, then by
  total, so every sample's TPM values **sum to the same total** ($10^6$). This
  makes TPM the preferred *within-sample* relative measure.

```mermaid
flowchart TB
  COUNTS["Raw counts"] --> DEPTH["Correct for depth"]
  COUNTS --> LEN["Correct for gene length"]
  DEPTH --> CPM["CPM"]
  LEN --> TPM["TPM / FPKM"]
```

Crucially, these metrics are good for **visualization and ranking within a
sample**, but differential expression tools work on **raw counts** with their own
internal normalization (we will see why). The relationship between CPM and raw
count is simply linear at fixed depth:

```plot
{"title": "CPM scales linearly with raw count at fixed depth", "xLabel": "raw count", "yLabel": "CPM (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "CPM", "color": "#16a34a"}]}
```

**Next:** designing an experiment that can actually detect change.
