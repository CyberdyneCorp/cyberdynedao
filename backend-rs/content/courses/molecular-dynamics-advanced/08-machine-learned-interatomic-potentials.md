
# Machine-learned interatomic potentials

Classical force fields are fast but fixed; quantum methods are accurate but
scale poorly. **Machine-learned interatomic potentials (MLIPs)** bridge the gap:
a neural network is trained on **ab initio** (DFT) energies and forces, then
predicts them at near-classical cost with near-quantum accuracy.

Models respect physical symmetries — translation, rotation and permutation
invariance — using local atomic environments. Early networks (**Behler–Parrinello
SchNet**) used hand-designed descriptors; modern **equivariant graph neural
networks (NequIP, Allegro, MACE)** and foundation potentials trained on huge
datasets generalise across chemistries. Training minimises a combined
energy-plus-force loss:

$$\mathcal{L} = \sum \big(E_{\text{pred}}-E_{\text{DFT}}\big)^2 + \gamma \sum \big\|\mathbf{F}_{\text{pred}}-\mathbf{F}_{\text{DFT}}\big\|^2.$$

MLIPs now run reactive MD (bond breaking) that classical fields cannot, and
**active learning** adds new DFT points where the model is uncertain.

Validation loss falls steeply as training data grows, approaching DFT-level
error:

```plot
{"title": "MLIP error vs training set size", "xLabel": "training configurations (x1000)", "yLabel": "force error (relative)", "xRange": [0.2, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "4/sqrt(x)", "label": "error ~ 1/sqrt(N)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  DFT["DFT energies & forces"] --> TRAIN["Train equivariant GNN (MACE/NequIP)"]
  TRAIN --> POT["ML potential"]
  POT --> MD["Run reactive MD at low cost"]
  MD --> UNC["Uncertain? -> active learning"]
  UNC --> DFT
```

**Next:** quantum effects with ab initio and QM/MM dynamics.
