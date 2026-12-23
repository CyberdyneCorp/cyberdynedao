
# Structure determination and AlphaFold

For decades, atomic structures came from **X-ray crystallography** (most PDB
entries), **NMR spectroscopy** (smaller proteins in solution, with dynamics),
and increasingly **cryo-electron microscopy** (large complexes, no crystals
needed). Each yields coordinates we evaluate by resolution and validation
metrics.

In 2021 **AlphaFold2** transformed the field, predicting structures from
sequence at near-experimental accuracy. It feeds a **multiple sequence
alignment** (capturing coevolving, contacting residues) through the **Evoformer**
attention network and a geometry-aware **structure module**, scoring confidence
per residue as **pLDDT** and inter-domain confidence as **PAE**. RoseTTAFold and
ESMFold followed; the AlphaFold DB now covers hundreds of millions of proteins.

```mermaid
flowchart LR
  SEQ["Sequence"] --> MSA["MSA + templates"]
  MSA --> EVO["Evoformer (attention)"]
  EVO --> SM["Structure module"]
  SM --> PRED["3D coords + pLDDT/PAE"]
```

Predictions are most reliable in well-folded cores and least reliable in
disordered regions; per-residue confidence (pLDDT) typically falls with local
disorder:

```plot
{"title": "Confidence vs local disorder (illustrative)", "xLabel": "local disorder", "yLabel": "pLDDT", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "95*exp(-0.3*x)", "label": "pLDDT", "color": "#2563eb"}]}
```

**Next:** designing new proteins from scratch.
