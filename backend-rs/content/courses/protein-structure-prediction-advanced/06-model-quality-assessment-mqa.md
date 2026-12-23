
# Model quality assessment (MQA)

Predicted confidence is internal; independent **model quality assessment (MQA,
or EMA)** estimates accuracy of any model, including those from external tools,
against the (unknown) true structure. Methods are **single-model** (score one
structure from its physics/geometry, e.g. **ProQ3D**, **DeepAccNet**) or
**consensus** (compare across many decoys; better structures cluster together).

Standard accuracy metrics quantify agreement with a reference: **RMSD** (overall
backbone deviation, sensitive to outliers), **GDT_TS** (fraction of residues
within distance cutoffs after superposition, the CASP standard), **TM-score**
(length-normalised, 0–1, >0.5 means same fold), and **lDDT** (superposition-free,
local). CASP runs blind, so MQA is what lets you pick a model without the answer.

```mermaid
flowchart LR
  MODEL["Candidate model"] --> SINGLE["Single-model MQA"]
  POOL["Decoy pool"] --> CONS["Consensus MQA"]
  SINGLE --> EST["Estimated quality"]
  CONS --> EST
  EST --> SELECT["Select best model"]
```

TM-score's length normalisation makes it robust: a random pair of structures
scores near 0.17 regardless of size, and the >0.5 threshold reliably separates
same-fold from different-fold. Score versus structural overlap is sigmoidal:

```plot
{"title": "TM-score vs structural overlap", "xLabel": "fraction well-aligned residues (x10)", "yLabel": "TM-score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "TM-score", "color": "#16a34a"}]}
```

**Next:** complexes, design and dynamics.
