
# Confidence metrics: pLDDT and PAE

A defining feature of AF2 is that it predicts its own reliability. **pLDDT**
(predicted Local Distance Difference Test) is a per-residue score from 0–100
estimating local accuracy: above 90 is highly accurate, 70–90 generally good,
50–70 low confidence, and below 50 often signals **intrinsic disorder** rather
than error. pLDDT is what colours the familiar AlphaFold structures.

For global/relative reliability, the **PAE** (Predicted Aligned Error) gives the
expected position error of residue *j* when the structure is aligned on residue
*i*. PAE reveals confident **domains** (low intra-domain error) and uncertain
relative **domain orientations** (high inter-domain error) — essential when
interpreting multi-domain proteins and complexes.

```mermaid
flowchart LR
  PRED["AF2 prediction"] --> PLDDT["pLDDT (per-residue local)"]
  PRED --> PAE["PAE (pairwise relative)"]
  PLDDT --> DISORDER["Flag disorder"]
  PAE --> DOMAINS["Domain confidence & orientation"]
```

Empirically, low pLDDT regions correlate strongly with disorder predictors and
with crystallographic B-factors. The relationship between pLDDT and true
accuracy is monotonic and roughly sigmoidal:

```plot
{"title": "True accuracy vs pLDDT", "xLabel": "pLDDT (x10)", "yLabel": "fraction correct", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-6)))", "label": "accuracy", "color": "#2563eb"}]}
```

**Next:** independent model quality assessment.
