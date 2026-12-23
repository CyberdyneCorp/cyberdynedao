
# Machine learning for affinity prediction

Physics-based FEP is accurate but expensive. Machine learning aims for similar
accuracy at a fraction of the cost, and to fix the weak link in docking —
scoring.

- **ML scoring functions** (RF-Score, $K_{DEEP}$, OnionNet, Pafnucy) learn the
  score-affinity map from PDBbind structures using random forests or 3D CNNs over
  voxelised pockets.
- **Graph neural networks** treat the complex as a graph of atoms and contacts,
  learning interaction features directly (e.g. interaction GNNs, equivariant
  models).
- **ML potentials / hybrid ML/MM** (ANI, NequIP, MACE) approach quantum accuracy
  for the ligand inside FEP, correcting force-field errors.
- **Active learning** couples cheap ML predictions with selective FEP on the most
  informative candidates to triage huge libraries.

```mermaid
flowchart LR
  D["PDBbind / experimental affinities"] --> F["Featurise: voxels, graphs, descriptors"]
  F --> M["Train CNN / GNN / RF model"]
  M --> P["Predict affinity"]
  P --> AL["Active learning → select for FEP / assay"]
  AL --> D
```

The central caveat is **generalisation**: models can memorise the protein or
ligand rather than the *interaction*, inflating benchmark scores. Honest
evaluation needs scaffold- and target-split test sets, and ML predictions are
best used to *prioritise* compounds for rigorous FEP or experiment, not to
replace them outright. Learning curves typically show error falling and plateauing
as training data grows:

```plot
{"title": "ML model error vs training-set size", "xLabel": "training examples (×1000)", "yLabel": "test RMSE (kcal/mol)", "xRange": [1, 30], "yRange": [0.5, 3], "grid": true, "functions": [{"expr": "0.8 + 4/sqrt(x)", "label": "RMSE vs data", "color": "#dc2626"}]}
```

**Next:** check what you have learned.
