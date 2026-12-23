
# Single-cell proteomics

Bulk proteomics averages over millions of cells, masking heterogeneity. **Single-
cell proteomics (SCP)** measures the proteome of individual cells — a frontier
driven by sensitivity gains, because one cell contains only ~$250\,\text{pg}$ of
protein, a million-fold less than a typical bulk sample.

```mermaid
flowchart LR
  A["Isolate single cells"] --> B["Nanoliter lysis + digest"]
  B --> C["TMT multiplex with carrier"]
  C --> D["LC-MS/MS (low-flow)"]
  D --> E["Per-cell protein quantities"]
  E --> F["Cluster cell states"]
```

Key innovations: **miniaturized sample prep** in nanoliter volumes (nanoPOTS) to
avoid losses on surfaces; **isobaric multiplexing with a carrier channel**
(SCoPE-MS) where a high-abundance booster sample drives ion statistics while
reporter ions quantify single cells; and very low-flow LC with extremely
sensitive instruments. Current methods quantify on the order of $1000$–$5000$
proteins per cell.

The signal-to-noise improves with the number of cells/ions sampled roughly as
$\sqrt{N}$, the fundamental Poisson limit of counting ions:

```plot
{"title": "Counting-noise limit: S/N vs ions sampled", "xLabel": "ions sampled (relative)", "yLabel": "signal-to-noise", "xRange": [0,10], "yRange": [0,3.5], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "S/N ~ sqrt(N)", "color": "#2563eb"}]}
```

SCP is reshaping cancer and developmental biology by exposing rare cell states
invisible to bulk measurement, complementing single-cell transcriptomics.

**Next:** integrating proteins, metabolites and genes — multi-omics.
