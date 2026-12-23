
# Machine-learning scoring functions

**Machine-learning scoring functions (MLSFs)** replace a fixed functional form with
a model trained on data. Early MLSFs such as **RF-Score** used random forests on
interaction-count descriptors and beat classical scores on the PDBbind affinity
benchmark. Modern approaches use **deep learning**: 3D-CNNs over voxelised
complexes, and **graph neural networks** that treat the protein-ligand complex as a
graph of atoms and bonds.

```mermaid
flowchart LR
  CPLX["Protein-ligand complex"] --> FEAT["Features:\ngrids / graphs / fingerprints"]
  FEAT --> MODEL["RF / CNN / GNN"]
  MODEL --> PRED["Predicted affinity\nor binary active"]
```

The headline risk is **dataset bias**. Many MLSFs achieve high benchmark scores by
exploiting **ligand-only** or protein-family memorisation rather than learning
genuine interaction physics — they perform well on similar training data but
generalise poorly. Honest evaluation needs **scaffold/target splits** so the test
set is dissimilar to training.

```plot
{"title": "Generalisation gap as test set diverges from training", "xLabel": "test-train dissimilarity", "yLabel": "model performance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "memorising model", "color": "#dc2626"}, {"expr": "0.7-0.02*x", "label": "generalising model", "color": "#16a34a"}]}
```

Newer **structure-prediction-aware** tools (e.g. diffusion-based pose generators
like DiffDock, and co-folding methods extending AlphaFold-style models to ligands)
predict poses directly. They are promising but still validated against the same
physics-based and experimental yardsticks.

**Next:** validating honestly and avoiding the classic traps.
