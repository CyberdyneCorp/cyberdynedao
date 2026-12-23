# Deep learning for ADMET: graph nets, multitask, uncertainty

Classical QSAR uses fixed descriptors; modern models *learn* representations.
**Graph neural networks (GNNs)** treat a molecule as a graph — atoms as nodes,
bonds as edges — and pass messages between neighbours to build features tuned to
the endpoint. **Directed message-passing** networks (e.g. **Chemprop**) are a
strong, widely used baseline for ADMET.

**Multitask learning** trains one network to predict many ADMET endpoints at
once. Because endpoints are correlated (logP, solubility, permeability) and data
is scarce per task, sharing a representation improves data-poor tasks — a result
popularized by the Tox21 / DeepTox work.

```mermaid
flowchart LR
  G[Molecular graph] --> E[Message passing]
  E --> R[Shared embedding]
  R --> T1[Solubility]
  R --> T2[hERG]
  R --> T3[CYP inhibition]
```

Crucially, predictions need **uncertainty**. A model must say "I don't know" for
molecules outside its applicability domain. Approaches include deep **ensembles**,
**Monte-Carlo dropout**, and **conformal prediction**, which gives calibrated
prediction intervals with coverage guarantees.

```plot
{"title": "Calibration: predicted vs true error", "xLabel": "Predicted uncertainty", "yLabel": "Observed error", "xRange": [0,5], "yRange": [0,5], "grid": true, "functions": [{"expr": "x", "label": "perfect calibration", "color": "#16a34a"}]}
```

Benchmarks like **MoleculeNet** and **TDC** (Therapeutics Data Commons)
standardize ADMET datasets and scaffold splits so methods can be compared fairly.

**Next:** PBPK — mechanistic whole-body simulation.
